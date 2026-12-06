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
local-only. Its actual Cargo-generated Cargo.lock is tracked, captured from the operator's
previously built v0.1.1 Windows workspace. Do not hand-construct or casually
update it. Use cargo metadata --locked from the nested workspace before a
future build; plugin-pack itself does not pass --locked to its nested build.
Locked Cargo resolution has not yet been rerun. Install diagnostics/volume-sync/out/volume-sync-probe.wasm from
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
No new live run is currently required. Standalone route/shape Rust tests passed 2/2 and 4/4 on Windows; the
separate synthetic wire fixture validator passed 11/11 groups. No outgoing body, native merge or persistence verdict.

## N2.5 response-shape trial (completed; reproduction only)

Disable/remove the old probe before installing 0.1.1 from file. Confirm READY
v0.1.1. With stock volume only, make one distinguishable ordinary volume change,
wait for the PATCH callback, restore the original value and disable the probe.
Share only the prefixed lines. A positive shape reports field 16 presence and
user/stream wire entry counts plus counts with an explicit volume field; no
values or IDs. Zero counts, missing settings, or a skipped shape are not proof
of missing native state. No outgoing body or incoming merge is observed.

Offline shape tests (no SDK dependencies; passed on Windows):

```powershell
$test = Join-Path $env:TEMP "volume-sync-shape-tests.exe"
rustc +stable-x86_64-pc-windows-gnu --edition=2024 --test diagnostics/volume-sync/volume-sync-probe/src/shape.rs -o $test
if ($LASTEXITCODE -eq 0) { & $test }
```


## Offline maintenance checks

Both standalone suites passed on Windows at d4f3b34. The actual nested
workspace Cargo.lock is captured (41 packages, including three local crates).
The standalone shape suite emits one expected dead_code warning for Error::label,
which is used by the full WASM plugin. No change to the working code required.
For regression runs use unique temporary executables and stop on compile or
test failure. No new WASM build or voice participant is needed.

## Synthetic containment contract

The separate fixture checker now covers 13 outgoing fixture groups and 16 incoming decision cases. These are isolated synthetic examples, not runtime hooks or storage. The incoming facts (including proven current echo and native ownership) are stipulated by tests, not derived from Phoenix. See the latest [native state trace](../../docs/volume-booster/NATIVE_STATE_TRACE.md). No new WASM build or trial required.

## Upstream 0.7.0 checkpoint

The captured diagnostic Cargo.lock records the tested 0.6.9 local SDK versions. Upstream version bump merged at fd12d8d changes the inherited SDK version to 0.7.0. The historical nested lockfile is therefore not a validated lock for a new build. Before any future probe build regenerate it with Cargo, verify locked resolution and build, and capture the actual resulting lockfile; do not hand-edit. No probe rebuild is required for the completed trial.
