# N2.5: four selected bodies from the observed route-origin stack.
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
$report = Join-Path $root 'volume-native-route-callers-2498.txt'
# Exact .pdata bounds from the successful route-stack report.
# Decode from function entry, not from return address minus one.
$roots = @(
    @{ frame = 1; start = 'bd7fe0e'; end = 'bd810b3'; ret = 'bd80693'; bytes = 4773; instructions = 1800 },
    @{ frame = 16; start = 'bd9d980'; end = 'bd9dca0'; ret = 'bd9da7d'; bytes = 800; instructions = 400 },
    @{ frame = 17; start = 'eefd00'; end = 'eefe54'; ret = 'eefd73'; bytes = 340; instructions = 200 },
    @{ frame = 21; start = 'ae53780'; end = 'ae53c36'; ret = 'ae5391d'; bytes = 1206; instructions = 600 }
)
$output = @(& {
    'volume-native-route-callers revision 1; static PE only'
    "SHA256: $hash"
    foreach ($item in $roots) {
        ''
        "=== observed frame $($item.frame); return RVA 0x$($item.ret) ==="
        $lines = @(& $sigscan $Exe dis $item.start $item.instructions)
        if ($LASTEXITCODE -ne 0) { throw "sigscan failed for frame $($item.frame)" }
        $header = $lines | Select-Object -First 1
        if ($header -notmatch '^fn (0x[0-9a-f]+) \(rva (0x[0-9a-f]+)\) \.\. (0x[0-9a-f]+), (\d+) bytes$') {
            'MISS no recognized function bounds'
            continue
        }
        $va = [Convert]::ToInt64($Matches[1].Substring(2),16)
        $start = [Convert]::ToInt64($Matches[2].Substring(2),16)
        $end = [Convert]::ToInt64($Matches[3].Substring(2),16) - ($va - $start)
        $length = [long]$Matches[4]
        if ($start -ne [Convert]::ToInt64($item.start,16) -or
            $end -ne [Convert]::ToInt64($item.end,16) -or
            $length -ne $item.bytes -or ($end - $start) -ne $length) {
            'MISS inconsistent bounds; no guessed decode'
            continue
        }
        $lines
        if ($lines[-1] -notmatch 'end of function') {
            'NOTE: no explicit end marker; verify coverage before claiming completeness'
        }
        $returnPattern = '\(rva 0x' + [regex]::Escape($item.ret) + '\)'
        $indices = @(for ($i = 1; $i -lt $lines.Count; $i++) {
            if ($lines[$i] -match $returnPattern) { $i }
        })
        if ($indices.Count -eq 1) {
            '--- instruction immediately before observed return (linear decode candidate) ---'
            $lines[($indices[0]-1)]
            $lines[$indices[0]]
        } else {
            'NOTE: return instruction not uniquely decoded; no guessed call site'
        }
    }
    'End capture. No native writes, serialization or persistence verdict.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix binary changed during capture; discard report.' }
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
