# VolumeBooster implementation plan

Date: 2026-12-05. Status: proposed engineering plan, not completed implementation.

## Baselines and evidence

- Working source v13: 4a1166a58272cb4a1ad05ccc026372f7df679ef2. Windows Phoenix build 2383, SHA-256 2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945. Preserve DLL, old injector, and executable version.
- Latest upstream observed: Sunbird 0.6.9, 49ae9edb09bff405b89509868435262427cac837, 21 commits after previous merged base 9823d96. Merge 7415db631c1ecca7c53c0ec6c511c48efc7aa7a7 preserves both parents; verified 568 non-directory entries, all 38 branch-specific changes, exact upstream content elsewhere. Only runtime-desktop/src/lib.rs and sigs/src/locate.rs overlapped; independent insertions. Remote branch updated, local Windows checkout/build not updated by this operation.
- Successful subjective A/B: stock 1.9953 vs boost 4.0, three substitutions, reported louder. Expected +6.04 dB in linear unsaturated path; no measured RMS, reverse A/B, stream parity or identity proof. v11 failure cause unresolved. No further upstream clamp hunting absent contradictory evidence.
- Minimal v13 two scoped calls to the six-instruction setter 0xfc827b0; original stores nonnegative scalar at object+0x2a0 and product with object+0x2a4 at +0x298. Original stock caps untouched. Second caller observed but its exact lifecycle role not established. Addresses are only 2383 evidence, never runtime fallbacks.
- Upstream currently pins desktop 2498 in web/discord.json; test 2383 first and 2498 separately. New injector still applies staged Discord updates even with explicit DLL. Use old tested injector; do not install staged update or downgrade an existing newer executable.
- Contribution process: Gerrit is authoritative; GitHub PRs are automatically imported as squashed changes per current AGENTS.md at cf53563. Current source: https://github.com/sunbird-tools/sunbird/blob/49ae9edb09bff405b89509868435262427cac837/AGENTS.md . Review +2, Verified +1; CI requires trusted owner or trusted +1, changes invalidate prior +1. Gerrit search not accessible here.
- Behavioral reference: https://github.com/Vendicated/Vencord/blob/main/src/plugins/volumeBooster/index.ts (blob 0592fca5b26c7bc48f8e3ac1291b9732cde24ba3). Two slider extensions; multiplier 1..5 step .5 default 2; native desktop relies on existing audio engine, web/Vesktop adds GainNode; caps outgoing settings at 200, protects boosted local state against incoming sync. No copy of GPL implementation. Official Social SDK Call::SetParticipantVolume documented local range 0..200 is a reference contract, not evidence of Phoenix ABI.

## Product scope and non-goals

Local per-user and per-stream playback amplification; native menu; configurable maximum; predictable independent settings; mute/deafen respected; ordinary stock behavior untouched when disabled. No microphone/transmit changes, no global output gain, no audio recording, no HTTP writes, no arbitrary plugin memory access. Windows x64 first, other platforms only when validated. Native runtime owns identity, command/thread/lifecycle handling and application; plugin owns UI policy and multiplier setting through a narrow supported interface.

## Proposed architecture and critical tradeoffs

Hybrid: retain original native maps, mute, clamp and synchronization for stock values. Local extended overlay only for above-200 positions. Use stable semantic keys scoped to account and target kind (user or stream), not audio object address. Stream key semantics and account boundary must be demonstrated first. Store bounded user preference, not computed gain or native addresses. A native setter update resolves target identity in a valid connection and uses original path; apply extended scalar only if enabled, matched identity, live generation and not muted. Unknown/ambiguous target passes stock. Second caller and rebuild/replay path must re-resolve same identity, never blindly override every 2.0. Any future direct call requires proved ownership and execution thread; do not call cached pointers from JS or WASM. Consider scoped synchronous call context rather than persistent pointer registry when dataflow permits; no TLS across async boundaries.

Native map extension is a fallback if overlay cannot safely trigger updates or render; it would require additional sync/persistence proof. Vencord native-store strategy does not transfer automatically because Phoenix clamps before native map write. Separate local overlay avoids exceeding remote schema by construction, provided no high values enter native sync path. Confirm observed sync rather than patch HTTP. Native changes in stock range clear or update an override according to explicit policy; mute always wins; keep boosted local preference through capped incoming sync only if intentionally chosen and proven. Use one canonical source for stock values and one for extra preference, no parallel full-volume maps.

