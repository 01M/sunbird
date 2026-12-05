# Active scoped mute/unmute experiment. Build 2498; manual restore gate retained.
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$exe = Join-Path $root 'app\Discord.exe'
$expected = '30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898'
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $expected) {
    throw 'Unexpected Phoenix executable. Do not reuse build-specific addresses.'
}
$process = @(Get-Process -Name Discord -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exe })
if (-not $process.Count) { throw 'Start the active scoped minimal client first.' }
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

$ready=(Invoke-NativeJson '({ready:phoenix.native.volumeScopeActiveRevision===1 && phoenix.native.volumeScope2498ActiveRevision===1 && typeof phoenix.native.volumeScope2498ShadowReady==="function" && phoenix.native.volumeScope2498ShadowReady() && typeof phoenix.native.volumeScopeLifecycleRevision==="undefined" && phoenix.native.volumeScopeSnapshotRevision===1 && typeof phoenix.native.volumeScopeSnapshot==="function" && typeof phoenix.native.volumeScopeStartPhase==="function"})').ready
if(-not $ready){throw 'Нужна готовая active DLL для 2498 с volumeScopeSnapshotRevision=1.'}
$idA=Read-Host 'Discord User ID A (строка)'
$idB=Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){throw 'Invalid IDs'}
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress

