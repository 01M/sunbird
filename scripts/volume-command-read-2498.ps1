# Build 2498 read-only named volume getter probe; no setter calls.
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
if (-not $process.Count) { throw 'Start the shadow minimal client first.' }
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

$ready=(Invoke-NativeJson '({ready:phoenix.native.volumeCommandReadRevision===2 && typeof phoenix.native.volumeCommandRead==="function" && phoenix.native.volumeScope2498ShadowRevision===1 && phoenix.native.volumeScope2498ShadowReady() && typeof phoenix.native.volumeScopeActiveRevision==="undefined" && typeof phoenix.native.volumeScopeLifecycleRevision==="undefined"})').ready
if(-not $ready){throw 'Нужна новая stock-only DLL с volumeCommandReadRevision=2.'}
$own=Read-Host 'Свой Discord User ID (аккаунт, который сейчас открыт)'
$idA=Read-Host 'Discord User ID A'
$idB=Read-Host 'Discord User ID B'
foreach($id in @($own,$idA,$idB)){
    $parsed=[uint64]0
    if($id -notmatch '^[1-9][0-9]{0,19}$' -or -not [uint64]::TryParse($id,[ref]$parsed)){throw 'Invalid ID'}
}
if(@(@($own,$idA,$idB) | Select-Object -Unique).Count -ne 3){throw 'IDs must be distinct'}
$o=ConvertTo-Json -InputObject $own -Compress
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress
$rows=[System.Collections.Generic.List[object]]::new()
$output=Join-Path (Get-Location) ("volume-command-read-2498-v4-"+[guid]::NewGuid().ToString('N').Substring(0,8)+".json")
$restoration = [ordered]@{operatorConfirmed=$false;readbackMatchesOriginal=$false;status='not-started'}
function Save-Report {
    [ordered]@{build=2498;revision=4;runtimeRevision=2;mode='getter-only';scale='stock-gain-times-100';phases=$rows.ToArray();restoration=$restoration;limitations='UI values operator-confirmed. Getter reply numeric ok only; comparison uses independently measured stock gain times 100 at UI 50 and 200, not slider percent. Explicit account verified by get_state; absent main preference permitted, mismatch rejected. No setters or raw IDs retained. Original values are held only in script memory; restoration is manual and comparison is against original getter readback, not a proof of persistence.'} |
        ConvertTo-Json -Depth 10 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
Write-Host "Report: $output"
Write-Host 'Никакого усиления. Не меняй аккаунт или канал во время теста. A и B не заглушены.'
# Reference values from prior scoped audio setter reports, not fitted
# from the getter under test. Other UI values deliberately unsupported.
function Expected-Raw([int]$percent){
    switch($percent){
        50 { return 14.358729 }
        200 { return 199.52623 }
        default { throw 'Unverified UI coordinate' }
    }
}
function Read-Phase([string]$name,[int]$expectedA,[int]$expectedB){
    $rawA=Expected-Raw $expectedA
    $rawB=Expected-Raw $expectedB
    try {
        $r=Invoke-NativeJson "({a:phoenix.native.volumeCommandRead($o,$a),b:phoenix.native.volumeCommandRead($o,$b)})"
        $pass=($null -ne $r.a -and $null -ne $r.b -and [Math]::Abs($r.a-$rawA) -lt 0.001 -and [Math]::Abs($r.b-$rawB) -lt 0.001)
        $rows.Add(@{phase=$name;expectedA=$expectedA;expectedB=$expectedB;expectedRawA=$rawA;expectedRawB=$rawB;a=$r.a;b=$r.b;passed=$pass})
        Save-Report
        Write-Host "$name : A=$($r.a) (expected $rawA), B=$($r.b) (expected $rawB), passed=$pass"
        if(-not $pass){throw 'Getter value mismatch; stop.'}
    } catch {
        if(-not $rows.Count -or $rows[$rows.Count-1].phase -ne $name){
            $rows.Add(@{phase=$name;passed=$false;error='getter request failed; see local console'})
            Save-Report
        }
        throw
    }
}
function Test-StockRaw($value) {
    if ($null -eq $value -or $value -is [string] -or $value -is [bool]) { return $false }
    try {
        $raw = [double]$value
        return ([double]::IsFinite($raw) -and $raw -ge 0 -and $raw -le 200)
    } catch { return $false }
}

# No changes before the original baseline is read and the operator is ready
# to restore both original UI settings. Do not retain arbitrary raw values
# or account identifiers in the report.
[void](Read-Host 'До изменений запомни исходные проценты A и B (оба не заглушены). Не меняй их до следующего приглашения. Enter для исходного чтения')
$original = Invoke-NativeJson "({a:phoenix.native.volumeCommandRead($o,$a),b:phoenix.native.volumeCommandRead($o,$b)})"
if (!(Test-StockRaw $original.a) -or !(Test-StockRaw $original.b)) {
    throw 'Original stock getter baseline unavailable; do not change volumes.'
}
$restoration.status = 'pending'
Save-Report
try {
    [void](Read-Host 'Проверь: A=50%, B=200%, оба не заглушены. Если уже так, ничего не меняй. Enter для чтения')
    Read-Phase 'initial' 50 200
    [void](Read-Host 'Только A: установи 200%, затем Enter')
    Read-Phase 'A200' 200 200
    [void](Read-Host 'Только B: установи 50%, затем Enter')
    Read-Phase 'B50' 200 50
} finally {
    # Never call a setter. Restore through ordinary UI even after a failed
    # phase. Process termination/Ctrl+C may prevent this prompt; the operator
    # must still restore both original percentages manually.
    Write-Warning 'Верни исходные значения A и B через обычный интерфейс. Не переключай аккаунт. Если участники недоступны, восстанови при первой возможности.'
    try {
        $answer = Read-Host 'Оба исходных значения восстановлены? Введи YES только если да'
        if ($answer -ceq 'YES') {
            $restoration.operatorConfirmed = $true
            $restored = Invoke-NativeJson "({a:phoenix.native.volumeCommandRead($o,$a),b:phoenix.native.volumeCommandRead($o,$b)})"
            $restoration.readbackMatchesOriginal = (
                (Test-StockRaw $restored.a) -and (Test-StockRaw $restored.b) -and
                [Math]::Abs($restored.a-$original.a) -lt 0.001 -and
                [Math]::Abs($restored.b-$original.b) -lt 0.001
            )
            $restoration.status = if ($restoration.readbackMatchesOriginal) { 'verified' } else { 'mismatch' }
        } else {
            $restoration.status = 'unconfirmed'
        }
    } catch {
        $restoration.status = 'readback-failed'
        Write-Warning 'Не удалось проверить восстановление через getter. Проверь исходные значения вручную.'
    } finally {
        Save-Report
        Write-Host "Report: $output"
    }
}
if ($restoration.status -ne 'verified') {
    throw 'Restoration not verified; do not accept this trial as complete.'
}