Critical: moving 250 -> 300 -> 400 can yield identical clamped stock state. The original setter may deduplicate and never publish an update. Must prove a legitimate native reapply or supported task path for extended-only edits, plugin disable and restore before UI implementation. A direct leaf call from console is not acceptable. Do not rely on jiggling slider or temporarily reducing volume as production solution.

Scale proposal: preserve native curve at <=200; above 200 use continuous bounded extension e.g. g(200)*v/200 (g(200) about 1.995262, so 400 -> 3.9905). Exact v13 test 4.0 remains separate. Choose endpoint/multiplier after validation; initial cap 400, later evaluate 1..5 multiplier parity (max UI 1000 only if validated). Never extrapolate Phoenix exponential beyond 200 (400 would map to 7.943, 1000 to ~501). No unbounded/NaN/Inf/negative boost; clamp preference and preserve native finite/mute handling. Stream native default and mapping may differ; validate before sharing formula.

## Ordered implementation gates

### 0 — preserve and regress (passed)

Backup v13 DLL outside target dir; keep original binary hash and old injector. Pull experiment branch fast-forward-only after clean working-tree check. Build merged source with both test/minimal flags; run minimal state tests. Check new DevTools shortcut Ctrl+Shift+X. Repeat A->B->A at 199->200 per mode switch on one quiet stable source; log actual stock and boost scalar, ensure audible restoration. Optionally compare WASAPI loopback local RMS (fixed device/output, quiet repeatable source, no raw audio uploaded). Cancel and restore. Fail: preserve old DLL, isolate upstream regression; no new feature changes.

**2026-12-05 checkpoint:** merged build reportedly launched; Ctrl+Shift+X works, both minimal hooks ready, A/B/A audible stock -> boost -> stock confirmed with two 4.0 substitutions and final stock 1.9953. See TEST_RESULTS.md. Executable SHA-256 matched exactly; Windows targeted minimal tests 3/3 passed. Gate 0 closed.

### 1 — semantic identity (v14, observation only; current)

First capture: scripts/volume-identity-capture.ps1, four explicit stock-only phases A1/B1/A2/B2; observe known native map, gain constructor and tagged participant dispatcher; equality aliases shared across phases, no raw keys in exported report. Built-in observers do hold raw snapshots locally. No leaf correlation yet, 16-byte peek limits key coverage. Source reviewed, Windows execution pending. Stop on cleanup failure; no permanent hooks or gain changes.

Map existing high-level keyed operations to final participant dispatch. Evidence roots: 0x6067f70 native map write with key-like RDX and f32 ptr R9; user/stream getters 0x6aeb1a0 / 0x6af1680; task subtype 0x8000000000000012, record+0x10/+0x18 key-like fields; 0x86b2a10 command construction; SetParticipantGain outer 0x8000000000000002 / inner 0x0b, nested payload+0x20 f32; 0xfae7210 matched lookup and final call 0xfae98a3 plus second 0xfaeaf30. Compare key representations statically and dynamically using bounded scoped observation on verified ABI. Do not assume 24-byte key is user ID or hook Rust dual-register return as C struct. Use local equality / session aliases in output, no raw user IDs, addresses, tokens or audio. Do not reuse stale native pointers. Establish whether stable user ID, internal media handle or composite connection/participant key travels each boundary. If translation required, recover mapping and lifecycle; prefer already-known tagged record/caller over broad event scans. Tests A/B participants, A again, B again, leave/rejoin and stream start; compare stable key and generation. Gate: distinct identities, known relation UI->engine, no false association; pass-through audio unchanged.

### 2 — target-specific minimal engine

Replace v13 exact-token, transient-address selection with target-keyed local gain preference. Use verified final update and second/replay semantics; validate scope and generation. Keep stock UI and caps for this stage. Demonstrate two independent targets A boosted/B stock, then reverse; mute/unmute, disconnect/reconnect, stale object reuse, unknown target and disable/restore. Compare 1x, 2x, 3x, 4x where safe; objective level check on quiet source. Prove native reapplication without changing stock value, including restore on last hold release and multiplier reduction. No direct cached pointer writes. Gate: independently adjustable, reproducible, rollback works.

### 3 — extended native UI

Reuse scoped verified slider locators from v4, not upstream probe/cap detours. Hook identity-aware read/display and adjustment path; stock setting stays within native range, above-stock overlay drives setter on each distinct extended position even if native stock unchanged. Test exact 0/100/199/200/201/250/300/400, drag and click, reopen menu, change between boosted users, no unrelated sliders, no jump at threshold, multiplier changes and disable. Initially voice only if stream identity not established. Gate: continuous predictable volume, correct label/readback, no spurious resets.

