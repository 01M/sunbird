# Offline Windows VolumeBooster workflow. Run with PowerShell 7.
#Requires -Version 7.0
[CmdletBinding()]
param(
    [Parameter(Position = 0)]
    [ValidateSet('status', 'test', 'build')]
    [string]$Action = 'status',
    [switch]$Plan,
    [switch]$ReuseTarget,
    [string]$ReferenceExe
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$root = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot '..')).Path
$toolchain = 'stable-x86_64-pc-windows-gnu'
$triple = 'x86_64-pc-windows-gnu'
$profile = 'dev-fast'
$target = Join-Path $root 'target-volume-lab'
$output = Join-Path $target "$triple/$profile"
$marker = Join-Path $target 'volume-lab-target.txt'
$provenance = "volume-lab v1 | $root | $toolchain | $triple | $profile | stock"
$expectedHash = '30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898'
$flags = @(Get-ChildItem Env: | Where-Object Name -Like 'SUNBIRD_VOLUME_*' |
    Select-Object -ExpandProperty Name | Sort-Object)

function Find-GnuTool([string]$Name) {
    $tool = Get-Command $Name -CommandType Application -ErrorAction SilentlyContinue
    if ($tool) { return $tool[0].Source }
    foreach ($directory in @('C:/msys64/mingw64/bin', 'C:/Program Files/Git/mingw64/bin')) {
        $candidate = Join-Path $directory $Name
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { return $candidate }
    }
}

function Test-LabTarget {
    $item = Get-Item -LiteralPath $target -Force
    if (!$item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        return $false
    }
    $stamp = Get-Item -LiteralPath $marker -Force -ErrorAction SilentlyContinue
    if (!$stamp -or $stamp.PSIsContainer -or ($stamp.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
        return $false
    }
    return (Get-Content -LiteralPath $marker -Raw).TrimEnd() -ceq $provenance
}

$cargoArgs = @("+$toolchain", $Action, '--locked', '--offline', '--profile', $profile,
    '--target', $triple, '--target-dir', $target)
if ($Action -eq 'test') {
    $cargoArgs += @('-p', 'phoenix-runtime-desktop', '--lib', 'volume_route_origin::')
} elseif ($Action -eq 'build') {
    $cargoArgs += @('-p', 'phoenix-loader', '-p', 'phoenix-inject')
}

if ($Action -ne 'status') {
    $displayArgs = $cargoArgs -replace '^(.*\s.*)$', '"$1"'
    Write-Host "Cargo: cargo $($displayArgs -join ' ')"
    Write-Host "Target: $target"
    Write-Host 'Flags: stock; SUNBIRD_VOLUME_* must be unset in the calling environment.'
    if ($Plan) { return }
}

$cargo = Get-Command cargo.exe -CommandType Application -ErrorAction SilentlyContinue |
    Select-Object -First 1
$rustup = Get-Command rustup.exe -CommandType Application -ErrorAction SilentlyContinue |
    Select-Object -First 1
$gcc = Find-GnuTool 'gcc.exe'
$assembler = Find-GnuTool 'as.exe'
$dlltool = $null
if ($rustup -and !$Plan) {
    $sysroot = & $rustup.Source run $toolchain rustc --print sysroot 2>$null
    if ($LASTEXITCODE -eq 0 -and $sysroot) {
        $candidate = Join-Path $sysroot "lib/rustlib/$triple/bin/self-contained/dlltool.exe"
        if (Test-Path -LiteralPath $candidate -PathType Leaf) { $dlltool = $candidate }
    }
}

if ($Action -eq 'status') {
    $head = & git -C $root rev-parse HEAD
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $branch = & git -C $root rev-parse --abbrev-ref HEAD
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $dirty = & git --no-optional-locks -C $root status --porcelain
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    Write-Host "HEAD: $head"
    Write-Host "Branch: $branch"
    Write-Host "Dirty: $([bool]$dirty)"
    Write-Host "Tools: cargo=$([bool]$cargo), rustup=$([bool]$rustup), gcc=$([bool]$gcc), as=$([bool]$assembler), $toolchain dlltool=$(
        if ($Plan) { 'unchecked in plan mode' } else { [bool]$dlltool }
    )"
    Write-Host "Flags: stock; inherited VolumeBooster flags: $($flags -join ', ')"
    Write-Host "Target: $target"
    if (Test-Path -LiteralPath $target) {
        if (Test-LabTarget) {
            Write-Host 'Target provenance: volume-lab stock target; select -ReuseTarget to reuse.'
            foreach ($artifact in @('phoenix.dll', 'phoenix-inject.exe')) {
                $path = Join-Path $output $artifact
                if (Test-Path -LiteralPath $path -PathType Leaf) { Write-Host "Existing build: $path" }
            }
        } else {
            Write-Host 'Target provenance: unverified; test and build will refuse this directory.'
        }
    } else {
        Write-Host 'Target provenance: new dedicated target; no compatible build recorded.'
    }
    if (!$ReferenceExe -and $env:LOCALAPPDATA) {
        $app = Join-Path $env:LOCALAPPDATA 'DiscordPhoenix/app'
        $ReferenceExe = foreach ($name in @('DiscordDevelopment.exe', 'Discord.exe')) {
            $candidate = Join-Path $app $name
            if (Test-Path -LiteralPath $candidate -PathType Leaf) { $candidate; break }
        }
    }
    Write-Host "Phoenix 2498 expected SHA-256: $expectedHash"
    if ($ReferenceExe -and (Test-Path -LiteralPath $ReferenceExe -PathType Leaf)) {
        $actualHash = (Get-FileHash -LiteralPath $ReferenceExe -Algorithm SHA256).Hash
        $result = if ($actualHash -eq $expectedHash) { 'match' } else { 'mismatch' }
        Write-Host "Reference: $result ($ReferenceExe)"
        Write-Host "Actual SHA-256: $actualHash"
    } else {
        Write-Host "Reference: missing ($ReferenceExe); actual SHA-256 unavailable."
    }
    return
}

if (!$IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'Test and build require Windows x86-64.'
}
if ($flags.Count) { throw "Unset experimental flags before compiling: $($flags -join ', ')" }
if (!$cargo -or !$rustup -or !$gcc -or !$assembler -or !$dlltool) {
    throw "Required tools: cargo=$([bool]$cargo), rustup=$([bool]$rustup), gcc=$([bool]$gcc), as=$([bool]$assembler), $toolchain dlltool=$([bool]$dlltool)."
}
if (Test-Path -LiteralPath $target) {
    if (!$ReuseTarget -or !(Test-LabTarget)) {
        throw 'Existing target-volume-lab requires -ReuseTarget and matching volume-lab stock provenance.'
    }
} else {
    New-Item -ItemType Directory -Path $target | Out-Null
    Set-Content -LiteralPath $marker -Value $provenance
}

# Keep rustc's dlltool ahead of MinGW's and retain MinGW gcc for C dependencies.
$tools = Join-Path $target 'wintools'
New-Item -ItemType Directory -Path $tools -Force | Out-Null
Copy-Item -LiteralPath $dlltool, $assembler -Destination $tools
$savedPath = $env:PATH
Push-Location -LiteralPath $root
try {
    $env:PATH = "$tools;$(Split-Path -Parent $gcc);$savedPath"
    & $cargo.Source @cargoArgs
    $cargoExit = $LASTEXITCODE
} finally {
    $env:PATH = $savedPath
    Pop-Location
}
exit $cargoExit
