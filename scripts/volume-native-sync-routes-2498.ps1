# N2: bounded static discriminator for alternate audio settings routes.
# No runtime, cache, requests, account data, or patching.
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
$report = Join-Path $root 'volume-native-sync-routes-2498.txt'
$PSNativeCommandUseErrorActionPreference = $false
$lines = @(& {
    'volume-native-sync-routes revision 1; static PE; two bounded literal searches'
    "SHA256: $hash"
    foreach ($literal in @('audio-settings', 'AUDIO_SETTINGS_UPDATE')) {
        ""
        "=== Static literal hypothesis: $literal ==="
        $result = @(& $sigscan $Exe strings $literal 2>&1 | ForEach-Object { "$_" })
        $code = $LASTEXITCODE
        $result | Select-Object -First 400
        if ($result.Count -gt 400) {
            "CAPPED literal output: $($result.Count) lines, first 400 shown"
        }
        "Literal search exit code: $code (nonzero is not proof of absence)"
    }
    'End route anchor capture. Presence is not evidence of live route use.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) {
    throw 'Phoenix binary changed during capture; discard report.'
}
$lines | Tee-Object -FilePath $report
Write-Host "Report: $report"
