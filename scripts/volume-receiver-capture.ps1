# VolumeBooster research: build 2383 only. No gain changes or updates.
[CmdletBinding()]
param([ValidateRange(5,30)][int]$CaptureSeconds = 12)

$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix'
$exe = Join-Path $root 'app\Discord.exe'
$expected = '2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945'
if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $expected) {
    throw 'Unexpected Phoenix executable. Do not reuse build-specific addresses.'
}
$process = @(Get-Process -Name Discord -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -eq $exe })
if (-not $process.Count) { throw 'Start the existing v6 test client first.' }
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
function Get-Hooks {
    foreach ($hook in (Invoke-NativeJson 'phoenix.native.hooks()')) { $hook }
}
function Get-Snapshot {
    foreach ($e in (Invoke-RestMethod -Uri "$endpoint/events?limit=256" -Headers $headers -TimeoutSec 5)) { $e }
}
$state = Invoke-Native 'phoenix.native.volumeBoostProbe("status")'
if ($state -notmatch 'audio probe:' -or $state -match 'unavailable') {
    throw "Unexpected probe status: $state"
}
if ($state -match 'armed|burst;') {
    throw 'Cancel the active volume probe and restore stock volume before tracing.'
}

$targets = @('+0xaf8af33', '+0xa053010', '+0xdd82dc9')
$observed = @{}
$hookIds = @{}
$before = @(Get-Hooks)
$owned = [System.Collections.Generic.List[string]]::new()
function Collect-Events([string]$Phase) {
    foreach ($e in (Get-Snapshot)) {
        if ($e.source -ne 'native' -or $e.at -notin $targets) { continue }
        $id = $hookIds[$e.at]
        if ($null -eq $id -or $e.hook -ne $id) { continue }
        $tag = $null
        $value = $null
        # Producer R8 points to the 96-byte record. Export no raw arguments,
        # record bytes, user IDs, authentication material or unrelated events.
        if ($e.at -eq '+0xaf8af33' -and $e.peek[2]) {
            $b = [byte[]]($e.peek[2].Trim() -split '\s+' |
                ForEach-Object { [Convert]::ToByte($_,16) })
            if ($b.Length -ge 8) {
                $tag = ('0x{0:x2}' -f $b[0])
                if ($b[0] -eq 0x27) {
                    $v = [BitConverter]::ToSingle($b,4)
                    if ([float]::IsFinite($v)) { $value = $v }
                }
            }
        }
        # The ring has no unique sequence. Do not count repeated snapshots.
        $key = "$Phase|$($e.at)|$($e.caller)|$($e.thread)|$tag|$value"
        $observed[$key] = [ordered]@{
            phase=$Phase; at=$e.at; caller=$e.caller
            thread=$e.thread; tag=$tag; volume=$value
        }
    }
}

$initial = @()
$idle = @()
$final = @()
$cleanup = @()
try {
    # Replace only these three named research hooks if left over.
    foreach ($old in $before) {
        if ($old.at -in $targets) {
            $removed = Invoke-NativeJson "phoenix.native.unhook($($old.id))"
            if (-not $removed) { throw "Could not remove previous hook $($old.id)" }
        }
    }
    foreach ($addr in $targets) {
        $owned.Add($addr)
        $id = Invoke-NativeJson "phoenix.native.hook('$addr', 32)"
        $hookIds[$addr] = [int]$id
    }
    $initial = @(Get-Hooks | Where-Object at -in $targets)
    Write-Host 'Keep volume unchanged for the idle baseline.'
    1..4 | ForEach-Object {
        Collect-Events 'idle'
        Start-Sleep -Milliseconds 250
    }
    $idle = @(Get-Hooks | Where-Object at -in $targets)
    Write-Host "NOW: change ONE user's volume from 100% to about 150% once. Do not arm the probe."
    $watch = [Diagnostics.Stopwatch]::StartNew()
    while ($watch.Elapsed.TotalSeconds -lt $CaptureSeconds) {
        Collect-Events 'interaction'
        Start-Sleep -Milliseconds 200
    }
    $final = @(Get-Hooks | Where-Object at -in $targets)
} finally {
    foreach ($item in (Get-Hooks | Where-Object at -in $owned)) {
        try {
            $ok = Invoke-NativeJson "phoenix.native.unhook($($item.id))"
            $cleanup += [ordered]@{at=$item.at;removed=$ok}
        } catch { $cleanup += [ordered]@{at=$item.at;removed=$false;error=$_.Exception.Message} }
    }
}

$callers = @($observed.Values |
    Where-Object { $_.at -eq '+0xdd82dc9' -and $_.caller -match '^\+0x[0-9a-f]+$' } |
    ForEach-Object { $_.caller } | Sort-Object -Unique | Select-Object -First 8)
$callerJson = ConvertTo-Json -InputObject @($callers) -Compress
$receiver = Invoke-NativeJson @"
(() => {
    const n=phoenix.native;
    return ($callerJson).map(at => {
        const bounds=n.fn(at);
        const limit=bounds ? parseInt(bounds[1],16) : Infinity;
        const after=n.dis(at,100).filter(x=>parseInt(x.split(' ')[0],16)<limit);
        return {at,bounds:bounds||null,after};
    });
})()
"@

# Independent engine-side anchors; empty/capped results are inconclusive.
$queries = @('SetUserVolume','SetLocalVolume','SetVolume','SetGain',
             'set_gain','audio_mixer','voice_engine','webrtc::Audio')
$anchors = foreach ($q in $queries) {
    Write-Host "Engine anchor: $q"
    $qJson = ConvertTo-Json -InputObject $q -Compress
    try {
        $hits = Invoke-NativeJson "phoenix.native.strings($qJson).map(h=>({at:h.at,loads:h.loads.slice(0,8)}))"
        [ordered]@{query=$q;hits=$hits}
    } catch { [ordered]@{query=$q;error=$_.Exception.Message} }
}
$modules = @($process | ForEach-Object {
    $_.Modules | Where-Object { $_.ModuleName -match 'voice|audio|webrtc|media|opus|discord|rtc' } |
        Select-Object -ExpandProperty ModuleName
} | Sort-Object -Unique)
$report = [ordered]@{
    fingerprint=$expected; initial=$initial; idle=$idle; final=$final
    observations=@($observed.Values | Sort-Object phase,at,caller)
    cleanup=$cleanup; receiver=$receiver; engineAnchors=@($anchors)
    moduleNames=$modules
    limitations='Entry observations only; distinct snapshot observations are not hit counts or causal pairings. No receiver output, PCM or gain measurement.'
}
$output = Join-Path (Get-Location) 'volume-receiver-capture.json'
$report | ConvertTo-Json -Depth 20 | Set-Content -LiteralPath $output -Encoding utf8
Write-Host "Report: $output"
