# N2.5: bounded writer and post-callback map processing inspection.
# Read-only PE inspection. No runtime, account data, requests or patching.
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
$PSNativeCommandUseErrorActionPreference = $false
$report = Join-Path $root 'volume-native-map-writer-2498.txt'
# Direct calls from the completed callback/dispatcher capture.
$roots = @(
    @{ label = 'candidate map mutation helper ae5376e -> b8ac840'; rva = 'b8ac840' },
    @{ label = 'post-callback map processing b463caa -> c8dc690'; rva = 'c8dc690' }
)
$output = @(& {
    'volume-native-map-writer revision 1; static PE only'
    "SHA256: $hash"
    foreach ($item in $roots) {
        ''
        "=== $($item.label) ==="
        $lines = @(& $sigscan $Exe dis $item.rva 512)
        if ($LASTEXITCODE -ne 0) { throw "sigscan dis failed: $($item.rva)" }
        $header = $lines | Select-Object -First 1
        $pattern = '^fn .*\(rva 0x' + [regex]::Escape($item.rva) + '\) \.\. .*?, (\d+) bytes$'
        if ($header -notmatch $pattern) {
            'MISS exact function boundary; no guessed decode'
        } elseif ([long]$Matches[1] -gt 2048) {
            $header
            'SKIP body exceeds 2048-byte review limit'
        } else {
            $lines | Select-Object -First 321
            if ($lines.Count -gt 321) { 'CAPPED body preview; no complete-body claim' }
            elseif ($lines[-1] -notmatch 'end of function') { 'NOTE: no explicit end marker; verify coverage before claiming completeness' }
        }
    }
    'End capture. No native write, serialization or persistence verdict.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix binary changed during capture; discard report.' }
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
