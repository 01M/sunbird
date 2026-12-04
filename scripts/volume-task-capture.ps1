# VolumeBooster research: build 2383 only. No gain changes or updates.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$exe = Join-Path $root 'app\Discord.exe'
$expected = '2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945'
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $expected) {
    throw 'Unexpected Phoenix executable. Do not reuse build-specific addresses.'
}
$process = @(Get-Process -Name Discord -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exe })
if (-not $process.Count) { throw 'Start the existing v8 test client first.' }
$tokenFile = Join-Path $root 'sunbird-volume-boost-v5\debug-shell-token'
$headers = @{ 'X-Sunbird-Token' = (Get-Content -LiteralPath $tokenFile -Raw).Trim() }
$endpoint = 'http://127.0.0.1:4242'
function Invoke-Native([string]$Code) {
    (Invoke-WebRequest -Uri "$endpoint/eval" -Method Post -Headers $headers -ContentType 'text/plain; charset=utf-8' -Body $Code -TimeoutSec 120).Content
}
function Invoke-NativeJson([string]$Code) {
    $result = Invoke-Native "JSON.stringify(($Code))"
    $decoded = ConvertFrom-Json -InputObject $result -Depth 30 -NoEnumerate
    if ($decoded -is [string]) {
        $decoded = ConvertFrom-Json -InputObject $decoded -Depth 30 -NoEnumerate
    }
    return ,$decoded
}

