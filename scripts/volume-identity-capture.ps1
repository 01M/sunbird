# VolumeBooster research: build 2383 only. Temporary observation hooks only; no gain substitutions.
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
if (-not $process.Count) { throw 'Start the existing minimal v13 client first.' }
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

# Phase 1: correlate key-like words without claiming they are user IDs.
# The built-in observer records raw argument snapshots locally. Export
# only equality aliases and numeric volume; never export args/peek/thread IDs.
$state=Invoke-Native 'phoenix.native.volumeBoostProbe("status")'
if($state -notmatch 'mode: stock;' -or $state -match 'unavailable'){throw 'Set minimal v13 to stock before capture.'}
$targets=@('+0x6067f70','+0x86b2a10','+0xfae7210')
foreach($pair in @(@{site='+0x59cc23e';target=0x6067f70},@{site='+0xb5b65e6';target=0xfae7210})){
    $line=(Invoke-NativeJson "({code:phoenix.native.dis('$($pair.site)',1)})").code[0]
    $m=[regex]::Match($line,'\bcall\s+([0-9a-f]{8,16})h\b','IgnoreCase')
    if(-not $m.Success -or ((Get-Address $m.Groups[1].Value)-$base) -ne $pair.target){throw "Unexpected call at $($pair.site)"}
}
function Get-Hooks { (Invoke-NativeJson '({hooks:phoenix.native.hooks()})').hooks }
function Get-Snapshot { foreach($e in (Invoke-RestMethod -Uri "$endpoint/events?limit=256" -Headers $headers -TimeoutSec 5)){ $e } }
$aliases=@{}
function Word-Alias([string]$Hex){
    if(-not $Hex -or $Hex -notmatch '^(?:0x)?[0-9a-f]{1,16}$'){return $null}
    $canonical=([Convert]::ToUInt64(($Hex -replace '^0x',''),16)).ToString('x16')
    if($canonical -eq '0000000000000000'){return 'zero'}
    if(-not $aliases.ContainsKey($canonical)){$aliases[$canonical]='K{0:d3}' -f ($aliases.Count+1)}
    return $aliases[$canonical]
}
function Peek-Bytes($e,[int]$index){
    if(-not $e.peek[$index]){return ,([byte[]]@())}
    try{return ,([byte[]]($e.peek[$index].Trim() -split '\s+' | ForEach-Object {[Convert]::ToByte($_,16)}))}
    catch{return ,([byte[]]@())}
}
# Equality aliases for captured content, distinct from address/word aliases.
# Do not read from retained heap addresses: use entry-time snapshots only.
function Peek-Aliases($e,[int]$index){
    $b=Peek-Bytes $e $index
    if($b.Length -lt 8){return $null}
    $w0=Word-Alias ([BitConverter]::ToUInt64($b,0).ToString('x16'))
    $w1=if($b.Length -ge 16){Word-Alias ([BitConverter]::ToUInt64($b,8).ToString('x16'))}else{$null}
    return @{first=$w0;second=$w1}
}
$phases=@(
    @{name='A1';instruction='Участник A (первый человек): немного измени его громкость.'},
    @{name='B1';instruction='Участник B (ДРУГОЙ человек): немного измени его громкость.'},
    @{name='A2';instruction='Снова участник A (тот же, что в A1): измени его громкость.'},
    @{name='B2';instruction='Снова участник B (тот же, что в B1): измени его громкость.'}
)
Write-Host 'Выбери двух разных участников одного звонка. Запомни, кто A и кто B. Исходная громкость и точные проценты не важны.'
$results=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) 'volume-identity-capture-v2.json'
function Save-Report {
    [ordered]@{
        build=2383;revision=2;mode='stock';phases=$results.ToArray()
        limitations='Aliases represent exact 64-bit equality only, not semantic identity. Generic observer peeks only first 16 bytes, not complete participant keys. Peek aliases describe only existing 8-byte chunks, not decoded IDs; pointer equality is not identity. Phase labels are user-controlled, unrelated asynchronous events may appear. Deduplication may suppress identical fresh events; event ring and hook caps may omit hits. No final leaf correlation or reconnect proof. Temporary observer hooks record raw snapshots locally; report exports aliases only.'
    } | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
foreach($phase in $phases){
    Write-Host ""
    Write-Host "Следующая фаза: $($phase.name) — $($phase.instruction)"
    [void](Read-Host 'Нажми Enter здесь для начала записи. Только потом переходи в Discord')
    if(@(Get-Hooks | Where-Object at -in $targets).Count){throw 'Existing target hook found; do not remove another observer.'}
    $ids=@{}
    $seen=[System.Collections.Generic.HashSet[string]]::new()
    $events=[System.Collections.Generic.List[object]]::new()
    $cleanup=[System.Collections.Generic.List[object]]::new()
    $counts=@()
    $errorStage=$null
    foreach($e in (Get-Snapshot)){
        if($e.source -eq 'native' -and $e.at -in $targets){
            [void]$seen.Add((ConvertTo-Json -InputObject $e -Depth 12 -Compress))
        }
    }
    try {
        foreach($at in $targets){$ids[$at]=(Invoke-NativeJson "({id:phoenix.native.hook('$at',64)})").id}
        Write-Host "ЗАПИСЬ ИДЁТ: $($phase.instruction)"
        Write-Host 'Открой меню нужного человека, немного сдвинь ползунок. Любое новое значение. Других участников не трогай.'
        [void](Read-Host 'Вернись в PowerShell и нажми Enter после изменения')
        # Snapshot while hooks remain installed, then take counts. No raw
        # event content is printed or stored to the report.
        foreach($e in (Get-Snapshot)){
            if($e.source -ne 'native' -or $e.at -notin $targets -or $e.hook -ne $ids[$e.at]){continue}
            if(-not $seen.Add((ConvertTo-Json -InputObject $e -Depth 12 -Compress))){continue}
            if($e.at -eq '+0x6067f70'){
                if($e.caller -notin @('+0x59cc243','+0x59cc957')){continue}
                $bytes=Peek-Bytes $e 3
                $v=if($bytes.Length -ge 4){[BitConverter]::ToSingle($bytes,0)}else{[float]::NaN}
                $events.Add(@{stage='native-map';kind=if($e.caller -eq '+0x59cc243'){'default'}else{'stream'};key=(Word-Alias $e.args[1]);keyPeek=(Peek-Aliases $e 1);value=if([float]::IsFinite($v)){$v}else{$null}})
            } elseif($e.at -eq '+0x86b2a10'){
                $events.Add(@{stage='gain-constructor';word1=(Word-Alias $e.args[1]);word2=(Word-Alias $e.args[2]);word1Peek=(Peek-Aliases $e 1);word2Peek=(Peek-Aliases $e 2)})
            } elseif($e.at -eq '+0xfae7210'){
                if($e.caller -ne '+0xb5b65eb'){continue}
                $bytes=Peek-Bytes $e 2
                if($bytes.Length -lt 16 -or [BitConverter]::ToUInt64($bytes,0) -ne 11){continue}
                $events.Add(@{stage='participant-dispatch';connection=(Word-Alias $e.args[1]);firstKeyWord=(Word-Alias ([BitConverter]::ToUInt64($bytes,8).ToString('x16')))})
            }
        }
        $counts=@(Get-Hooks | Where-Object at -in $targets | ForEach-Object {@{at=$_.at;hits=$_.hits;possiblyCapped=($_.hits -ge 64)}})
    } catch {
        # Exception text can include request/response details; do not export.
        $errorStage='capture failed; inspect local console'
        Write-Warning 'Capture failed; cleanup will run.'
    } finally {
        foreach($at in $ids.Keys){
            try{$ok=(Invoke-NativeJson "({removed:phoenix.native.unhook($($ids[$at]))})").removed;$cleanup.Add(@{at=$at;removed=$ok})}
            catch{$cleanup.Add(@{at=$at;removed=$false})}
        }
    }
    $results.Add(@{phase=$phase.name;events=$events.ToArray();counts=$counts;cleanup=$cleanup.ToArray();error=$errorStage})
    Save-Report
    Write-Host "$($phase.name): $($events.Count) записей без исходных идентификаторов"
    if(-not @($events | Where-Object stage -eq 'native-map').Count){Write-Warning 'Нет наблюдений native-map в этой фазе. Продолжить можно, но фаза может оказаться неполной.'}
    if($errorStage -or @($cleanup | Where-Object { -not $_.removed }).Count){throw 'Capture or cleanup incomplete; stop and inspect report. Restart client if an observer remains.'}
}
Write-Host "Report: $output"