$results=[System.Collections.Generic.List[object]]::new()
$issues=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) "volume-scope-active-mute-2498-v1-$([guid]::NewGuid().ToString('N').Substring(0,8)).json"
function Save-Report {
    [ordered]@{build=2498;activeRevision=1;active2498Revision=1;snapshotRevision=1;returnPolicy='output-tag-2';steps=$results.ToArray();issues=$issues.ToArray();limitations='Operator actions and cumulative completed setter arguments, not PCM or independent mute-state measurement. One unchanged connection. Manual restore gate retained. No raw IDs or pointers.'} |
        ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
function Test-Clean($r){
    if($r.labels.Count -ne 3 -or $r.expired -or $r.blocked -or $r.invalid -ne 0 -or $r.unbound -ne 0 -or $r.replay -ne 0 -or $r.replay_unbound -ne 0 -or $r.overlap -ne 0){return $false}
    foreach($c in $r.labels){
        if($c.rejected -ne 0 -or $c.wrong_lookup -ne 0 -or $c.wrong_update -ne 0 -or $c.wrong_return -ne 0 -or $c.nested -ne 0 -or $c.dispatch -ne $c.matched -or $c.dispatch -ne $c.lookup -or $c.dispatch -ne $c.update){return $false}
        if($c.matched -ne ($c.modified+$c.max_stock+$c.zero_stock+$c.low_stock)){return $false}
    }
    return ($r.labels[1].dispatch -eq 0 -and $r.labels[2].dispatch -eq 0)
}
function Get-Snapshot {
    for($i=0;$i -lt 5;$i++){
        try{return (Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeSnapshot())')}
        catch{if($_.Exception.Message -notmatch 'in flight' -or $i -eq 4){throw};Start-Sleep -Milliseconds 250}
    }
}
function Save-Step($name,$report,$passed){
    $results.Add(@{step=$name;report=$report;passed=[bool]$passed})
    Save-Report
    Write-Host "$name : passed=$passed; A matched=$($report.labels[0].matched); modified=$($report.labels[0].modified); last=$($report.labels[0].last_input) -> $($report.labels[0].last_output); pending=$($report.pending_restore)"
    if(-not $passed){throw "Step $name failed; report saved."}
}
function Test-BoostMax($c){
    return ($null -ne $c.last_input -and $c.last_input -ge 1.99 -and $c.last_input -le 2 -and $c.last_output -gt 2 -and $c.last_output -le 4 -and [Math]::Abs($c.last_output-2*$c.last_input) -lt 0.000002)
}
function Ask-Step([string]$action){
    Write-Host "ЗАПИСЬ ИДЁТ: $action"
    [void](Read-Host 'Выполни только это действие, вернись сюда и нажми Enter')
    Start-Sleep -Seconds 2
}
Write-Host "Report: $output"
Write-Warning 'Уменьши общую громкость системы/наушников. Слушать участников не нужно. Не меняй канал и не трогай B.'
Write-Host 'До записи: A не заглушён локально, установи ему 50%.'
[void](Read-Host 'Enter, когда готов')
$armed=$false
$completed=$false
try {
    $armed=(Invoke-NativeJson "({ok:phoenix.native.volumeScopeStartPhase($a,$b,'boostA')})").ok
    if(-not $armed){throw 'Boost scope not started'}
    $r=Get-Snapshot
    Save-Step 'boost-start' $r ((Test-Clean $r) -and -not $r.pending_restore -and $r.labels[0].dispatch -eq 0)
    Ask-Step 'Поставь A на 200%.'
    $r=Get-Snapshot
    $t=$r.labels[0]
    Save-Step 'boost200' $r ((Test-Clean $r) -and $r.pending_restore -and $t.modified -gt 0 -and (Test-BoostMax $t))
    $prev=$t
    Ask-Step 'Локально замьюти A через контекстное меню. Ползунок не трогай.'
    $r=Get-Snapshot
    $t=$r.labels[0]
    $delta=$t.matched-$prev.matched
    Save-Step 'mute' $r ((Test-Clean $r) -and $r.pending_restore -and $delta -gt 0 -and ($t.zero_stock-$prev.zero_stock) -eq $delta -and $t.modified -eq $prev.modified -and $null -ne $t.last_input -and $t.last_input -eq 0 -and $t.last_output -eq 0)
    $prev=$t
    Ask-Step 'Размьюти A. Ползунок не трогай.'
    $r=Get-Snapshot
    $t=$r.labels[0]
    $delta=$t.matched-$prev.matched
    Save-Step 'unmute' $r ((Test-Clean $r) -and $r.pending_restore -and $delta -gt 0 -and ($t.modified-$prev.modified) -eq $delta -and (Test-BoostMax $t))
    $last=$t
    $r=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
    $armed=$false
    Save-Step 'boost-finish' $r ((Test-Clean $r) -and $r.pending_restore -and $r.labels[0].matched -eq $last.matched -and $r.labels[0].modified -eq $last.modified -and (Test-BoostMax $r.labels[0]))
    $armed=(Invoke-NativeJson "({ok:phoenix.native.volumeScopeStartPhase($a,$b,'restoreA')})").ok
    if(-not $armed){throw 'Restore scope not started'}
    Ask-Step 'Поставь A на 50%.'
    $r=Get-Snapshot
    $t=$r.labels[0]
    Save-Step 'restore50' $r ((Test-Clean $r) -and $r.pending_restore -and $t.matched -gt 0 -and $t.modified -eq 0 -and $null -ne $t.last_input -and [Math]::Abs($t.last_input-0.14358729) -lt 0.00001 -and $t.last_input -eq $t.last_output)
    Ask-Step 'Поставь A обратно на 200%.'
    $r=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
    $armed=$false
    $t=$r.labels[0]
    Save-Step 'restore200' $r ((Test-Clean $r) -and -not $r.pending_restore -and $t.modified -eq 0 -and $t.max_stock -gt 0 -and $t.last_input -ge 1.99 -and $t.last_input -le 2 -and $t.last_input -eq $t.last_output)
    $completed=$true
}catch{
    $issues.Add(@{stage='capture';error=$_.Exception.Message})
    throw
}finally{
    if($armed){
        try{[void](Invoke-NativeJson '({ok:phoenix.native.volumeScopeCancel()})')}
        catch{$issues.Add(@{stage='cancel';error=$_.Exception.Message});Write-Warning 'Cancel не завершён: повтори volumeScopeCancel() в DevTools.'}
    }
    Save-Report
    if(-not $completed){
        Write-Warning 'Эксперимент не завершён. Останови усиление через volumeScopeCancel() в DevTools, размьюти A при необходимости, верни штатную громкость. Если есть pending restore, запусти volume-scope-active-2498.ps1 -RestoreOnly A. Не начинай новый boost при неизвестном состоянии.'
    }
    Write-Host "Report: $output"
}
