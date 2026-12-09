# VB-W04: Validate the standalone Native API contract

State: ACCEPTED (offline scope only). Planning base: 93fa80f4b39113f680b933efff4194163d84eb1d.
Architecture decision accepted by operator after independent review reported
without objections. Prior [Getter v4 handoff and evidence](https://github.com/01M/sunbird/blob/93fa80f4b39113f680b933efff4194163d84eb1d/docs/volume-booster/TASK.md)
is immutable; three phases passed, restoration readback not performed.
Native API selected for delivery; N2 open, N3 blocked.

## Outcome

Build a minimal standalone, non-audio test plugin exercising the documented
Native API contract using only synthetic data and a benign native library.
Determine what is demonstrable offline, what the supported API refuses, and
what must wait for an explicitly authorized real-client lifecycle check.
This is not a VolumeBooster audio prototype.

## Execution

1. Read both AGENTS.md files, STATUS.md, this TASK, and the relevant plan
   gates. Verify clean branch and expected fork, fast-forward only. Use
   existing locked toolchain and local dependencies. Keep existing research
   builds and homes intact. No client launch, install, update or attach.
2. Reuse the repository's existing SDK plugin packaging pattern and published
   WIT interface (wit/native.wit). Use a small unlisted diagnostic under
   diagnostics/volume-native-contract (or the existing diagnostic layout if
   necessary; explain choice). Keep it independent of production runtime
   changes. A minimal library and plugin should expose only a benign fixed
   status/echo operation with synthetic bytes and ordinary documented
   initialization and cleanup where applicable. No hooks, process-memory
   operations, locator scans, audio state, real account data, network
   interception, debug shell, early-start experiments or elevated permission
   tricks. No new framework, third-party dependencies, publishing or
   preapproved consent. No synthetic consent state in a real client home.
   Build/package locally using the supported SDK. If an actual contract
   operation requires a live host or a published HTTPS artifact, leave that
   case pending rather than bypassing the supported interface.
3. Run the existing targeted native runtime tests (native.rs currently has
   two consent-format tests) and the minimum local fixture checks needed to
   verify the diagnostic artifacts and benign library contract. Prefer
   existing unit test machinery; if it cannot exercise the host path, do
   not create a replacement host or claim an end-to-end pass. Reuse existing
   toolchain/locked dependencies and a separate target directory if needed.
   Note that stand-in-demo is Unix-only and exercises gateway frames, not
   the Windows native-plugin lifecycle. Do not port it or build a large
   new harness for this task. Stop on dependency/toolchain blocker, report
   the exact failure rather than fetching or installing without approval.
4. Report each of these separately: plugin package/manifest compatibility,
   benign library build and local operation, consent-format tests, actual
   approval/denial and SHA-256 enforcement, unsupported configuration
   refusal, ordinary native call, plugin disable/reload/uninstall, resource
   cleanup, Safe Mode and restart. Use TESTED only for actual executed
   cases, SOURCE for source-reviewed behavior, UNVERIFIED for host behavior
   not exercised. A local library test is not a Sunbird native.call test.
   No inference from compilation or source alone to real-client lifecycle,
   audio restoration or complete containment.
5. Update TASK to REVIEW with exact paths, commands, actual counts, exit
   codes, artifact hashes where applicable, minimal diff and blocker
   matrix. Append durable evidence to TEST_RESULTS and update STATUS only
   for material changes. Commit/push experimental branch only. Stop for
   independent review. No production changes, new reverse engineering,
   transport work, Held/Tweak implementation, volume experiments or N3.

## Acceptance and stop condition

A small buildable local diagnostic package using documented SDK/Native API,
a benign synthetic library, actual targeted test results or exact blockers,
and a distinction between isolated and live-only cases. If the supported
interface cannot deliver a required property, name the specific missing
contract; do not broaden the research. A separate live trial, if needed, is
not authorized here. No claims of native audio state restoration or
standalone release readiness. The next decision is whether the documented
package and lifecycle contract is sufficient for the next bounded native
voice design step; the existing N1/N2/N3 safety gates remain unchanged.

## Execution handoff, 2026-12-09

Fast-forwarded clean `experiment/volume-booster` from `5800aeb7` to
`80442d63` on `fork` (01M/sunbird). Windows x64 build 26300, GNU Rust
1.100.1, SDK nightly 2026-11-20, Binaryen 134 and Python 3.14.7. No Phoenix
process appeared in the initial and final process-name checks. No executable
fingerprint was needed for this synthetic ABI task.

[Diagnostic workspace](../../diagnostics/volume-native-contract/README.md)
uses the local SDK and `with-native` WIT through the plugin macro. The
standalone parent workspace follows `plugin-pack`'s directory convention
and keeps diagnostics out of the bundled plugin set. The DLL has three
exports used by the fixture: ABI v1 init, a fixed three-byte status call and
cleanup. The Rust-generated lockfile was seeded from the existing plugin
lock to reuse the local dependency versions. The initial pack attempt failed
because async WIT parameters require owned strings (Cargo 101, packer 1).
The final pack used the correct owned arguments.

### Commands and artifacts

Run from the root in PowerShell. The diagnostic README gives the portable
sequence. These are the local commands for the recorded results.

```powershell
$env:PATH = "$PWD\target-volume-lab\wintools;C:\msys64\mingw64\bin;$env:PATH"
$env:CARGO_NET_OFFLINE = "true"
$env:RUSTUP_AUTO_INSTALL = "0"
$vb = (Resolve-Path diagnostics/volume-native-contract).Path
cargo +stable-x86_64-pc-windows-gnu build --offline --locked --release --manifest-path "$vb/Cargo.toml" --target x86_64-pc-windows-gnu -p fixture
$python = where.exe python | Where-Object { $_ -notlike '*WindowsApps*' } | Select-Object -First 1
& $python "$vb/check_fixture.py"
cargo +stable-x86_64-pc-windows-gnu build --offline --locked --target-dir target-vb-w04-pack -p plugin-pack --profile dev-fast
$env:VB_W04_DLL_SHA256 = (Get-FileHash "$vb/target/x86_64-pc-windows-gnu/release/fixture.dll").Hash.ToLowerInvariant()
& ./target-vb-w04-pack/dev-fast/plugin-pack.exe "$vb/volume-native-contract" --out "$vb/out"
Push-Location $vb
cargo build --offline --locked --release --target wasm32-unknown-unknown -p volume-native-contract
Pop-Location
cargo +stable-x86_64-pc-windows-gnu test --offline --locked --target-dir target-vb-w04-runtime -p phoenix-runtime --profile dev-fast --lib native::tests::
cargo +stable-x86_64-pc-windows-gnu test --offline --locked --target-dir target-vb-w04-runtime -p phoenix-runtime --profile dev-fast --lib wasm::platform_tests::foreign_component_stays_listed_without_a_session -- --exact
cargo +stable-x86_64-pc-windows-gnu test --offline --locked --target-dir target-vb-w04-runtime -p phoenix-runtime --profile dev-fast --lib plugin_platform::tests::family_os_and_cpu_match_the_client_process -- --exact
Get-FileHash "$vb/out/volume-native-contract.wasm","$vb/target/x86_64-pc-windows-gnu/release/fixture.dll"
```

Pack used the default `https://example.invalid/fixture.dll`. The first
runtime build attempt used the missing Git MinGW compiler path and exited 1
(`gcc.exe` missing, assembler exit 53). Existing MSYS2 MinGW resolved both.
The WindowsApps Python alias could not launch. The installed Python selected
above ran the fixture checks.

Paths relative to `diagnostics/volume-native-contract`:

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `out/volume-native-contract.wasm` | 17821 | `FF5D0CB5F99FE28BA8C4A8F5F5302C23C110741FED0F724AA5658EBC07BECD1B` |
| `target/x86_64-pc-windows-gnu/release/fixture.dll` | 230912 | `24D36E1F5716A13BAE3DDD97E20B980E15DBE3E447240578FADE73B18FF9D7FC` |

### Contract assessment

| Case | Evidence and remaining blocker |
| --- | --- |
| Package and manifest | TESTED: SDK build, packer and separate locked SDK build exit 0. Packer validated the component and reported the Windows x86-64 platform and unlisted flag. SOURCE: the macro declares disabled by default and includes the native grant through WIT. UNVERIFIED: live discovery and activation of this component. |
| Benign library | TESTED: locked DLL build exit 0, PE x86-64, Python direct-export fixture 6 passed, exit 0. Covers inactive, ABI refusal, status, invalid input, cleanup/reinit and absent early export. |
| Consent format | TESTED: two existing parser tests passed, exit 0, 74 filtered. Covers legacy and per-library consent serialization shapes on read. |
| Approval, denial and SHA-256 | SOURCE: WIT import checks plugin consent, then native load checks hash syntax, HTTPS and per-library authorization. Cached and downloaded bytes are checked before ordinary load. UNVERIFIED: actual consent choices, reload after approval and host enforcement with correct/mismatching bytes. Requires ordinary host consent and a supported HTTPS artifact for a fresh load. |
| Unsupported configuration | TESTED: existing foreign-component check passed (1 test, 75 filtered, exit 0). The fixture stays listed without a session and enable returns Unsupported. Existing OS/CPU matcher test passed (1 test across 11 table cases and header assertions, 75 filtered, exit 0). SOURCE: the diagnostic targets Windows x86-64, and the loader rejects non-HTTPS URLs and malformed digests once the call reaches it. UNVERIFIED: refusal of this package on a different client platform or of invalid arguments through the live import. |
| Ordinary native call | SOURCE: guest calls are routed to owner/live library IDs and the named export. UNVERIFIED: actual `native.load` and `native.call` on the component. The direct DLL test exercised the local ABI only. |
| Disable, reload, uninstall | SOURCE: WASM session teardown and reload call native unload, and uninstall forgets consent. UNVERIFIED: actual disable, reload, uninstall and subsequent consent behavior for this package. |
| Resource cleanup | TESTED: direct unload cleared the fixture flag, repeated unload was safe and init restored the fixed response. SOURCE: runtime retirement stops owned drawing and animation, invokes the optional unload export on ordinary teardown and detaches owned hooks. Windows leaves the DLL mapped. UNVERIFIED: host-driven cleanup timing. The fixture registers no host resources. |
| Safe Mode | SOURCE: Safe Mode suppresses the ordinary WASM session. The Windows loader's early path can open a previously recorded DLL before checking for its early export and before desktop Safe Mode begins. The fixture omits that export. There is no source-backed guarantee that the image is never mapped in Safe Mode. UNVERIFIED: actual startup behavior. |
| Restart | SOURCE: ordinary init requires the plugin's load; previous-run bookkeeping can still reach the early mapping path. UNVERIFIED: restart sequencing and live state after restart. |

Source references: [WIT](../../wit/native.wit),
[native implementation](../../crates/runtime/src/native.rs),
[WASM imports](../../crates/runtime/src/wasm/imports.rs),
[WASM lifecycle](../../crates/runtime/src/wasm/mod.rs),
[uninstall](../../crates/runtime/src/lib.rs),
[loader startup](../../crates/loader/src/lib.rs) and
[Safe Mode](../../crates/runtime-desktop/src/safe_mode.rs).

The package and stateless ABI are sufficient for offline contract work.
The supported interface does not guarantee image unmapping or exclusion
from early mapping in Safe Mode, and the supported HTTPS/consent path
requires a separate authorized host trial. No runtime changes or client
operations were required. N2 remains open and N3 blocked. Independent
review and the integration decision are pending.

## VB-W04 acceptance (c4130ff3)

SOURCE/diff review confirms direct parent 80442d6 and changes limited to
the diagnostic workspace, ignore rules and three documentation files.
The unlisted, disabled-by-default Windows x86-64 SDK component uses the
documented native grant. The benign DLL checks ABI v1, accepts only the
fixed synthetic input, returns a fixed reply when initialized, and clears
its local active flag on unload. It retains no host pointer, registers no
hooks or host resources, and has no early export. The direct Python tests
exercise local exports rather than the host import. The default .invalid
URL deliberately cannot support a fresh host load.

ACCEPTED within the assigned offline scope: Codex-reported SDK build and
package validation, six direct fixture tests and four existing runtime
tests (two consent-format and two platform tests). Review did not rebuild,
rerun Windows tests or independently hash the local binaries. The initial
failed attempts and eventual successful commands are retained in the
[handoff](https://github.com/01M/sunbird/blob/c4130ff39f9bb7e6df5bb8d41d73215180481650/docs/volume-booster/TASK.md#execution-handoff-2026-12-09).

Native API remains the preferred delivery direction. Source evidence
does not guarantee image unmapping or absence of early mapping in Safe
Mode. Keep startup inert and do not depend on early initialization for
the first design; mapping is not equivalent to activation or proof of
restoration. Actual host consent, digest enforcement, load/call, disable,
reload, uninstall, Safe Mode and restart remain unverified. Host-driven
resource cleanup is not tested by a fixture that owns no host resources.

No further offline packaging or generic research cycle is warranted.
A possible next checkpoint is one separately authorized, non-audio
host lifecycle trial using the same inert fixture and documented delivery,
with ordinary user consent; no bypass of approval, no audio changes or
production runtime changes. A supported artifact delivery route is still
needed. No live trial, publication or new Codex assignment is authorized
by this acceptance. N2 open, N3 blocked.
