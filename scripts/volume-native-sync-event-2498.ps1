# N2.2 follow-up: two verified event-name xrefs, static only.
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
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix build changed. Stop.' }
$sites = @(
    @{ label = 'AUDIO_SETTINGS_UPDATE exact'; root = 'aeda0d0'; site = 'aeda5fa'; count = 1800 },
    @{ label = 'AUDIO_SETTINGS_UPDATE embedded'; root = 'd702244'; site = 'd7023bd'; count = 900 }
)
$PSNativeCommandUseErrorActionPreference = $false
$report = Join-Path $root 'volume-native-sync-event-2498.txt'
$output = @(& {
    'volume-native-sync-event revision 1; two bounded static neighborhoods'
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
        $lo = [Math]::Max(1, $index - 40)
        $hi = [Math]::Min($lines.Count - 1, $index + 40)
        for ($i = $lo; $i -le $hi; $i++) { $lines[$i] }
    }
    'End capture. No live dispatch or persistence verdict.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix binary changed during capture; discard report.' }
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
