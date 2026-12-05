# VolumeBooster research: build 2498 only. Bounded local scoped gain, manual restore required.
[CmdletBinding()]
param(
    [ValidateSet('None','A','B')]
    [string]$RestoreOnly = 'None',
    [ValidateSet('Both','A','B')]
    [string]$Target = 'Both'
)
if($RestoreOnly -ne 'None' -and $Target -ne 'Both'){throw 'Use either -RestoreOnly or -Target.'}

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

$ready=(Invoke-NativeJson '({ready:phoenix.native.volumeScopeActiveRevision===1 && phoenix.native.volumeScope2498ActiveRevision===1 && typeof phoenix.native.volumeScope2498ShadowReady==="function" && phoenix.native.volumeScope2498ShadowReady() && typeof phoenix.native.volumeScopeLifecycleRevision==="undefined" && typeof phoenix.native.volumeScopeStartPhase==="function"})').ready
if(-not $ready){throw 'Нужна готовая active DLL для 2498.'}
$idA=Read-Host 'Discord User ID A (строка)'
$idB=Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){throw 'Invalid IDs'}
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress
$results=[System.Collections.Generic.List[object]]::new()
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-scope-active-2498-v1-$runId.json"
function Save-Report {
    [ordered]@{build=2498;activeRevision=1;active2498Revision=1;returnPolicy='output-tag-2';mode='scoped-active';restoreOnly=$RestoreOnly;target=$Target;phases=$results.ToArray();limitations='Counts and last completed setter arguments, not PCM. One unchanged voice connection required. Manual restore, no replay or SEH validation. No raw IDs or pointers.'} |
        ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
function Test-Clean($r){
    if($r.labels.Count -ne 3 -or $r.expired -or $r.blocked -or $r.invalid -ne 0 -or $r.unbound -ne 0 -or $r.replay -ne 0 -or $r.replay_unbound -ne 0 -or $r.overlap -ne 0){return $false}
    foreach($c in $r.labels){
        if($c.rejected -ne 0 -or $c.wrong_lookup -ne 0 -or $c.wrong_update -ne 0 -or $c.wrong_return -ne 0 -or $c.nested -ne 0 -or $c.matched -ne ($c.modified+$c.max_stock+$c.zero_stock+$c.low_stock) -or $c.dispatch -ne $c.matched -or $c.dispatch -ne $c.lookup -or $c.dispatch -ne $c.update){return $false}
    }
    return $true
}

function Restore-Job([string]$label){
    @{phase="restore$label";target=$label;instruction=@("$($label): установи 50%.","$($label): установи 200%.")}
}
function Boost-Job([string]$label,[string]$other){
    @{phase="boost$label";target=$label;instruction=@(
        "$($label): установи 50%.",
        "$($label): установи 200%.",
        "$($other): установи 50%.",
        "$($other): установи 200%.",
        "$($label): установи ровно 0%, не закрывай меню, подожди 3 секунды.",
        "$($label): установи 50%.",
        "$($label): установи 200%.")}
}
$jobs=if($RestoreOnly -ne 'None'){
    @(Restore-Job $RestoreOnly)
}else{
    @(
        @{phase='stock';target='None';instruction=@('A: установи 50%.','A: установи 200%.','B: установи 50%.','B: установи 200%.')}
        (Boost-Job 'A' 'B')
        (Restore-Job 'A')
        (Boost-Job 'B' 'A')
        (Restore-Job 'B')
    )
}
if($RestoreOnly -eq 'None' -and $Target -ne 'Both'){
    $jobs=@($jobs | Where-Object {$_.phase -eq 'stock' -or $_.target -eq $Target})
}
Write-Host "Report: $output"
Write-Warning 'Уменьши общую громкость системы/наушников. Тихий источник. Не выходи из звонка до восстановления. При любом дискомфорте сразу уменьши громкость.'
$armed=$false
try {
    foreach($job in $jobs){
        $phase=$job.phase
        [void](Read-Host "$phase — Enter для старта")
        $phaseJson=ConvertTo-Json -InputObject $phase -Compress
        $armed=(Invoke-NativeJson "({ok:phoenix.native.volumeScopeStartPhase($a,$b,$phaseJson)})").ok
        if(-not $armed){throw 'Scope not started'}
        $step=0
        foreach($instruction in $job.instruction){
            $step++
            Write-Host "ЗАПИСЬ ИДЁТ ($step/$($job.instruction.Count)): $instruction"
            [void](Read-Host 'Выполни только это действие, затем Enter')
            Start-Sleep -Seconds 2
        }
        $r=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
        $armed=$false
        $i=if($job.target -eq 'A'){0}else{1}
        $t=$r.labels[$i]
        $o=$r.labels[1-$i]
        $passed=(Test-Clean $r) -and $r.labels[2].dispatch -eq 0 -and $r.labels[2].modified -eq 0
        if($phase -eq 'stock'){
            $passed=$passed -and -not $r.pending_restore -and $r.labels[0].max_stock -gt 0 -and $r.labels[1].max_stock -gt 0 -and $r.labels[0].modified -eq 0 -and $r.labels[1].modified -eq 0
            foreach($c in $r.labels[0..1]){
                $passed=$passed -and $c.last_input -ge 1.99 -and $c.last_input -le 2 -and $c.last_input -eq $c.last_output
            }
        }elseif($phase.StartsWith('boost')){
            $passed=$passed -and $r.pending_restore -and $t.modified -gt 0 -and $t.zero_stock -gt 0 -and $t.low_stock -gt 0 -and $o.max_stock -gt 0 -and $o.modified -eq 0 -and $t.last_input -ge 1.99 -and $t.last_input -le 2 -and $t.last_output -gt 2 -and $t.last_output -le 4 -and [Math]::Abs($t.last_output-2*$t.last_input) -lt 0.000002 -and $o.last_input -ge 1.99 -and $o.last_input -le 2 -and $o.last_input -eq $o.last_output
        }else{
            $passed=$passed -and -not $r.pending_restore -and $t.max_stock -gt 0 -and $t.modified -eq 0 -and $o.dispatch -eq 0 -and $t.last_input -ge 1.99 -and $t.last_input -le 2 -and $t.last_input -eq $t.last_output
        }
        $results.Add(@{phase=$phase;report=$r;passed=[bool]$passed})
        Save-Report
        Write-Host "$phase : A modified=$($r.labels[0].modified), B modified=$($r.labels[1].modified), pending=$($r.pending_restore), passed=$passed"
        if(-not $passed){
            if($phase.StartsWith('boost')){
                Write-Host "Target: modified=$($t.modified); zero_stock=$($t.zero_stock); low_stock=$($t.low_stock); last=$($t.last_input) -> $($t.last_output)"
                Write-Host "Other: modified=$($o.modified); max_stock=$($o.max_stock); last=$($o.last_input) -> $($o.last_output)"
                if($t.zero_stock -eq 0){Write-Warning 'Не зарегистрирован вызов setter с точно нулевым gain. Проверка 0% не пройдена.'}
                if($o.max_stock -eq 0){Write-Warning 'Не зарегистрировано штатное максимальное значение второго участника.'}
            }
            throw 'Phase failed; report saved. Stop, restore stock manually before any next boost.'
        }
    }
}finally{
    if($armed){
        try{[void](Invoke-NativeJson '({ok:phoenix.native.volumeScopeCancel()})')}
        catch{Write-Warning 'Cancel did not complete; stop listening, retry cancel in DevTools.'}
    }
    Write-Host "Report: $output"
    Write-Warning 'Если эксперимент прерван: volumeScopeCancel() в DevTools, вручную вернуть обычную громкость обоих участников. Для ожидающего восстановления запусти скрипт с -RestoreOnly A или B (того, кого усиливали). Не продолжай усиление при неизвестном состоянии.'
}
