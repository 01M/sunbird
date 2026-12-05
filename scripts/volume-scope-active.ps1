# VolumeBooster research: build 2383 only. Bounded local scoped gain, manual restore required.
[CmdletBinding()]
param(
    [ValidateSet('None','A','B')]
    [string]$RestoreOnly = 'None'
)

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$exe = Join-Path $root 'app\Discord.exe'
$expected = '2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945'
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

$ready=(Invoke-NativeJson '({ready:phoenix.native.volumeScopeActiveRevision===1 && typeof phoenix.native.volumeScopeStartPhase==="function"})').ready
if(-not $ready){throw 'Нужна DLL с обоими флагами SUNBIRD_VOLUME_SCOPE_SHADOW=1 и SUNBIRD_VOLUME_SCOPE_ACTIVE=1.'}
$idA=Read-Host 'Discord User ID A (строка)'
$idB=Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){throw 'Invalid IDs'}
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress
$results=[System.Collections.Generic.List[object]]::new()
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-scope-active-v1-$runId.json"
function Save-Report {
    [ordered]@{build=2383;activeRevision=1;mode='scoped-active';restoreOnly=$RestoreOnly;phases=$results.ToArray();limitations='Counts and last completed setter arguments, not PCM. One unchanged voice connection required. Manual restore, no replay or SEH validation. No raw IDs or pointers.'} |
        ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
function Test-Clean($r){
    if($r.labels.Count -ne 3 -or $r.expired -or $r.blocked -or $r.invalid -ne 0 -or $r.unbound -ne 0 -or $r.replay -ne 0 -or $r.overlap -ne 0){return $false}
    foreach($c in $r.labels){
        if($c.rejected -ne 0 -or $c.dispatch -ne $c.matched -or $c.dispatch -ne $c.lookup -or $c.dispatch -ne $c.update){return $false}
    }
    return $true
}
$jobs=if($RestoreOnly -ne 'None'){
    @(@{phase="restore$RestoreOnly";target=$RestoreOnly;instruction="Только участник ${RestoreOnly}: 199% -> 200%. Проверь обычную громкость."})
}else{
    @(
        @{phase='stock';target='None';instruction='Оба участника: 199% -> 200%. Послушай тихий источник каждого.'},
        @{phase='boostA';target='A';instruction='A: 199% -> 200%, послушай. B: 199% -> 200%, проверь отсутствие усиления. A: 0%, затем низкое значение, затем 200%. Снова послушай A.'},
        @{phase='restoreA';target='A';instruction='Только A: 199% -> 200%. Послушай обычную громкость.'},
        @{phase='boostB';target='B';instruction='B: 199% -> 200%, послушай. A: 199% -> 200%, проверь отсутствие усиления. B: 0%, затем низкое значение, затем 200%. Снова послушай B.'},
        @{phase='restoreB';target='B';instruction='Только B: 199% -> 200%. Послушай обычную громкость.'}
    )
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
        Write-Host $job.instruction
        [void](Read-Host 'Вернись сюда и нажми Enter после действий')
        $r=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
        $armed=$false
        $i=if($job.target -eq 'A'){0}else{1}
        $t=$r.labels[$i]
        $o=$r.labels[1-$i]
        $passed=(Test-Clean $r) -and $r.labels[2].dispatch -eq 0 -and $r.labels[2].modified -eq 0
        if($phase -eq 'stock'){
            $passed=$passed -and -not $r.pending_restore -and $r.labels[0].max_stock -gt 0 -and $r.labels[1].max_stock -gt 0 -and $r.labels[0].modified -eq 0 -and $r.labels[1].modified -eq 0
        }elseif($phase.StartsWith('boost')){
            $passed=$passed -and $r.pending_restore -and $t.modified -gt 0 -and $t.zero_stock -gt 0 -and $t.low_stock -gt 0 -and $o.max_stock -gt 0 -and $o.modified -eq 0 -and $t.last_input -ge 1.99 -and $t.last_input -le 2 -and $t.last_output -gt 2 -and $t.last_output -le 4 -and [Math]::Abs($t.last_output-2*$t.last_input) -lt 0.000002 -and $o.last_input -eq $o.last_output
        }else{
            $passed=$passed -and -not $r.pending_restore -and $t.max_stock -gt 0 -and $t.modified -eq 0 -and $o.dispatch -eq 0 -and $t.last_input -ge 1.99 -and $t.last_input -le 2 -and $t.last_input -eq $t.last_output
        }
        $results.Add(@{phase=$phase;report=$r;passed=[bool]$passed})
        Save-Report
        Write-Host "$phase : A modified=$($r.labels[0].modified), B modified=$($r.labels[1].modified), pending=$($r.pending_restore), passed=$passed"
        if(-not $passed){throw 'Phase failed; report saved. Stop, restore stock manually before any next boost.'}
    }
}finally{
    if($armed){
        try{[void](Invoke-NativeJson '({ok:phoenix.native.volumeScopeCancel()})')}
        catch{Write-Warning 'Cancel did not complete; stop listening, retry cancel in DevTools.'}
    }
    Write-Host "Report: $output"
    Write-Warning 'Если эксперимент прерван: volumeScopeCancel() в DevTools, вручную вернуть обычную громкость обоих участников. Для ожидающего восстановления запусти скрипт с -RestoreOnly A или B (того, кого усиливали). Не продолжай усиление при неизвестном состоянии.'
}