# Focused read-only capture of the next native command (tag 0x3e).
# Wrap scalar strings in objects to prevent accidental hex JSON coercion.
function Get-Address([string]$Value) {
    if($Value -notmatch '^(?:\+?0x)?[0-9a-f]+h?$'){throw "Invalid hex address: $Value"}
    [Convert]::ToInt64(($Value -replace '^\+?0x','' -replace 'h$',''),16)
}
function Get-Rva([long]$Value) { '+0x{0:x}' -f $Value }
function Get-LineAddress([string]$Line) { Get-Address (($Line -split '\s+',2)[0]) }
$baseText = (Invoke-NativeJson '({base:phoenix.native.base})').base
$base = Get-Address $baseText
$check = Invoke-NativeJson '({code:phoenix.native.dis("+0x8b16024",1)})'
$match = [regex]::Match($check.code[0],'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
if(-not $match.Success -or ((Get-Address $match.Groups[1].Value)-$base) -ne 0x8b2bb90){
    throw "Address arithmetic validation failed: base=$baseText; instruction=$($check.code[0])"
}
function Get-Function([string]$At,[int]$Cap=2500) {
    Write-Host "Reading $At"
    $bounds = (Invoke-NativeJson "({bounds:phoenix.native.fn('$At')||null})").bounds
    $known = $null -ne $bounds -and $bounds.Count -eq 2
    $start = if($known){[string]$bounds[0]}else{$At}
    $cursor = Get-Address $start
    $end = if($known){Get-Address $bounds[1]}else{[long]::MaxValue}
    $code = [System.Collections.Generic.List[string]]::new()
    $complete=$false
    $issue=$null
    while($cursor -lt $end -and $code.Count -lt $Cap){
        $rva=Get-Rva $cursor
        $chunk=$null
        $count=if($known){[Math]::Min(100,$Cap-$code.Count+1)}else{12}
        foreach($size in @($count, [Math]::Min(30,$count), [Math]::Min(12,$count)) | Select-Object -Unique){
            try {
                $chunk=(Invoke-NativeJson "({code:phoenix.native.dis('$rva',$size)})").code
                $issue=$null
                break
            } catch {
                $issue=$_.Exception.Message
                if($issue -notmatch 'interrupted'){break}
            }
        }
        if($issue -or -not $chunk){break}
        $lines=@($chunk | Where-Object {(Get-LineAddress $_) -lt $end})
        if(-not $known -or $lines.Count -lt $chunk.Count){
            foreach($line in $lines){$code.Add($line)}
            $complete=$known
            break
        }
        $last=Get-LineAddress $lines[-1]
        if($last -le $cursor){$issue='No forward progress';break}
        for($i=0;$i -lt $lines.Count-1;$i++){$code.Add($lines[$i])}
        $cursor=$last
    }
    [ordered]@{at=$start;bounds=$bounds;complete=$complete;code=$code.ToArray();issue=$issue}
}
$functions=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) 'volume-task-capture.json'
$table=$null
$branch=$null
function Save-Report {
    [ordered]@{
        base=$baseText;validatedCall=$check.code[0];table=$table;branch=$branch
        functions=$functions.ToArray();issues=$issues.ToArray()
        limitations='Static task tag navigation only. Runtime execution, conditional task construction, identity and final gain remain unverified. Unknown indirect jumps are not followed.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
# The prior complete receiver case creates 0x3e only if predicate succeeds.
# The known downstream task dispatcher subtracts 0x3c from this tag.
try {
    $dispatch=Get-Function '+0xf050ba7' 3000
    $functions.Add($dispatch)
    $tableAt=0x16eb90f4
    $index=0x3e-0x3c
    $entry=Get-Rva ($tableAt+4*$index)
    $raw=(Invoke-NativeJson "({raw:phoenix.native.read('$entry',4)})").raw
    $bytes=[byte[]]($raw.Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
    if($bytes.Length -ne 4){throw 'Invalid table entry'}
    $delta=[BitConverter]::ToInt32($bytes,0)
    $target=Get-Rva ($tableAt+$delta)
    $table=[ordered]@{at=(Get-Rva $tableAt);index=$index;raw=$raw;target=$target}
    $lookup=@{}
    for($i=0;$i -lt $dispatch.code.Count;$i++){
        $lookup[(Get-LineAddress $dispatch.code[$i])]=$i
    }
    if(-not $lookup.ContainsKey((Get-Address $target))){throw 'Table target is not a decoded instruction'}
    # Direct control-flow traversal, confined to this decoded body.
    $queue=[System.Collections.Generic.Queue[long]]::new()
    $seen=[System.Collections.Generic.HashSet[long]]::new()
    $blocks=[System.Collections.Generic.List[object]]::new()
    $calls=[System.Collections.Generic.List[object]]::new()
    $unresolved=[System.Collections.Generic.List[string]]::new()
    $queue.Enqueue((Get-Address $target))
    while($queue.Count -gt 0 -and $seen.Count -lt 500 -and $blocks.Count -lt 40){
        $blockAt=$queue.Dequeue()
        if(-not $lookup.ContainsKey($blockAt) -or $seen.Contains($blockAt)){continue}
        $lines=[System.Collections.Generic.List[string]]::new()
        for($i=$lookup[$blockAt];$i -lt $dispatch.code.Count -and $seen.Count -lt 500;$i++){
            $l=$dispatch.code[$i]
            $a=Get-LineAddress $l
            if(-not $seen.Add($a)){break}
            $lines.Add($l)
            $parts=$l -split '\s+',3
            $op=$parts[1]
            $m=[regex]::Match($l,'\b(?:call|j[a-z]+)\s+(?:short\s+)?([0-9a-f]{8,16})h\b','IgnoreCase')
            $dst=if($m.Success){(Get-Address $m.Groups[1].Value)-$base}else{$null}
            if($op -eq 'call'){
                $context=@($dispatch.code[[Math]::Max(0,$i-10)..$i])
                $calls.Add(@{site=(Get-Rva $a);target=if($null -ne $dst){Get-Rva $dst}else{$null};context=$context;floatNearby=[bool]($context -match '\b(?:movss|movd\s+xmm|mulss|divss|minss|maxss|cvtss2sd)\b')})
            }
            if($op -in 'ret','ud2','int','int3'){break}
            if($op -match '^j[a-z]+$'){
                if($null -ne $dst -and $lookup.ContainsKey([long]$dst)){$queue.Enqueue([long]$dst)}
                else{$unresolved.Add($l)}
                if($op -ne 'jmp' -and $i+1 -lt $dispatch.code.Count){$queue.Enqueue((Get-LineAddress $dispatch.code[$i+1]))}
                break
            }
        }
        $blocks.Add(@{at=(Get-Rva $blockAt);code=$lines.ToArray()})
    }
    $branch=[ordered]@{entry=$target;blocks=$blocks.ToArray();calls=$calls.ToArray();unresolved=$unresolved.ToArray();truncated=$queue.Count -gt 0}
} catch {
    $issues.Add(@{stage='tag dispatcher';error=$_.Exception.Message})
    Write-Warning $_.Exception.Message
}
Save-Report
# The predicate controlling creation of the 0x3e task and the alternate
# direct caller of its constructor are independent, known evidence.
foreach($at in @('+0x8b161fa','+0x8b141b6')){
    try{$functions.Add((Get-Function $at 1800))}
    catch{$issues.Add(@{at=$at;error=$_.Exception.Message})}
    Save-Report
}
if($null -ne $branch){
    $seenTargets=[System.Collections.Generic.HashSet[string]]::new()
    foreach($call in ($branch.calls | Sort-Object -Property @{Expression={$_.floatNearby};Descending=$true})){
        if($seenTargets.Count -ge 5){break}
        if(-not $call.target -or -not $seenTargets.Add([string]$call.target)){continue}
        try{$functions.Add((Get-Function $call.target 900))}
        catch{$issues.Add(@{at=$call.target;error=$_.Exception.Message})}
        Save-Report
    }
}
Save-Report
Write-Host "Report: $output"