### 4 — persistence and sync

Investigate native sync contract and account-scoped host storage; WIT storage has get/set/delete/keys but per-account semantics must not be assumed. Version schema, validate finite range, handle corrupt/missing storage and account switch, write outside audio-critical path (commit/debounce), never export >200 to Discord. Preserve local choice across restart/reconnect and incoming capped sync only as explicit policy; ordinary stock selection removes override. Disable resets live gain and UI, decide retain dormant preference vs erase; recommended retain local preferences, expose reset, apply only when enabled. No real account-mutating requests for testing. Gate: reload/restart/account A vs B, sync and restore, bounded storage.

### 5 — stream parity

Recover distinct stream identifier/context and confirm that actual stream audio reaches same or alternative setter. Validate stock default, user voice vs that user's stream independent, multiple streams, start/stop, restart, mute and reconnect. If not available, ship voice-only feature labeled accordingly; do not claim stream support from shared slider alone.

### 6 — production host and plugin

Keep production implementation separate from historical diagnostics. Typed Rust host service, finite bounded configuration, supported platform readiness and unavailable status, no native addresses/unsafe ABI in guest. Existing wit/tweaks.wit held resource and runtime-desktop/src/holds.rs provide lifecycle model; numeric setting may need parameterized hold or typed capability. Existing settings.wit number/select and SDK derive Settings suffice for UI; default multiplier 2 after validation, select options if desired. Define ownership policy (single owner or explicit precedence), release on disable/unload, avoid holding locks across native calls and avoid heavy work on audio thread. No discord-write or HTTP grant needed for local playback. Check with maintainers before final WIT changes. Integrate locators in crates/sigs, located LazyIndex and sigscan LOCATORS; current research module declaration alone does not register complete locator checks. Every unsafe invariant, target ABI, unique signature, failure behavior and partial installation reviewed. Gate: no debug-only API dependency, no historical probes in production path.

### 7 — compatibility and review

Windows 2383 then pinned 2498; verify binary hash, locator output, stack/argument ABI, both call sites and semantic identity; unsupported build fails closed with normal client behavior. No global RVA fallback. Do not infer Mac/Linux/ARM support. Tests: math/invalid input, selection isolation, generation invalidation, mute/deafen, reapply, replay, disable, settings schema, locator mismatch and partial installation; run targeted cargo tests, lint/format and sigscan check. Windows live A/B, two targets, streams, restart, reconnect, plugin unload and soak. Small independently reviewable changes via Gerrit, first native locator/host capability, then guest/plugin (split only if independently safe). Review +2 / Verified +1; submit focused changes via GitHub PR import or Gerrit directly; no direct upstream pushes.

## Acceptance matrix

| Requirement | Evidence required |
| --- | --- |
| Audible >200 | repeat A/B and reverse, quiet source levels if practical |
| Isolation | two users, same user voice vs stream, account/connection changes |
| No unintended effects | stock range and mute/deafen pass through, unrelated outputs unaffected |
| UI update | 250 -> 300 -> 400 with native ceiling unchanged still reapplies |
| Persistence | restart/reconnect restore selected target; sync capped; corrupt state safe |
| Disable | actual live stock gain restored without manual slider; no stale pointer |
| Compatibility | validated locators and ABI on supported binaries; fail closed elsewhere |
| Integration | narrow host interface, lifecycle cleanup, tests, Gerrit review |

## Current source references

