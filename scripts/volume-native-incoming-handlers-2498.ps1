# N2.5: two event-filter success-path callees, static PE only.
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
$report = Join-Path $root 'volume-native-incoming-handlers-2498.txt'
$roots = @(
    @{ label = 'filter b4d1530 success call b4d1849'; rva = 'b4cf660' },
    @{ label = 'filter b5c76b0 success call b5c7848'; rva = '991f60' }
)
$output = @(& {
    'volume-native-incoming-handlers revision 1; static PE only'
    "SHA256: $hash"
    foreach ($item in $roots) {
        ''
        "=== $($item.label) ==="
        $lines = @(& $sigscan $Exe dis $item.rva 1200)
        if ($LASTEXITCODE -ne 0) { throw "sigscan dis failed: $($item.rva)" }
        $header = $lines | Select-Object -First 1
        $pattern = '^fn .*\(rva 0x' + [regex]::Escape($item.rva) + '\) \.\. .*?, (\d+) bytes$'
        if ($header -notmatch $pattern) {
            'MISS exact function boundary; no guessed decode'
        } elseif ([long]$Matches[1] -gt 4096) {
            $header
            'SKIP body exceeds 4096-byte review limit'
        } else {
            $lines | Select-Object -First 901
            if ($lines.Count -gt 901) { 'CAPPED body preview; no complete-body claim' }
            elseif ($lines[-1] -notmatch 'end of function') { 'NOTE: no explicit end marker; verify coverage before claiming completeness' }
        }
    }
    'End capture. No native write or merge verdict.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix binary changed during capture; discard report.' }
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
