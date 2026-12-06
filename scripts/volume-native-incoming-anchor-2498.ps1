# N2.5: one exact observed incoming event-name anchor, static PE only.
# Read-only; no process inspection, account data, requests or patching.
[CmdletBinding()]
param(
    [string]$TargetDir = "",
    [string]$Exe = (Join-Path $env:LOCALAPPDATA "DiscordPhoenix\app\Discord.exe")
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if ($TargetDir) {
    $sigscan = Join-Path $TargetDir 'dev-fast\sigscan.exe'
} else {
    $candidates = @(
        if ($env:CARGO_TARGET_DIR) { Join-Path $env:CARGO_TARGET_DIR 'dev-fast\sigscan.exe' }
        Join-Path $root 'target-scope-2498-shadow\dev-fast\sigscan.exe'
        Get-ChildItem -LiteralPath $root -Directory -Filter 'target*' |
            Sort-Object Name |
            ForEach-Object { Join-Path $_.FullName 'dev-fast\sigscan.exe' }
    )
    $sigscan = $candidates | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
}
if (-not $sigscan -or -not (Test-Path -LiteralPath $sigscan -PathType Leaf)) {
    throw 'Existing sigscan not found. Specify -TargetDir; do not rebuild yet.'
}
$hash = '30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898'
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix build changed. Stop.' }
$PSNativeCommandUseErrorActionPreference = $false
$report = Join-Path $root 'volume-native-incoming-anchor-2498.txt'
$output = @(& {
    'volume-native-incoming-anchor revision 1; static PE only'
    "SHA256: $hash"
    '=== USER_SETTINGS_PROTO_UPDATE ==='
    $lines = @(& $sigscan $Exe strings USER_SETTINGS_PROTO_UPDATE 2>&1 | ForEach-Object { "$_" })
    $code = $LASTEXITCODE
    $lines | Select-Object -First 400
    if ($lines.Count -gt 400) {
        "CAPPED literal output: $($lines.Count) lines, first 400 shown"
    }
    "Literal search exit code: $code (nonzero is not proof of absence)"
    'End capture. String references are not proven reducers or merge sites.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) {
    throw 'Phoenix binary changed during capture; discard report.'
}
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
