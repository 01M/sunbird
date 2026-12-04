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
if (-not $process.Count) { throw 'Start the existing v10 test client first.' }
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
# Read-only investigation of the engine queue, known command naming table,
# and independent named operation anchors. No audio data or live object reads.
$functions=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$names=[System.Collections.Generic.List[object]]::new()
$anchors=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) 'volume-engine-route-capture.json'
function Save-Report {
    [ordered]@{
        base=$baseText;validatedCall=$check.code[0]
        names=$names.ToArray();functions=$functions.ToArray()
        anchors=$anchors.ToArray();issues=$issues.ToArray()
        limitations='Static-only; names/dispatch entries validated against known code where possible, not proof of actual engine implementation or execution. No gain changes, hooks or audio capture.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
function Read-Bytes([long]$Rva,[int]$Size) {
    $at=Get-Rva $Rva
    $raw=(Invoke-NativeJson "({raw:phoenix.native.read('$at',$Size)})").raw
    $b=[byte[]]($raw.Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
    if($b.Length -ne $Size){throw "Unexpected byte count at $at"}
    return ,$b
}
# Outer tag high-bit stripped -> 2. Verify branch before decoding inner
# 0x0b, which the known naming leaf normalizes by subtracting four.
try {
    $raw=Read-Bytes (0x16847018+2*4) 4
    $branch=0x16847018+[BitConverter]::ToInt32($raw,0)
    if($branch -ne 0xb596119){throw "Unexpected outer name case: $(Get-Rva $branch)"}
    $nameFn=Get-Function '+0xb598a70' 12
    if(-not ($nameFn.code -match '\bsub rcx,4\b')){throw 'Inner name normalization changed'}
    $functions.Add($nameFn)
    $length=[BitConverter]::ToUInt64((Read-Bytes (0x16846610+7*8) 8),0)
    $pointer=[BitConverter]::ToUInt64((Read-Bytes (0x16846718+7*8) 8),0)
    if($length -lt 1 -or $length -gt 128 -or $pointer -lt $base -or $pointer-$base -ge 0x20000000){throw 'Invalid name entry'}
    $rva=[long]($pointer-$base)
    $name=[Text.Encoding]::UTF8.GetString((Read-Bytes $rva ([int]$length)))
    $names.Add(@{outerIndex=2;branch=(Get-Rva $branch);innerTag=11;innerIndex=7;name=$name;address=(Get-Rva $rva);length=$length})
    Write-Host "Command name: $name"
    if($name -match '^[a-zA-Z0-9_ ]{1,128}$'){
        try{$anchors.Add(@{term=$name;hits=(Invoke-NativeJson "({hits:phoenix.native.strings('$name')})").hits})}
        catch{$issues.Add(@{stage='name search';error=$_.Exception.Message})}
    }
} catch {$issues.Add(@{stage='name';error=$_.Exception.Message});Write-Warning $_.Exception.Message}
Save-Report
# Include both known generated operation anchor contexts, without treating
# the serializer as the actual playback implementation.
foreach($at in @('+0x1061e0c8','+0x105ec09c','+0xd71315c','+0x10c14126')){
    try{
        $anchors.Add(@{at=$at;code=(Invoke-NativeJson "({code:phoenix.native.dis('$at',45)})").code})
    }catch{$issues.Add(@{stage='anchor context';at=$at;error=$_.Exception.Message})}
    Save-Report
}
$queue=[System.Collections.Generic.Queue[object]]::new()
$scheduled=[System.Collections.Generic.HashSet[string]]::new()
$seen=[System.Collections.Generic.HashSet[string]]::new()
$constantCache=@{}
$skip=@('+0x12c842d0','+0x6d38910','+0x152e200','+0x8e508ad')
$queue.Enqueue(@{at='+0xfb7df20';depth=0})
[void]$scheduled.Add('+0xfb7df20')
$budget=7000
while($queue.Count -gt 0 -and $functions.Count -lt 12 -and $budget -gt 0){
    $job=$queue.Dequeue()
    try{
        $cap=[Math]::Min($budget,$(if($job.depth -eq 0){2500}else{1000}))
        $f=Get-Function $job.at $cap
        if(-not $seen.Add([string]$f.at)){continue}
        $budget-=$f.code.Count
        $f.depth=$job.depth
        $calls=[System.Collections.Generic.List[object]]::new()
        $constants=[System.Collections.Generic.List[object]]::new()
        $start=Get-Address $f.at
        $end=if($f.bounds){Get-Address $f.bounds[1]}else{$start}
        for($i=0;$i -lt $f.code.Count;$i++){
            $l=$f.code[$i]
            if($l -match '\b(?:movss|movsd|mulss|mulsd|divss|divsd|addss|addsd|subss|subsd|minss|minsd|maxss|maxsd|ucomiss|ucomisd|comiss|comisd)\b' -and $l -match '\[([0-9a-f]{8,16})h\]'){
                $dst=(Get-Address $Matches[1])-$base
                if($dst -ge 0 -and $dst -lt 0x20000000){
                    $rva=Get-Rva $dst
                    if(-not $constantCache.ContainsKey($rva)){
                        try{
                            $bytes=Read-Bytes $dst 8
                            $v32=[BitConverter]::ToSingle($bytes,0);$v64=[BitConverter]::ToDouble($bytes,0)
                            $constantCache[$rva]=@{f32=if([float]::IsFinite($v32)){$v32}else{$null};f64=if([double]::IsFinite($v64)){$v64}else{$null};raw=[Convert]::ToHexString($bytes)}
                        }catch{$constantCache[$rva]=@{error=$_.Exception.Message}}
                    }
                    $constants.Add(@{site=($l -split '\s+',2)[0];at=$rva;candidate=$constantCache[$rva]})
                }
            }
            $m=[regex]::Match($l,'^\+0x[0-9a-f]+\s+(call|jmp)\s+(?:short\s+)?([0-9a-f]{8,16})h\b','IgnoreCase')
            if(-not $m.Success){continue}
            $dst=(Get-Address $m.Groups[2].Value)-$base
            if($dst -lt 0 -or $dst -ge 0x20000000){continue}
            if($m.Groups[1].Value -eq 'jmp' -and $dst -ge $start -and $dst -lt $end){continue}
            $context=@($f.code[[Math]::Max(0,$i-10)..$i])
            $float=[bool]($context -match '\b(?:movss|movsd|movaps\s+xmm[0-3],xmm[0-9]|mulss|divss|minss|maxss|cvtss2sd)\b')
            $calls.Add(@{site=($l -split '\s+',2)[0];target=(Get-Rva $dst);floatNearby=$float;context=$context;kind=$m.Groups[1].Value})
        }
        $f.calls=$calls.ToArray();$f.constants=$constants.ToArray()
        if($job.depth -le 1){
            try{$f.refs=(Invoke-NativeJson "({refs:phoenix.native.refs('$($f.at)')})").refs}
            catch{$issues.Add(@{at=$f.at;stage='refs';error=$_.Exception.Message})}
        }
        $functions.Add($f)
        if($job.depth -lt 2){
            $added=0
            foreach($c in ($calls | Sort-Object -Property @{Expression={$_.floatNearby};Descending=$true})){
                if($c.target -in $skip){continue}
                if($job.depth -eq 1 -and -not $c.floatNearby -and $c.kind -ne 'jmp'){continue}
                if($scheduled.Add([string]$c.target)){
                    $queue.Enqueue(@{at=$c.target;depth=$job.depth+1})
                    $added++
                    if($added -ge 5){break}
                }
            }
        }
    }catch{$issues.Add(@{at=$job.at;error=$_.Exception.Message});Write-Warning $_.Exception.Message}
    Save-Report
}
if($queue.Count){$issues.Add(@{stage='budget';pending=@($queue.ToArray())})}
Save-Report
Write-Host "Report: $output"
