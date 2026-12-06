# N2: static reference-build evidence only. No client launch, database
# access, account IDs, requests, native memory access or patching.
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
$report = Join-Path $root 'volume-native-state-2498.txt'
# Each entry is a previously captured direct edge from the named stock
# getter/setter core, not a newly inferred storage or sync function.
# Use the existing dis command; instruction budgets are previews, not
# completeness assertions. A missing unwind boundary is not a function end.
$roots = @(
    @{ label = 'getter value source (afb32a4 -> c867e10)'; rva = 'c867e10'; count = 240 },
    @{ label = 'setter event consumer (afb56fd -> ac96f10)'; rva = 'ac96f10'; count = 240 },
    @{ label = 'setter default branch (afb590c -> afb6500)'; rva = 'afb6500'; count = 320 },
    @{ label = 'setter user branch (afb5a5e -> b06f930)'; rva = 'b06f930'; count = 320 }
)
& {
    'volume-native-state revision 1; reference PE; static previews only'
    "SHA256: $hash"
    foreach ($item in $roots) {
        ""
        "=== $($item.label); up to $($item.count) instructions ==="
        & $sigscan $Exe dis $item.rva $item.count
        if ($LASTEXITCODE -ne 0) { throw "sigscan failed for $($item.rva): $LASTEXITCODE" }
    }
    if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) {
        throw 'Phoenix binary changed during capture; discard report.'
    }
    'End state capture. No persistence/sync or runtime verdict.'
} | Tee-Object -FilePath $report
Write-Host "Report: $report"
