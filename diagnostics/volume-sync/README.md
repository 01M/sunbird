# N2.3 — volume-sync-probe

Temporary manual diagnostic outside the production plugin workspace/catalog.
Rust/WASM uses the branch's SDK, not the legacy JS README. Disabled by default,
unlisted; only explicitly enable for a short observation session. No runtime
build or Phoenix patch required. Only gateway and discord-read grants.
No requests are issued; no bodies, payloads, IDs, paths, cache or storage
are read beyond checking the request route and method. Log contains fixed
labels, statuses, sequence/counters and gateway registration results.

## Build from repository root (Windows)

Requires the existing Rust Windows GNU toolchain, pinned plugin nightly
(see rust-toolchain.toml), and wasm-opt in PATH, as required by plugin-pack.
No new runtime/injector is built. Cargo may resolve/build dependencies.

```powershell
cargo +stable-x86_64-pc-windows-gnu run --profile dev-fast -p plugin-pack -- diagnostics/volume-sync/volume-sync-probe --out diagnostics/volume-sync/out
```

If CARGO_TARGET_DIR is set, ensure it is an absolute path, or clear it
before packing. The nested workspace's target and generated lockfile are
local-only. Install diagnostics/volume-sync/out/volume-sync-probe.wasm from
file in regular Sunbird 0.6.9 or later and enable it. Use a stock audio path
(no experimental volume injector or other volume mods).

First run: only collect the console lines prefixed volume-sync-probe:
three registered REST observers, two independent gateway registration
outcomes and READY. Disable the probe after collecting. No partner needed.
Do not share other console logs. A registered REST observer is not proof
of a live transport hook. A gateway error does not preclude the route
existing elsewhere. READY means init finished, not proof of traffic.

Later: with one consenting partner, run a separate stock UI change trial
and restore the original value. Never set above-stock volume in this probe.
Callback counts are scoped to a plugin instance; sequence is observation
order, not native execution order. No callback does not prove no request,
and a callback does not establish a native merge or persistence contract.

## Route boundary tests (host rustc, independent of SDK)

```powershell
$test = Join-Path $env:TEMP "volume-sync-route-tests.exe"
rustc +stable-x86_64-pc-windows-gnu --edition=2024 --test diagnostics/volume-sync/volume-sync-probe/src/routes.rs -o $test
if ($LASTEXITCODE -eq 0) { & $test }
```

Build and live runtime verification remain pending.
