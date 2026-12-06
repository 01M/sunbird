# Volume Sync Probe (N2.3/N2.5)

**Status: v0.1.1 live response-shape trial completed.** Keep disabled unless the [active plan](../../docs/volume-booster/IMPLEMENTATION_PLAN.md) explicitly calls for a new diagnostic. This is not a released VolumeBooster plugin.

Temporary manual diagnostic outside the production plugin workspace/catalog.
Rust/WASM uses the branch's SDK, not the legacy JS README. Disabled by default,
unlisted; only explicitly enable for a short observation session. No runtime
build or Phoenix patch required. Only gateway and discord-read grants.
No requests are issued or modified. Version 0.1.1 additionally inspects the
settings string from the JSON body of an exact HTTP 200 PATCH settings-proto/1
response, transiently in memory. All other bodies and Gateway payloads are
ignored. The host can parse JSON before the plugin's length guard; the guard
limits base64 decoding to 1 MiB encoded input and wire traversal to 32768 fields.
The diagnostic never interprets IDs or float values, logs raw data or uses
storage. Map counts are serialized entry occurrences, not unique accounts.
Malformed/unsupported shapes yield only fixed diagnostic labels.

## Build from repository root (Windows)

Requires the existing Rust Windows GNU toolchain, pinned plugin nightly
(see rust-toolchain.toml), and wasm-opt in PATH, as required by plugin-pack.
No new runtime/injector is built. Cargo may resolve/build dependencies.

```powershell
cargo +stable-x86_64-pc-windows-gnu run --profile dev-fast -p plugin-pack -- diagnostics/volume-sync/volume-sync-probe --out diagnostics/volume-sync/out
```

If CARGO_TARGET_DIR is set, ensure it is an absolute path, or clear it
before packing. The nested workspace's target and out directories remain
local-only. Its actual Cargo-generated Cargo.lock is intended to be tracked;
the initial capture from the already built Windows workspace is pending.
Do not hand-construct the lockfile or update dependencies for this maintenance
step. Once captured, verify it with cargo metadata --locked; plugin-pack itself
does not pass --locked to its nested build. Install diagnostics/volume-sync/out/volume-sync-probe.wasm from
file in regular Sunbird 0.6.9 or later and enable it. Use a stock audio path
(no experimental volume injector or other volume mods).

For historical reproduction of the first run: only collect the console lines prefixed volume-sync-probe:
three registered REST observers, two independent gateway registration
outcomes and READY. Disable the probe after collecting. No partner needed.
Do not share other console logs. A registered REST observer is not proof
of a live transport hook. A gateway error does not preclude the route
existing elsewhere. READY means init finished, not proof of traffic.

For historical reproduction of the route trial: with one consenting partner, run a separate stock UI change trial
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

Version 0.1.0 compiled and ran; both Gateway subscriptions were unavailable,
and two stock volume changes correlated with PATCH HTTP 200 callbacks.
Version 0.1.1 installed and ran; four HTTP 200 PATCH responses had shape=ok,
field 16 present, and both maps. See [test results](../../docs/volume-booster/TEST_RESULTS.md#n2-synchronization-diagnostics-2026-12-06).
No new live run is currently required. Standalone route/shape Rust test execution
has not been reported; the separate synthetic wire fixture validator passed
11/11 groups. No outgoing body, native merge or persistence verdict.

## N2.5 response-shape trial (completed; reproduction only)

Disable/remove the old probe before installing 0.1.1 from file. Confirm READY
v0.1.1. With stock volume only, make one distinguishable ordinary volume change,
wait for the PATCH callback, restore the original value and disable the probe.
Share only the prefixed lines. A positive shape reports field 16 presence and
user/stream wire entry counts plus counts with an explicit volume field; no
values or IDs. Zero counts, missing settings, or a skipped shape are not proof
of missing native state. No outgoing body or incoming merge is observed.

Optional offline shape tests (no SDK dependencies):

```powershell
$test = Join-Path $env:TEMP "volume-sync-shape-tests.exe"
rustc +stable-x86_64-pc-windows-gnu --edition=2024 --test diagnostics/volume-sync/volume-sync-probe/src/shape.rs -o $test
if ($LASTEXITCODE -eq 0) { & $test }
```


## Offline maintenance checks

Run the two standalone route tests and four standalone shape tests from the
repository root using the existing stable Windows GNU rustc, without running
Phoenix. Use a unique temporary executable for each suite and stop on compile
or test failure. Capture the actual existing workspace Cargo.lock (not the
repository-root or plugins lockfile). If missing, report that rather than
silently replacing the previously built dependency set. These checks do not
require a new diagnostic WASM build or a voice participant.
