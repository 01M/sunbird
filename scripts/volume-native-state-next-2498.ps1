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
$report = Join-Path $root 'volume-native-state-next-2498.txt'
# Each entry is a previously captured direct edge from the named stock
# getter/setter core, not a newly inferred storage or sync function.
# Use the existing dis command; instruction budgets are previews, not
# completeness assertions. A missing unwind boundary is not a function end.
$roots = @(
    @{ label = 'setter direct consumer (afb58e3 -> afb3b90)'; rva = 'afb3b90'; count = 280 },
    @{ label = 'event downstream consumer (ac970e2 -> b0332a0)'; rva = 'b0332a0'; count = 280 },
    @{ label = 'user record consumer (b06fb4d -> d6f8eb6)'; rva = 'd6f8eb6'; count = 320 }
)
# Missing literals are expected hypotheses, not a fatal capture error.
$PSNativeCommandUseErrorActionPreference = $false
& {
    'volume-native-state-next revision 1; reference PE; static previews only'
    "SHA256: $hash"
    foreach ($item in $roots) {
        ""
        "=== $($item.label); up to $($item.count) instructions ==="
        & $sigscan $Exe dis $item.rva $item.count
        if ($LASTEXITCODE -ne 0) { throw "sigscan failed for $($item.rva): $LASTEXITCODE" }
    }
    foreach ($literal in @('audio_context_settings', 'settings-proto')) {
        ""
        "=== Static literal hypothesis: $literal ==="
        $lines = @(& $sigscan $Exe strings $literal 2>&1 | ForEach-Object { "$_" })
        $code = $LASTEXITCODE
        $lines | Select-Object -First 400
        if ($lines.Count -gt 400) {
            "CAPPED literal output: $($lines.Count) lines, first 400 shown"
        }
        "Literal search exit code: $code (nonzero is not proof of absence)"
    }
    if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) {
        throw 'Phoenix binary changed during capture; discard report.'
    }
    'End state capture. No persistence/sync or runtime verdict.'
} | Tee-Object -FilePath $report
Write-Host "Report: $report"
