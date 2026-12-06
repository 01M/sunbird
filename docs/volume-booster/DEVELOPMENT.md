# Development

> **Historical record, not an execution guide.** For the active Native First plan and next action, see [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md). Earlier commands, blockers and next steps below refer to their original checkpoints.
>
> The legacy DLL build, opt-in and injector instructions below are retained for reproduction only. They are not authorized by the current N2 gate. For the already validated standalone WASM probe, see [diagnostics/volume-sync](../../diagnostics/volume-sync/README.md).

Windows x64, PowerShell 7, Rust stable-x86_64-pc-windows-gnu, MSYS2 MinGW64 GCC. Existing Sunbird tools and normal upstream prerequisites still apply.

## Build from repository root (PowerShell)

If wintools is not already prepared:

```powershell
$env:PATH = "C:\msys64\mingw64\bin;$env:PATH"
$tools = Join-Path $PWD "wintools"
$sysroot = rustup run stable-x86_64-pc-windows-gnu rustc --print sysroot
New-Item -ItemType Directory -Force $tools | Out-Null
Copy-Item "$sysroot\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained\dlltool.exe" $tools -Force
Copy-Item (Get-Command as.exe).Source $tools -Force
```

```powershell
$env:PATH = "$PWD\wintools;C:\msys64\mingw64\bin;$env:PATH"
$env:SUNBIRD_VOLUME_BOOST_TEST = "1"
$env:CARGO_TARGET_DIR = "$PWD\target"
cargo +stable-x86_64-pc-windows-gnu check -p phoenix-runtime-desktop
# Only proceed if check succeeded. Fully exit Phoenix first.
cargo +stable-x86_64-pc-windows-gnu build -p phoenix-loader -p phoenix-inject --profile dev-fast
```

The opt-in is compile-time; setting only at launch is not sufficient. Do not overwrite the regular Sunbird installation.

## Experimental launch

```powershell
$build = Join-Path $PWD "target\dev-fast"
$env:PHOENIX_HOME = "$env:LOCALAPPDATA\DiscordPhoenix\sunbird-volume-boost-test"
$env:SUNBIRD_DEVTOOLS = "1"
New-Item -ItemType Directory -Force $env:PHOENIX_HOME | Out-Null
& "$build\phoenix-inject.exe" "$build\phoenix.dll"
```

Separate Sunbird home does not guarantee isolation of Discord account settings. Fully exit the regular client first. In trusted local DevTools:

```js
phoenix.native.volumeBoostTest(true)  // enable or inspect journal
phoenix.native.volumeBoostTest(false) // disable
```

Restore boosted objects to stock range before disabling or quitting. Normal launch should use the regular installation outside the test environment.

## Testing and hygiene

Use one target at a time; separately test voice and stream. Record exact Phoenix version, executable SHA-256 and source commit before new RVA research. Use a quiet, repeatable audio signal if measuring amplitude; avoid clipping. Do not capture other participants' audio without permission.

Follow upstream AGENTS.md; keep runtime locators signature-based, fail closed, validate ABI, remove temporary observation hooks, and use sigscan checks where applicable. Do not publish authentication tokens, account identifiers, private logs, or proprietary Phoenix binaries. Preserve upstream licensing. Do not publish release binaries until effective gain and persistence are validated.

## Handoff and upstream review

See [REPRODUCTION.md](REPRODUCTION.md) for executable fingerprint collection and the pending read-only diagnostic command. See [REFERENCE_IMPLEMENTATION.md](REFERENCE_IMPLEMENTATION.md) for pinned upstream rules. No build or test results should be inferred from this documentation-only commit.
