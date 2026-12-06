# N2.5: bounded state publication / settings-proto route discriminator.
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
$report = Join-Path $root 'volume-native-sync-boundary-2498.txt'
# Exact entry RVAs from completed map callback and route-anchor captures.
# The two smallest previously captured route roots are distinct anchor families.
# No inference of method from the route literal or from an unverified enum tag.
$roots = @(
    @{ label = 'state publication candidate b463cfe -> c867260'; rva = 'c867260'; bytes = 4096; instructions = 900 },
    @{ label = 'settings-proto +129 route family'; rva = 'a67d679'; bytes = 2500; instructions = 700 },
    @{ label = 'settings-proto different-prefix route family'; rva = 'bdaf87f'; bytes = 577; instructions = 200 }
)
$output = @(& {
    'volume-native-sync-boundary revision 1; static PE only'
    "SHA256: $hash"
    foreach ($item in $roots) {
        ''
        "=== $($item.label) ==="
        $lines = @(& $sigscan $Exe dis $item.rva $item.instructions)
        if ($LASTEXITCODE -ne 0) { throw "sigscan dis failed: $($item.rva)" }
        $header = $lines | Select-Object -First 1
        $pattern = '^fn .*\(rva 0x' + [regex]::Escape($item.rva) + '\) \.\. .*?, (\d+) bytes$'
        if ($header -notmatch $pattern) {
            'MISS exact function boundary; no guessed decode'
        } elseif ([long]$Matches[1] -gt $item.bytes) {
            $header
            "SKIP body exceeds $($item.bytes)-byte review limit"
        } else {
            $lines
            if ($lines[-1] -notmatch 'end of function') { 'NOTE: no explicit end marker; verify coverage before claiming completeness' }
        }
    }
    'End capture. No native write, serialization or persistence verdict.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix binary changed during capture; discard report.' }
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
