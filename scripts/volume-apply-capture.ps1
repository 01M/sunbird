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
# Capture the next command's application dispatcher and the predicate.
# Keep full bodies bounded, and collect candidate signed relative jump
# tables without guessing their discriminant normalization.
$functions=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$tables=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) 'volume-apply-capture.json'
function Save-Report {
    [ordered]@{
        base=$baseText;validatedCall=$check.code[0]
        functions=$functions.ToArray();tables=$tables.ToArray();issues=$issues.ToArray()
        limitations='Static read only. Table windows are candidate entries, not proven table extent or active dispatch. No gain, identity, or runtime application proof.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
foreach($at in @('+0x8b2b2f4','+0xaf8330b','+0x8afe59d')){
    try{
        $f=Get-Function $at 3000
        $functions.Add($f)
        if($at -ne '+0x8b2b2f4'){Save-Report;continue}
        $lookup=@{}
        for($i=0;$i -lt $f.code.Count;$i++){
            $lookup[(Get-LineAddress $f.code[$i])]=$i
        }
        for($i=0;$i -lt $f.code.Count -and $tables.Count -lt 12;$i++){
            $line=$f.code[$i]
            $m=[regex]::Match($line,'\blea\s+([a-z0-9]+),\[([0-9a-f]{8,16})h\]','IgnoreCase')
            if(-not $m.Success){continue}
            $reg=$m.Groups[1].Value
            $context=@($f.code[$i..([Math]::Min($i+7,$f.code.Count-1))])
            $pattern='\bmovsxd\s+[a-z0-9]+,\['+[regex]::Escape($reg)+'\+[a-z0-9]+\*4\]'
            if(-not ($context -match $pattern)){continue}
            $tableAddr=(Get-Address $m.Groups[2].Value)-$base
            if($tableAddr -lt 0 -or $tableAddr -ge 0x20000000){continue}
            $tableRva=Get-Rva $tableAddr
            try{
                $raw=(Invoke-NativeJson "({raw:phoenix.native.read('$tableRva',128)})").raw
                $bytes=[byte[]]($raw.Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
                $entries=@(for($j=0;$j -lt [Math]::Min(32,[Math]::Floor($bytes.Length/4));$j++){
                    $target=$tableAddr+[BitConverter]::ToInt32($bytes,4*$j)
                    if($lookup.ContainsKey([long]$target)){
                        $n=$lookup[[long]$target]
                        [ordered]@{index=$j;target=(Get-Rva $target);context=@($f.code[$n..([Math]::Min($n+14,$f.code.Count-1))])}
                    } else {
                        [ordered]@{index=$j;target=$null}
                    }
                })
                $tables.Add(@{site=($line -split '\s+',2)[0];table=$tableRva;dispatchContext=$context;entries=$entries})
            } catch {
                $issues.Add(@{stage='table';at=$tableRva;error=$_.Exception.Message})
            }
        }
    } catch {
        $issues.Add(@{at=$at;error=$_.Exception.Message})
        Write-Warning $_.Exception.Message
    }
    Save-Report
}
Save-Report
Write-Host "Report: $output"
