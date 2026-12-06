# N2.5: bounded source-of-deferred-scalar discriminator, static PE only.
# No runtime, account data, requests, cache access or patching.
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
$report = Join-Path $root 'volume-native-scalar-source-2498.txt'
$output = @(& {
    'volume-native-scalar-source revision 1; static PE only'
    "SHA256: $hash"
    ''
    '=== Deferred scalar source: afb3bd4 -> ac05650 ==='
    $lines = @(& $sigscan $Exe dis ac05650 512)
    if ($LASTEXITCODE -ne 0) { throw 'sigscan dis failed' }
    $header = $lines | Select-Object -First 1
    if ($header -notmatch '^fn .*\(rva 0xac05650\) \.\. .*?, (\d+) bytes$') {
        'MISS exact function boundary; no guessed decode'
    } elseif ([long]$Matches[1] -gt 2048) {
        $header
        'SKIP body exceeds 2048-byte review limit'
    } else {
        $lines | Select-Object -First 321
        if ($lines.Count -gt 321) { 'CAPPED body preview; no complete-body claim' }
        elseif ($lines[-1] -notmatch 'end of function') { 'NOTE: no explicit end marker; verify coverage before claiming completeness' }
    }
    ''
    '=== Direct references to known native getter c867e10 ==='
    $refs = @(& $sigscan $Exe refs c867e10)
    if ($LASTEXITCODE -ne 0) { throw 'sigscan refs failed' }
    $refs | Select-Object -First 25
    if ($refs.Count -gt 25) { 'CAPPED references at 24 displayed entries; header counts may be higher' }
    'End capture. No serialization or persistence verdict.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix binary changed during capture; discard report.' }
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
