# N2.5: map only the recorded common route-origin stack to PE function ranges.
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
$report = Join-Path $root 'volume-native-route-stack-2498.txt'
# Sanitized module-relative return addresses, identical in both recorded events.
$frames = @(
    'bd80693'
    '537366'
    'b875607'
    'b9a1104'
    'b3609c1'
    'b5b9e8b'
    '534f3e'
    '53383e'
    '524f2d'
    '524191'
    '523bf3'
    '522167'
    'be20bbc'
    '518eeb'
    '516e74'
    'bd9da7d'
    'eefd73'
    'b51a1ac'
    'b52e38b'
    'ee443a'
    'ae5391d'
    'b42a1c3'
    'b52e11e'
    'b4110df'
    'b3b865d'
    'b3eaca7'
    'b3eb034'
    '55f3c'
    '544e6'
    'c2a43ca'
)
$output = @(& {
    'volume-native-route-stack revision 1; static PE only'
    "SHA256: $hash"
    'Return address minus one is a containment probe, NOT an instruction boundary.'
    for ($i = 0; $i -lt $frames.Count; $i++) {
        $ret = [Convert]::ToInt64($frames[$i], 16)
        $probe = $ret - 1
        $arg = '{0:x}' -f $probe
        # dis performs function_bounds before decoding; retain only the header.
        # Disassembly at return-1 is deliberately discarded.
        $lines = @(& $sigscan $Exe dis $arg 1)
        if ($LASTEXITCODE -ne 0) { throw "sigscan failed for frame $($i+1)" }
        $header = $lines | Select-Object -First 1
        if ($header -match '^fn (0x[0-9a-f]+) \(rva (0x[0-9a-f]+)\) \.\. (0x[0-9a-f]+), (\d+) bytes$') {
            $va = [Convert]::ToInt64($Matches[1].Substring(2),16)
            $start = [Convert]::ToInt64($Matches[2].Substring(2),16)
            $end = [Convert]::ToInt64($Matches[3].Substring(2),16) - ($va - $start)
            $length = [long]$Matches[4]
            if ($start -le $probe -and $probe -lt $end -and ($end - $start) -eq $length) {
                'frame={0:D2} return=0x{1:x} probe=0x{2:x} range=[0x{3:x},0x{4:x}) bytes={5}' -f ($i+1),$ret,$probe,$start,$end,$length
            } else {
                "frame=$($i+1) return=0x$($frames[$i]) MISS inconsistent bounds"
            }
        } else {
            "frame=$($i+1) return=0x$($frames[$i]) MISS no recognized bounds"
        }
    }
    'End capture. PE runtime-function ranges only; not a symbol or serializer verdict.'
})
if ((Get-FileHash -LiteralPath $Exe -Algorithm SHA256).Hash -ne $hash) { throw 'Phoenix binary changed during capture; discard report.' }
$output | Tee-Object -FilePath $report
Write-Host "Report: $report"