- [Sunbird upstream at merged revision](https://github.com/sunbird-tools/sunbird/tree/49ae9edb09bff405b89509868435262427cac837), [AGENTS.md](https://github.com/sunbird-tools/sunbird/blob/49ae9edb09bff405b89509868435262427cac837/AGENTS.md)
- [WIT tweaks](https://github.com/sunbird-tools/sunbird/blob/49ae9edb09bff405b89509868435262427cac837/wit/tweaks.wit), [settings](https://github.com/sunbird-tools/sunbird/blob/49ae9edb09bff405b89509868435262427cac837/wit/settings.wit), [worlds](https://github.com/sunbird-tools/sunbird/blob/49ae9edb09bff405b89509868435262427cac837/wit/worlds.wit), [holds](https://github.com/sunbird-tools/sunbird/blob/49ae9edb09bff405b89509868435262427cac837/crates/runtime-desktop/src/holds.rs)
- [Vencord VolumeBooster](https://github.com/Vendicated/Vencord/blob/main/src/plugins/volumeBooster/index.ts), [Discord Social SDK local volume](https://discord.com/developers/docs/slayer-sdk/classdiscordpp_1_1Call.html)
- [Our transport evidence](TRANSPORT.md), [test results](TEST_RESULTS.md), [fingerprint](BUILD_FINGERPRINT.md), [reproduction](REPRODUCTION.md)

No new runtime code in this plan commit. Windows merged build, objective measurement and native identity semantics still pending.

**Identity capture v1 checkpoint:** all hooks cleaned up, exact key words identical across phases; target distinction not established. Revision 2 uses Russian prompts, arbitrary volume changes, A/B/A/B target labels and aliases of existing pointer snapshots; static/dynamic key semantics still need proof. No gain changes.

**Identity capture v2 checkpoint:** native map and constructor's first 16 bytes distinguish A/B/A/B consistently (see TEST_RESULTS.md). This narrows the identity gap to key representation/translation and final matching. Shared second constructor word/first nested key word is not sufficient. Next `volume-identity-layout-capture.ps1` reads known functions/branches only, no observer or user volume changes. Decode length/tag/key layout and exact participant match before adding a scoped diagnostic. No production identity or new gain changes yet.

**Identity layout checkpoint:** constructor copies RDX/R8 byte span into owned string-like key; participant hash consumes pointer and length (not capacity). Added optional console-only specialized entry observer `volumeIdentityHook`, enabled only with SUNBIRD_VOLUME_IDENTITY_TRACE=1 on Windows x64, mode/RVA validated plus exact binary hash and call-edge checks in script. It reads bounded 1..128 byte spans via Os::read_memory only during current callback, emits process-random equality aliases (exact bytes hash, decimal u64 hash matching native map hash), no raw key bytes/IDs in these specialized events. Generic observation unchanged. Build-specific diagnostic, not production locator/API. Three temporary hooks: native map, constructor, participant hash. No gain path change. Two pure tests authored; Windows build/test/run pending. No claim identity across reconnect or audio-object association.

**Full-key v1 checkpoint:** 28/28 constructor keys are decimal 18-byte strings whose parsed numeric alias matches native map, distinct A/B and repeatable. Hash observer starved by unrelated traffic before filter. Revision 2 moves to existing verified dispatcher entry +0xfae7210 (exact caller +0xb5b65eb, tag 0xb, 40-byte record), adds exact matched audio lookup caller +0xfae9893 at +0xfbfb830, and records object alias + gain at existing scoped minimal call hooks. Separate thread/connection/handle/object aliases; no retained pointers or raw key export. Match filters before capture budget, 32 per site and 32 leaf events, generic hook behavior retained. Compare same-thread sequence and expected gain, not claim causal identity from mere temporal adjacency. No new gain substitutions or production code; Windows tests pending.

## 2026-12-05 upstream and prior-art checkpoint

Merged upstream cf53563922538caeeefd11da2dbd369544777afb (12 commits after 49ae9ed) in cd601aed38ef0c0bf22fcb3c560c3e22b104fd1a; both parents verified, 578 tree entries, 42 experiment-specific files preserved, 3 independent overlaps (.gitignore, runtime-desktop/src/lib.rs, sigs/src/locate.rs). No new runtime change in docs commit. Windows build/regression and identity trace revision 2 are pending. Keep 2383 and old injector. See [UPSTREAM_AND_PRIOR_ART.md](UPSTREAM_AND_PRIOR_ART.md) for updated submission flow, earlier macOS attempt and PhoeCord evidence. Do not copy GPL-derived code. Retain minimal gain boundary approach; prioritize opt-in lifecycle, actual live audio proof and small structurally located review changes. Consider a short public coordination inquiry before PR, no upstream issue or PR created by this checkpoint.

**Full-key v2 checkpoint / v14.1:** 395 events; 79 same-thread consecutive dispatch/lookup/leaf triples; distinct A/B identities and objects within a single call, all 16 observers cleaned up. A2 capped. See TEST_RESULTS.md. Direct numeric ID equality and reconnect remain open. Revision 3 adds exact comparison of canonical decimal strings and native map u64 to two operator-supplied IDs, with a 180-second local expectation window, explicit clear per phase and only A/B/other/null labels in the event journal. New `scripts/volume-identity-exact.ps1` verifies stock-only A/B/A/B and operator reconnect A/B, rejects capped or incomplete phases; exact IDs are not committed or exported in the report. No gain behavior changes. Windows build, tests and live verification pending. Gate 2 remains blocked until exact identity and reconnect evidence; later scoped gain experiment must not rely on cached pointer or trace adjacency for causality. Preserve v13.
