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
# Observe the concrete method table for the volume subtype. No gain writes.
# Only inspect immutable-module candidate table addresses; never dereference
# captured heap objects or retain live record pointers after callback return.
$state=Invoke-Native 'phoenix.native.volumeBoostProbe("status")'
if($state -notmatch 'audio probe:' -or $state -match 'unavailable|armed|burst;'){throw "Probe must be inactive: $state"}
$main=@($process | Where-Object {$_.MainModule -and $_.MainModule.BaseAddress.ToInt64() -eq $base})
if($main.Count -ne 1){throw 'Cannot uniquely match the debug runtime to the main module'}
$moduleEnd=$base+[long]$main[0].MainModule.ModuleMemorySize
$targets=@('+0x8b2bb90','+0xaf9643d','+0x8b2b2f4')
$ids=@{}
$seen=[System.Collections.Generic.HashSet[string]]::new()
$observations=[System.Collections.Generic.List[object]]::new()
$resolved=@{}
$issues=[System.Collections.Generic.List[object]]::new()
$cleanup=[System.Collections.Generic.List[object]]::new()
$initial=@();$idle=@();$final=@()
function Get-Hooks {
    (Invoke-NativeJson '({hooks:phoenix.native.hooks()})').hooks
}
function Get-Snapshot {
    foreach($e in (Invoke-RestMethod -Uri "$endpoint/events?limit=256" -Headers $headers -TimeoutSec 5)){ $e }
}
function Collect([string]$Phase) {
    foreach($e in (Get-Snapshot)){
        if($e.source -ne 'native' -or $e.at -notin $targets){continue}
        if(-not $ids.ContainsKey($e.at) -or $e.hook -ne $ids[$e.at]){continue}
        $fingerprint=ConvertTo-Json -InputObject $e -Depth 12 -Compress
        if(-not $seen.Add($fingerprint)){continue}
        if($e.at -eq '+0x8b2bb90'){
            $observations.Add(@{phase=$Phase;at=$e.at;caller=$e.caller})
            continue
        }
        $recordIndex=if($e.at -eq '+0xaf9643d'){1}else{2}
        if(-not $e.peek[$recordIndex]){continue}
        $b=[byte[]]($e.peek[$recordIndex].Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)})
        if($b.Length -lt 8){continue}
        $tag=('{0:x16}' -f [BitConverter]::ToUInt64($b,0))
        if($tag -ne '8000000000000012'){continue}
        $item=[ordered]@{phase=$Phase;at=$e.at;caller=$e.caller;subtype=$tag}
        if($e.at -eq '+0x8b2b2f4'){
            $table=Get-Address $e.args[1]
            if($table -ge $base -and $table+0xc8 -le $moduleEnd){
                $slot=Get-Rva ($table+0xc0-$base)
                $item.table=Get-Rva ($table-$base)
                $item.slot=$slot
                if(-not $resolved.ContainsKey($slot)){
                    try {
                        $ptr=(Invoke-NativeJson "({ptr:phoenix.native.readU64('$slot')||null})").ptr
                        if(-not $ptr){throw 'Slot unreadable'}
                        $dest=Get-Address $ptr
                        if($dest -ge $base -and $dest -lt $moduleEnd){
                            $resolved[$slot]=@{target=(Get-Rva ($dest-$base));inMainModule=$true}
                        }else{
                            $resolved[$slot]=@{target=$null;inMainModule=$false}
                        }
                    } catch {$issues.Add(@{stage='resolve';slot=$slot;error=$_.Exception.Message})}
                }
                $item.method=$resolved[$slot]
            }else{
                $item.tableOutsideMainModule=$true
            }
        }
        $observations.Add($item)
    }
}
# Existing hooks are not ours. Refuse rather than removing them.
if(@(Get-Hooks | Where-Object at -in $targets).Count){throw 'Existing target hook found; remove it explicitly before this capture'}
# Exclude prior exact events before any hook ID is reused. Identical new
# events can also be excluded: observations are not exact event counts.
foreach($e in (Get-Snapshot)){
    if($e.source -eq 'native' -and $e.at -in $targets){
        [void]$seen.Add((ConvertTo-Json -InputObject $e -Depth 12 -Compress))
    }
}
try {
    foreach($at in $targets){
        $ids[$at]=(Invoke-NativeJson "({id:phoenix.native.hook('$at',64)})").id
    }
    $initial=@(Get-Hooks | Where-Object at -in $targets)
    Write-Host 'Keep volume unchanged for idle baseline.'
    1..4 | ForEach-Object {Collect 'idle'; Start-Sleep -Milliseconds 250}
    $idle=@(Get-Hooks | Where-Object at -in $targets)
    Write-Host 'NOW: click one audible user volume from 100% to about 150% once. Do not arm the probe.'
    $watch=[Diagnostics.Stopwatch]::StartNew()
    while($watch.Elapsed.TotalSeconds -lt 12){
        Collect 'interaction'
        Start-Sleep -Milliseconds 200
    }
    $final=@(Get-Hooks | Where-Object at -in $targets)
} catch {
    $issues.Add(@{stage='capture';error=$_.Exception.Message})
} finally {
    foreach($at in $ids.Keys){
        try{
            $ok=(Invoke-NativeJson "({removed:phoenix.native.unhook($($ids[$at]))})").removed
            $cleanup.Add(@{at=$at;removed=$ok})
        } catch {$cleanup.Add(@{at=$at;removed=$false;error=$_.Exception.Message})}
    }
}
$functions=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) 'volume-method-capture.json'
function Save-Report {
    [ordered]@{
        validatedCall=$check.code[0];initial=$initial;idle=$idle;final=$final
        observations=$observations.ToArray();resolved=$resolved;cleanup=$cleanup.ToArray()
        functions=$functions.ToArray();issues=$issues.ToArray()
        limitations='Entry observations only; duplicate snapshots and pre-existing identical events suppressed. Table slots read after event, not atomically at call. No captured heap dereferences, raw IDs or argument export. No gain measurement or writes.'
    } | ConvertTo-Json -Depth 30 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
Save-Report
foreach($target in @($resolved.Values | Where-Object inMainModule | ForEach-Object target | Sort-Object -Unique | Select-Object -First 4)){
    try{$functions.Add((Get-Function $target 2500))}
    catch{$issues.Add(@{at=$target;stage='decode';error=$_.Exception.Message})}
    Save-Report
}
Write-Host "Report: $output"
