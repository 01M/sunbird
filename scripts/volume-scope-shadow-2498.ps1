# VolumeBooster research: build 2498 only. Stock-only scope; no gain substitutions.
[CmdletBinding()]
param(
    [ValidateSet('A1','B1','A2','B2','A3','B3')]
    [string]$StartPhase = 'A1'
)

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

# Shadow build installs its own scoped pass-through hooks at startup.
$ready=(Invoke-NativeJson '({ready:phoenix.native.volumeScopeRevision===1 && phoenix.native.volumeScope2498ShadowRevision===1 && typeof phoenix.native.volumeScope2498ShadowReady==="function" && phoenix.native.volumeScope2498ShadowReady() && typeof phoenix.native.volumeScopeActiveRevision==="undefined" && typeof phoenix.native.volumeScopeLifecycleRevision==="undefined"})').ready
if(-not $ready){throw 'Нужна готовая stock-only DLL для 2498.'}
$idA=Read-Host 'Discord User ID A (строка)'
$idB=Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){throw 'Invalid IDs'}
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress
$results=[System.Collections.Generic.List[object]]::new()
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-scope-shadow-2498-v1-$runId.json"
function Save-Report {
    [ordered]@{build=2498;scopeRevision=1;shadow2498Revision=1;mode='shadow-stock';returnPolicy='output-tag-2';phases=$results.ToArray();limitations='Operator-directed reconnect. Counts only; no gain substitutions, raw IDs or pointers. Foreign unwind behavior and replay binding not verified.'} |
        ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
Write-Host "Report: $output"
$phases=@('A1','B1','A2','B2','A3','B3')
$start=[array]::IndexOf($phases,$StartPhase)
foreach($phase in $phases[$start..($phases.Count-1)]){
    if($phase -eq 'A3'){[void](Read-Host 'Выйди из голосового канала, зайди снова к A/B, нажми Enter')}
    $label=$phase.Substring(0,1)
    [void](Read-Host "$phase — участник $label. Enter для начала записи")
    $armed=$false
    try {
        $armed=(Invoke-NativeJson "({ok:phoenix.native.volumeScopeStart($a,$b)})").ok
        if(-not $armed){throw 'Shadow not started'}
        $target=if($phase.EndsWith('2')){'200%'}else{'50%'}
        Write-Host "ЗАПИСЬ ИДЁТ: измени громкость $label на $target. Если уже $target, сначала установи другое значение. Другого участника не трогай."
        [void](Read-Host 'После действия нажми Enter')
        Start-Sleep -Seconds 2
        $report=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
        $armed=$false
        $i=if($label -eq 'A'){0}else{1}
        $c=$report.labels[$i]
        $other=@(0,1,2 | Where-Object {$_ -ne $i} | ForEach-Object {$report.labels[$_]} | Where-Object {$_.dispatch -ne 0})
        $expected=if($target -eq '200%'){1.9952623}else{0.14358729}
        $errors=@($report.labels | Where-Object {$_.modified -ne 0 -or $_.rejected -ne 0 -or $_.wrong_lookup -ne 0 -or $_.wrong_update -ne 0 -or $_.wrong_return -ne 0 -or $_.nested -ne 0 -or $_.dispatch -ne $_.lookup -or $_.dispatch -ne $_.update -or $_.dispatch -ne $_.matched})
        $passed=($errors.Count -eq 0 -and $report.replay -eq 0 -and $report.replay_unbound -eq 0 -and $report.overlap -eq 0 -and -not $report.pending_restore -and -not $report.blocked -and $null -ne $c.last_input -and $c.last_input -eq $c.last_output -and [Math]::Abs($c.last_input-$expected) -lt 0.00001 -and $report.labels.Count -eq 3 -and $c.dispatch -gt 0 -and $c.lookup -eq $c.dispatch -and
            $c.update -eq $c.dispatch -and $c.matched -eq $c.dispatch -and $c.rejected -eq 0 -and
            $other.Count -eq 0 -and $report.invalid -eq 0 -and $report.unbound -eq 0 -and -not $report.expired)
        $results.Add(@{phase=$phase;expected=$label;report=$report;passed=$passed})
        Save-Report
        Write-Host "$phase : scoped $($c.matched)/$($c.dispatch); unbound=$($report.unbound); replay=$($report.replay); passed=$passed"
        if(-not $passed){throw 'Shadow verification failed; report saved. Stock gain unchanged.'}
    } finally {
        if($armed){
            try{[void](Invoke-NativeJson '({ok:phoenix.native.volumeScopeCancel()})')}
            catch{Write-Warning 'Shadow cancel failed; restart client before another run.'}
        }
    }
}
Write-Host "Report: $output"
