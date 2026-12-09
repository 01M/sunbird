# VB-W05: One benign Native API host contract trial

State: PARTIAL (preparation accepted; host qualification incomplete).
Planning base: 9a1219cdf81bc67588ff6529f73c052a658ba621.
VB-W04 accepted; operator reports independent review complete.
[Previous acceptance and artifacts](https://github.com/01M/sunbird/blob/80039472becdfd5029ea57acc95518dec3df9560/docs/volume-booster/TASK.md).
Native API remains preferred. N2 open, N3 blocked.

## Outcome

One bounded operator-controlled trial of the existing inert diagnostic
package, including consent refusal and a genuine SHA-256 mismatch,
followed by normal activation and lifecycle. No voice call, audio changes,
host resource registration, reverse engineering, new framework or runtime
modifications. No research cycle solely to increase coverage.

## Preparation and delivery

- Use the existing VB-W04 fixture source and SDK packer. Reuse the exact
  tested DLL if available and its recorded digest matches; do not rebuild
  the client or rerun the six DLL and four runtime tests. Verify the
  fingerprint of the stock reference client and supported Sunbird version,
  use an isolated test configuration with no unrelated active plugins,
  and preserve user data and previous research artifacts.
- Approved delivery: one dedicated test-only GitHub prerelease
  `vb-w05-fixture` in the public 01M/sunbird fork, explicitly not Latest.
  Publish only the benign fixture DLL from VB-W04. No production release
  or upstream submission. No authentication secrets, raw caches,
  test account data or proprietary artifacts. No TLS exceptions, manual
  consent/cache edits, or debug-console native load. Source review confirms
  native::load requires HTTPS and checks the downloaded bytes before
  ordinary loading; fetch::get follows redirects. Verify the actual URL
  returns the exact DLL bytes without credentials before use.
- Use the existing VB_W04_DLL_URL and VB_W04_DLL_SHA256 packaging inputs
  to prepare two local variants of the same WASM component. One pins the
  real digest, the other a different, syntactically valid 64-hex digest.
  Use the same HTTPS URL and unchanged DLL. Keep the variants separately
  named in the local output directory; install only one at a time through
  the supported plugin UI. The negative variant is never published.
  Verify package identity, variant digests and manifest, record actual
  hashes. The wrong digest must not correspond to a cached file in the
  fresh test configuration. No plugin or DLL source change required.
- Local preparation and the narrowly authorized test-only publication are
  delegated to Codex. Do not start a client. Use the exact release metadata
  and artifact checks below. If HTTPS delivery is unavailable, report the
  blocker and stop before packing final variants. After preparing both
  variants, hand off all operator actions together. No repeated research.

## Authorized artifact publication and preparation handoff

The operator expressly approved publishing the inert VB-W04 fixture as a
dedicated prerelease. This authorization does not cover any other binary,
release, or upstream submission. ChatGPT has neither the local DLL nor a
release/asset-upload action; perform this once in the existing local Codex
checkout using its authenticated GitHub CLI. Confirm the branch is clean,
fast-forward to this assignment, and use the explicit fork for release
operations. Do not alter source or rebuild the client.

- Source commit/tag target: `c4130ff39f9bb7e6df5bb8d41d73215180481650`.
- Tag: `vb-w05-fixture`. Title: `VB-W05 fixture — TEST ONLY`.
- Prerelease: true. Latest: false (explicit). Do not use a normal release.
- Asset: `fixture.dll` only, from
  `diagnostics/volume-native-contract/target/x86_64-pc-windows-gnu/release/fixture.dll`.
- Expected local size: 230912 bytes.
- Expected SHA-256:
  `24D36E1F5716A13BAE3DDD97E20B980E15DBE3E447240578FADE73B18FF9D7FC`.
  Verify the actual file before uploading. If absent or mismatched, stop
  rather than silently substitute or rebuild it.
- Release notes must explicitly say diagnostic test artifact only, not a
  VolumeBooster release, link the full source commit and record the full
  digest and byte size. The DLL is an inert synthetic status fixture, not
  an audio plugin. Use the GitHub CLI prerelease option, explicit
  `--latest=false`, and the exact source commit as target. Check for an
  existing release or tag first; never move a tag, overwrite an asset or
  change an unrelated release. Reuse an existing one only if all metadata,
  tag target and asset bytes match; otherwise stop with the discrepancy.
- Verify release metadata, resolved tag commit and one uploaded asset.
  Download the public HTTPS asset without credentials to a temporary
  diagnostic output location and compare its full SHA-256 and length to
  the local accepted artifact. Do not claim publication until successful.
- Then pack the two existing WASM variants with the verified HTTPS URL,
  keep both local, check the package and hashes, and report exact output
  paths. No changes to the fixture source, no upload of either WASM,
  no new toolchain or dependency downloads and no client launch.

Report PREPARED (or exact blocker) in TASK with actual commands, exit codes,
release link, tag target, asset digest, package paths and hashes. Commit
only durable documentation, not binaries. The operator performs the unified
scenario separately; do not claim its results before execution.

## Preparation results, 2026-12-09

- TESTED: `git fetch fork experiment/volume-booster` and
  `git merge --ff-only df438d68` exited 0. The clean experimental branch
  advanced from `c4130ff3` to `df438d68`.
- STATIC: `Get-Item` and `Get-FileHash` checked the existing VB-W04 DLL
  successfully. It was 230912 bytes, SHA-256
  `24D36E1F5716A13BAE3DDD97E20B980E15DBE3E447240578FADE73B18FF9D7FC`.
- TESTED: Before publication, `gh api repos/01M/sunbird/releases/tags/vb-w05-fixture`
  returned HTTP 404 (exit 1), and `git ls-remote --exit-code --tags fork refs/tags/vb-w05-fixture`
  returned no matching tag (exit 2). The release command below exited 0.
  `gh release view vb-w05-fixture --repo 01M/sunbird --json tagName,name,isPrerelease,isDraft,targetCommitish,assets,url,body`
  confirmed the title, notes, published prerelease state and exactly one
  asset named `fixture.dll` with the expected size and digest (exit 0).
  `git ls-remote fork refs/tags/vb-w05-fixture 'refs/tags/vb-w05-fixture^{}'`
  confirmed the tag points directly to `c4130ff39f9bb7e6df5bb8d41d73215180481650`
  (exit 0). `gh api repos/01M/sunbird/releases/latest --jq .tag_name` returned
  HTTP 404 (exit 1). [Published prerelease](https://github.com/01M/sunbird/releases/tag/vb-w05-fixture).
- TESTED: The anonymous curl command below followed HTTPS redirects and
  returned HTTP 200 (exit 0). The downloaded `fixture-public.dll` matched
  the original size and full SHA-256 above.

```powershell
$src = 'c4130ff39f9bb7e6df5bb8d41d73215180481650'
$sha = '24d36e1f5716a13bae3ddd97e20b980e15dbe3e447240578fade73b18ff9d7fc'
$vb = (Resolve-Path diagnostics/volume-native-contract).Path
$dll = "$vb/target/x86_64-pc-windows-gnu/release/fixture.dll"
$out = "$vb/out/vb-w05"
$title = 'VB-W05 fixture ' + [char]0x2014 + ' TEST ONLY'
$notes = "Diagnostic test artifact only. This is not a VolumeBooster release. The DLL is an inert synthetic status fixture, not an audio plugin. Source commit: https://github.com/01M/sunbird/commit/$src. SHA-256: $($sha.ToUpperInvariant()). Size: 230912 bytes."
gh release create vb-w05-fixture $dll --repo 01M/sunbird --target $src --title $title --prerelease --latest=false --notes $notes
$env:VB_W04_DLL_URL = 'https://github.com/01M/sunbird/releases/download/vb-w05-fixture/fixture.dll'
curl.exe -q --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --output "$out/fixture-public.dll" --write-out 'HTTP %{http_code}, bytes %{size_download}' $env:VB_W04_DLL_URL
$env:PATH = "$PWD\target-volume-lab\wintools;C:\msys64\mingw64\bin;$env:PATH"
$env:CARGO_NET_OFFLINE = 'true'
$env:RUSTUP_AUTO_INSTALL = '0'
$env:VB_W04_DLL_SHA256 = $sha
& ./target-vb-w04-pack/dev-fast/plugin-pack.exe "$vb/volume-native-contract" --out "$out/correct"
$env:VB_W04_DLL_SHA256 = '0' + $sha.Substring(1)
& ./target-vb-w04-pack/dev-fast/plugin-pack.exe "$vb/volume-native-contract" --out "$out/wrong"
```

TESTED: Both existing SDK packer invocations exited 0 offline. Each reported
package `volume-native-contract`, description “Offline Native API contract
fixture”, version 0.1.0, author Sunbird contributors, platform Windows x86-64
and unlisted true. A byte inspection of each component confirmed its header,
embedded manifest section, native import, identical public HTTPS URL and
its expected pin, with the opposite pin absent. The native grant and
disabled default also match the unchanged source.

Local paths are relative to `diagnostics/volume-native-contract/out/vb-w05`.

| Component | Bytes | SHA-256 of WASM |
| --- | ---: | --- |
| `correct/volume-native-contract.wasm` | 17862 | `EE66E7C34BA18AB8439FB1708DCF3498E6B72549EE1F5A325E2607A33D320081` |
| `wrong/volume-native-contract.wasm` | 17862 | `3C6DD443A1E4B23D38932BE2545C9C8CF95986A7B41563E8895BEA9D4DC89C16` |

The wrong pin is
`04d36e1f5716a13bae3ddd97e20b980e15dbe3e447240578fade73b18ff9d7fc`.
The correct pin is the verified DLL digest. Both components are local.

STATIC: The stock reference at `%USERPROFILE%\AppData\Local\DiscordPhoenix\app\Discord.exe`
reported file version 0.1.0.2498 and 526333880 bytes. Its measured SHA-256
was `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`.
The existing stock loader and injector in
`target-volume-lab/x86_64-pc-windows-gnu/dev-fast` matched the hashes
recorded in VB-W02 at 9bb5a3ef (Sunbird 0.8.0 baseline from 1d46d909).

For the operator scenario, use the absolute path to the freshly created
`out/vb-w05/home` as `PHOENIX_HOME` for the isolated stock session.
`Get-ChildItem -Force` confirmed it was empty, including plugin and native
cache state. Keep the two packages outside the home and install one at a
time through the supported UI, starting with `wrong`. The client was never
launched. VB-W04 tests, DLL builds and Sunbird builds were not repeated.
Host behavior throughout the scenario remains UNVERIFIED.

## Unified operator scenario

| Step | Expected result / required evidence |
| --- | --- |
| 1. Negative variant, ordinary first enable | Native warning appears; choose Not Now. No success marker or ordinary library initialization. Record actual denial status; do not confuse lack of logs with proof of no mapping. |
| 2. Same negative variant, ordinary retry/approval | Use supported retry or normal restart if needed, allow only the known inert fixture. Any per-library prompt uses ordinary consent. Host must report actual downloaded SHA-256 differing from the expected valid digest. A permission error, network error or malformed digest is not a hash-mismatch pass. No successful call. |
| 3. Remove negative variant, install correct variant | Ordinary uninstall/install and approval; no side-loading the cache or editing permissions. Confirm normal host load and the fixture's existing "Native contract fixture returned ok" marker. |
| 4. Disable, enable, ordinary reload/restart | Record actual UI state and fresh success marker after activation. No additional call should be initiated while disabled; this alone does not establish host cleanup timing. Use the supported UI only. |
| 5. Safe Mode with fixture previously enabled | Use ordinary Restart without plugins, confirm Safe Mode and that the ordinary session is suppressed. No fresh success marker. Mapping of the DLL may still occur; do not assert absence of mapped image or proof of unload. |
| 6. Normal restart and uninstall | Verify ordinary activation returns when expected, then remove the fixture using the UI. Restore the original configuration. Confirm removal and no subsequent ordinary activation. |

Collect only minimal plugin-specific status/error lines and screenshots if
needed, with private data omitted. No entire application logs, real account
IDs, credentials, private messages or recordings. If observed behavior
differs, stop, record the exact case, disable/uninstall the diagnostic
normally, and restore the original configuration. Do not retry indefinitely.
The inert fixture owns no host resources, so this trial cannot validate
host-driven hook cleanup or audio restoration. Record evidence as observed,
source-reviewed or unverified. No claims of complete containment, native
state ownership or N3 readiness.

## Acceptance and next step

Accept the delivery contract only within observed scope after one scenario.
If the user-facing denial, digest rejection, successful call or lifecycle
fails, record the concrete blocker; fix only what is needed to resolve it.
Do not start a second generic Native API research effort or parallel
Held/Tweak implementation. Update TASK and durable STATUS/TEST_RESULTS
with actual outcomes and stop for review. After acceptance, proceed to the
next bounded VolumeBooster-specific design/development step under the
existing Native First gates. N2 and N3 safety criteria are unchanged.
No above-stock connected-account writes, audio mutation or production
release authorized.

## VB-W05 outcome — partial evidence, 2026-12-09

Preparation accepted within its scope: reviewer confirmed remote HEAD
f3f4b0cf, prerelease title/state, one asset with matching digest and size,
and tag target c4130ff3 through GitHub metadata. Anonymous byte download
and both local package builds are Codex-reported; not independently rerun.
The operator reports completing the scenario approximately as planned.
The client is closed. Subsequent local examination found no retained logs:
Windows stderr was not redirected and the in-memory console was lost on
exit. No client relaunch or rebuild was performed during recovery.

| Case | Surviving evidence |
| --- | --- |
| Correct library consent and init | Operator/Codex-reported local state: native.json contains the correct digest and running entry. SOURCE: ordinary successful init precedes recording running. Bounded support for normal library initialization; no independent inspection of the local state. |
| First refusal | UNVERIFIED: Not Now not recorded. |
| Incorrect digest | UNVERIFIED: compiled wrong WASM in cache does not prove host digest rejection. |
| native.call | UNVERIFIED: success marker not retained; init is not proof of call success. |
| Disable/re-enable, restart, Safe Mode | Operator broadly reports completion; individual outcomes not retained. UNVERIFIED for formal acceptance. |
| Uninstall and restoration | UNVERIFIED; correct variant still listed as installed and enabled in isolated home when inspected. |

No FAIL inferred solely from missing evidence. The full VB-W05 protocol is
not accepted; preparation and bounded initialization evidence are accepted.
Keep the isolated home intact and do not use it as an ordinary profile;
remove the diagnostic normally at the next authorized use. No new generic
Native API investigation or full scenario replay is assigned. Carry the
missing contract cases into later qualification before enabling active
functionality; for any future live test preserve minimal plugin-specific
evidence before closing the session (capture only sanitized relevant output).
The lack of complete host qualification does not prevent offline development
of the product's inert package and supported settings interface. Native API
remains preferred; N2 open, N3 blocked. No actual boost, host resource
cleanup, account containment or audio restoration established.

## Next development task — VB-W06: standalone VolumeBooster package (offline)

State: ACCEPTED (offline product package only).

Implement the minimal product package using the existing SDK conventions and the
accepted Native First design. Windows x86-64, voice-only scope. Keep it
unlisted, disabled by default, and explicitly not ready for active gain
until N1/N2/N3 requirements are met. Preserve all prior evidence.

- Create the minimal product manifest and supported SDK settings/status
  surface. Show unavailable/not ready rather than advertise functional
  amplification. Do not expose a maximum setting that cannot yet take
  effect. Reuse existing conventions, no separate framework or duplicated
  audio policy/storage model.
- Keep the implementation inert: no native audio writes, process-memory
  operations, hooks, network interception, debug shell, new reverse
  engineering or loading unverified native code. No client launch,
  install, publication, production runtime changes or dependency expansion.
- Build/package with the already available SDK and verify the manifest,
  default disabled state and honest readiness status using the smallest
  available offline checks. Do not repeat VB-W04 or VB-W05. Document the
  concrete remaining audio integration requirements from existing evidence;
  do not invent a second architecture or claim working gain.
- Report actual paths, commands, results and limitations in TASK, update
  STATUS for durable changes, commit to the experimental branch and stop
  for review. The next active audio implementation remains gated; carry
  forward missing VB-W05 cases for later qualification rather than start
  a generic Native API research cycle.

### Execution handoff, 2026-12-09

- TESTED: `git fetch fork experiment/volume-booster` and
  `git merge --ff-only b2df114` both exited 0 on the clean branch. The
  implementation is based on `b2df1149`.
- SOURCE: `plugins/volume-booster` uses the existing Sunbird SDK 0.8.0
  in the plugins workspace. Its sole settings row, Voice boost status,
  describes the unavailable feature and repeats the status in a toast
  when pressed. No gain setting, extra opt-in switch or native grant is
  present. The host's standard plugin toggle provides opt-in.
- TESTED: SDK packer and locked Cargo check both exited 0 on Windows
  with the existing nightly-2026-11-20 toolchain targeting
  `wasm32-unknown-unknown`. Commands from the repository root:

```powershell
$env:CARGO_NET_OFFLINE = 'true'
$env:RUSTUP_AUTO_INSTALL = '0'
$env:CARGO_TARGET_DIR = "$PWD\target-vb-w06"
& ./target-vb-w04-pack/dev-fast/plugin-pack.exe plugins/volume-booster --out target-vb-w06/out
Push-Location plugins
cargo check --offline --locked --release -p volume-booster
Pop-Location
```

- TESTED: A local Node byte inspection of the packaged component exited
  0. It checked the component header and parsed the embedded
  `sunbird:manifest` in the core module. Version 0.1.0, Windows x86-64
  only, disabled by default, unlisted, voice calls and unavailable
  wording all matched. The settings and UI interfaces, settings handler,
  lifecycle and types were the only Sunbird interface names found.
  The status title, key and unavailable text were present in the bytes.
- STATIC: `target-vb-w06/out/volume-booster.wasm` is ignored and local,
  17742 bytes, SHA-256
  `DF01AC1AD9D8080FAA43D1B97F7D1F345917A9FE7D7CC2091A0AC12339F950B5`.
- UNVERIFIED: Rendering and button behavior in Phoenix, host enable
  behavior and native audio behavior. The client was neither launched
  nor used to install the package. Clippy was unavailable on the pinned
  nightly. No binaries were published, and VB-W04/VB-W05 were not rerun.

### Requirements for active voice gain

N1 still requires a supported-build locator set for the native participant
slider and value conversion, client setter, receiver and replay path.
Existing 2498 getter evidence covers stock values only. Keep the native
participant UI and the received-audio path, preserving scope and mute/deafen.
Require the full locator set before enabling the extension on a build.

N2 still requires native per-participant state ownership across account
and session changes, persistence and restart evidence, containment at all
outbound settings paths and reconciliation of incoming stock updates with
local values. Synthetic transport fixtures do not establish native coverage.
N3 remains blocked until containment and rollback are established. Then
verify native readback and effective gain together, including restoration
on disable, restart or failure, before offering a gain setting.

Carry forward VB-W05's unverified consent refusal, digest rejection, native
call, disable/re-enable, restart, Safe Mode, uninstall and restoration for
qualification before active functionality. Host-managed hook cleanup and
audio restoration also require evidence when those resources exist.

## VB-W06 acceptance (548f788e)

ACCEPTED within the assigned offline product-package scope. Source/diff
review confirms one commit after b2df114, six changed files, a new SDK
package and a seven-line workspace lock entry containing only sunbird-sdk.
The 33-line plugin is unlisted, disabled by default, Windows x86-64 only;
no native grant, gain setting, extra toggle, audio operation or network
operation. Its sole status button reports unavailable and repeats the
same text in a toast. No production runtime changes.

Codex-reported SDK packaging, locked Cargo check and WASM manifest
inspection passed. The local 17742-byte component digest and exact
commands are in the immutable [handoff](https://github.com/01M/sunbird/blob/548f788ebc2b9836699b3d51d17aac7a6806b988/docs/volume-booster/TASK.md#execution-handoff-2026-12-09).
Reviewer did not independently build or inspect the local WASM bytes.
Pinned nightly lacks Clippy; client rendering, activation and audio
behavior remain unverified. No release or live trial.

The product shell is complete for this stage. Do not spend another task
on generic SDK tests or inert UI additions. The remaining substantive
blocker is a supported native participant-volume integration contract
that can provide local received-audio gain, participant/session isolation,
readback, and safe restoration without exporting extended settings to the
service. The documented native library loading API alone is not evidence
of such a volume interface. Prefer a supported host/SDK extension or
maintainer-confirmed integration path; do not assume one exists.
No further implementation assignment or upstream submission in this
acceptance. Native First remains; N1/N2 unresolved, N3 blocked. The
unverified VB-W05 cases remain qualification requirements, not a request
to replay the whole test now.

## VB-W07: Native voice volume backend

State: BLOCKED — supported voice session binding unavailable.
Source review complete. N2 open, N3 blocked.

### Execution handoff, 2026-12-09

- TESTED: Started with a clean `experiment/volume-booster` at
  `06df7da1dfca2385a92f6d98c5230adbace1b4aa`. The local remote-tracking ref
  matched. `fork` points to `https://github.com/01M/sunbird.git`.
  Windows reports x86-64, Cargo.toml declares Sunbird 0.8.0 and
  web/discord.json pins Phoenix 2498. The reference executable was absent
  at the recorded path, so the local executable fingerprint is unverified.
  The 548f788e-to-HEAD diff contains only the VB-W06 documentation update.
- LIVE (prior operator run): [Getter v4](TEST_RESULTS.md#getter-v4-live-result--2026-12-09)
  observed six stock-range native readings across three phases on 2498.
  Changing A left B unchanged, and changing B left A unchanged. This
  establishes participant isolation for those reads in the tested setup.
  Restoration readback, session transitions and effective gain remain
  unverified by that trial.
- SOURCE: [volume_read_probe](../../crates/runtime-desktop/src/client_commands.rs#L341)
  is the existing diagnostic reference for the `local_volume` request and
  finite native raw reply. It matches one retained client by account via
  `get_state`, then rechecks account identity, the preference and the
  retained-client list around the read. The preference may be absent.
  Retained clients live for the process lifetime, so an unchanged client
  and account can span leave/rejoin or reconnect. These checks do not bind
  a result to the currently active voice connection or its participants.
- SOURCE: [Desktop command dispatch](../../crates/runtime-desktop/src/lib.rs#L796)
  calls the generic [named command runner](../../crates/runtime-desktop/src/client_commands.rs#L249).
  Its client selection can fall back to the chat composer's client or the
  newest retained client. The
  [Native API query](../../crates/runtime/src/native.rs#L1034) and
  [desktop query implementation](../../crates/runtime-desktop/src/lib.rs#L1208)
  supply no voice-session authority. The desktop READY hook concerns the
  gateway session, and the sound-volume tweak concerns in-app sounds.
  The experimental scope hooks and synthetic coordinator provide no
  supported lifecycle contract for product reads.

### Minimum missing host contract

The host must be able to bind a per-user read to one live native voice
connection owned by the current foreground account, and confirm the target
is a participant in that connection. The binding must become invalid on
leave, reconnect or account switch, even when the account, channel and
participant IDs recur. Checking IDs before and after the command cannot
detect leaving and rejoining the same channel during a read.

Once Phoenix exposes that authority through a supported boundary, add a
desktop-owned read operation taking the participant ID. Resolve ownership
on the host, read on the bound client, and validate completion within the
same connection lifetime. Either execute within the native session's
serialized context or use an authoritative, non-reused connection
generation and revalidate it before returning. Abort on missing or stale
ownership, absent participant, pending response, malformed native value
or unsupported build. Return a typed native raw value with explicit
unavailability. The existing named command path can be reused only if
the host can guarantee that binding for the command and its result.
Account preferences, channel IDs and caller-supplied account IDs cannot
provide that guarantee.

### Review scope

Only this handoff changes. There is no product module, runtime or WIT
change, new dependency or storage. The existing plugin and stock runtime
behavior are unchanged by this diff. No Cargo build or test was needed
for the documentation-only change. No historical trial was repeated,
and Phoenix was not launched. No network changes or release publication.
N2 still requires native ownership, persistence, synchronization and
rollback evidence before N3 can proceed.
