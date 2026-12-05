# VolumeBooster research: build 2383 only. Temporary observation hooks only; no gain substitutions.
[CmdletBinding()]
param(
    [ValidateSet('A1','B1','A2','B2','A3','B3')]
    [string]$StartPhase = 'A1'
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
$ready=(Invoke-NativeJson '({ready:phoenix.native.volumeScopeRevision===1 && typeof phoenix.native.volumeScopeStart==="function"})').ready
if(-not $ready){throw 'Нужна DLL с SUNBIRD_VOLUME_SCOPE_SHADOW=1.'}
$idA=Read-Host 'Discord User ID A (строка)'
$idB=Read-Host 'Discord User ID B (строка)'
if($idA -notmatch '^[1-9][0-9]{0,19}$' -or $idB -notmatch '^[1-9][0-9]{0,19}$' -or $idA -ceq $idB){throw 'Invalid IDs'}
$a=ConvertTo-Json -InputObject $idA -Compress
$b=ConvertTo-Json -InputObject $idB -Compress
$results=[System.Collections.Generic.List[object]]::new()
$runId=[guid]::NewGuid().ToString('N').Substring(0,8)
$output=Join-Path (Get-Location) "volume-scope-shadow-v1-$runId.json"
function Save-Report {
    [ordered]@{build=2383;scopeRevision=1;mode='shadow-stock';phases=$results.ToArray();limitations='Operator-directed reconnect. Counts only; no gain substitutions, raw IDs or pointers. Foreign unwind behavior and replay binding not verified.'} |
        ConvertTo-Json -Depth 20 | Set-Content -LiteralPath "$output.tmp" -Encoding utf8
    Move-Item -LiteralPath "$output.tmp" -Destination $output -Force
}
Write-Host "Report: $output"
foreach($phase in @('A1','B1','A2','B2','A3','B3')){
    if($phase -eq 'A3'){[void](Read-Host 'Выйди из голосового канала, зайди снова к A/B, нажми Enter')}
    $label=$phase.Substring(0,1)
    [void](Read-Host "$phase — участник $label. Enter для начала записи")
    $armed=$false
    try {
        $armed=(Invoke-NativeJson "({ok:phoenix.native.volumeScopeStart($a,$b)})").ok
        if(-not $armed){throw 'Shadow not started'}
        [void](Read-Host "Один клик по ползунку участника $label, затем Enter")
        $report=Invoke-NativeJson 'JSON.parse(phoenix.native.volumeScopeFinish())'
        $armed=$false
        $i=if($label -eq 'A'){0}else{1}
        $c=$report.labels[$i]
        $other=@(0,1,2 | Where-Object {$_ -ne $i} | ForEach-Object {$report.labels[$_]} | Where-Object {$_.dispatch -ne 0})
        $passed=($report.labels.Count -eq 3 -and $c.dispatch -gt 0 -and $c.lookup -eq $c.dispatch -and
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
