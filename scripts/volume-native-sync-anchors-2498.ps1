# N2: static literal neighborhoods and optional read-only cache metadata.
# No client launch, account IDs, values, requests, memory access or patching.
[CmdletBinding()]
param(
    [string]$TargetDir = "",
    [string]$Exe = (Join-Path $env:LOCALAPPDATA "DiscordPhoenix\app\Discord.exe")
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if (-not $TargetDir) {
    $TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else {
        Join-Path $root 'target-scope-2498-shadow'
    }
}
$sigscan = Join-Path $TargetDir 'dev-fast\sigscan.exe'
if (-not (Test-Path -LiteralPath $sigscan -PathType Leaf)) {
    throw 'Existing sigscan not found. Use -TargetDir with the previously compiled target directory.'
}
$hash = '30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898'
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) {
    throw 'Phoenix build changed. Stop.'
}
$report = Join-Path $root 'volume-native-sync-anchors-2498.txt'
# Direct literal references from 378968c, decode from containing entry,
# never guess preceding instruction boundaries. Representatives, not
# an exhaustive route inventory.
$sites = @(
    @{ label = 'audio_context_settings A'; root = '102110'; site = '10311b'; count = 1400 },
    @{ label = 'audio_context_settings B'; root = 'c6ea310'; site = 'c6eb31b'; count = 1400 },
    @{ label = 'settings-proto +129 family'; root = 'a67d679'; site = 'a67d7a2'; count = 900 },
    @{ label = 'settings-proto +57e family'; root = '45117fd'; site = '4511d7b'; count = 900 },
    @{ label = 'settings-proto +787'; root = 'af650e0'; site = 'af65867'; count = 900 },
    @{ label = 'settings-proto different prefix length'; root = 'bdaf87f'; site = 'bdaf970'; count = 900 }
)
$PSNativeCommandUseErrorActionPreference = $false
& {
    'volume-native-sync-anchors revision 1; static PE and optional cache metadata'
    "SHA256: $hash"
    foreach ($item in $sites) {
        ""
        "=== $($item.label) ==="
        $lines = @(& $sigscan $Exe dis $item.root $item.count)
        if ($LASTEXITCODE -ne 0) { throw "sigscan failed: $($item.root)" }
        $lines | Select-Object -First 1
        $needle = [regex]::Escape("(rva 0x$($item.site))")
        $index = -1
        for ($i = 0; $i -lt $lines.Count; $i++) {
            if ($lines[$i] -match $needle) { $index = $i; break }
        }
        if ($index -lt 0) {
            'MISS exact instruction in bounded preview; no guessed decode'
            continue
        }
        $lo = [Math]::Max(1, $index - 24)
        $hi = [Math]::Min($lines.Count - 1, $index + 24)
        for ($i = $lo; $i -le $hi; $i++) { $lines[$i] }
    }
    if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) {
        throw 'Phoenix binary changed during capture; discard report.'
    }
    ""
    '=== Optional checkpointed cache metadata (no values) ==='
    if (Get-Process -Name Discord,DiscordPhoenix -ErrorAction SilentlyContinue) {
        'SKIP cache census: Discord process running'
    } else {
        $files = Split-Path (Split-Path $Exe -Parent) -Parent
        $helper = Join-Path $PSScriptRoot 'volume-cache-metadata.py'
        if (Get-Command python -ErrorAction SilentlyContinue) {
            & python -B $helper $files
            "Metadata helper exit code: $LASTEXITCODE"
        } elseif (Get-Command py -ErrorAction SilentlyContinue) {
            & py -3 -B $helper $files
            "Metadata helper exit code: $LASTEXITCODE"
        } else {
            'SKIP cache census: Python unavailable'
        }
    }
    'End sync anchor capture. No persistence/sync or runtime verdict.'
} | Tee-Object -FilePath $report
Write-Host "Report: $report"
