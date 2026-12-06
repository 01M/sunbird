# VolumeBooster — native-first implementation plan

Date: 2026-12-06. **Authoritative active plan.** Replaces the post-v13 hybrid proposal. No production architecture selected yet. Current execution status: N2.6 offline containment; N2.5 ownership/merge unresolved; see [current execution order](#current-execution-order). Research branch checkpoint [3195dc4](https://github.com/01M/sunbird/commit/3195dc415b581f2f1dda358fb95fcc673c90222b); preserve history and evidence. The [superseded plan](IMPLEMENTATION_PLAN_HYBRID_ARCHIVE.md) is historical only. Do not execute its remaining gates in parallel.

## Objective and constraints

Port the behavior of Vencord VolumeBooster to Sunbird's Desktop Phoenix, initially Windows x86-64. Extend the existing participant and eventually stream sliders, preserve the native mapping, state, account isolation, mute/deafen, lifecycle and storage wherever evidence supports that. Keep received audio local; no microphone, transmit gain or global output change. No raw pointer exposed to plugins, no direct cache/database mutation, no global shared-literal edits, no guessed ABI or arbitrary-thread calls. No account-mutating requests for testing (upstream AGENTS.md); no manual settings PATCH, replay of account frames, synthetic sync to the service, or credential/account-data capture. Use offline synthetic fixtures and a controlled local sink for sync tests; real operator UI actions only on consenting test participants, after scope and outbound safety are established. Never intentionally send an extended value to Discord to see whether it is accepted. Do not collect conversation audio; optional objective level comparison uses a consenting quiet synthetic source and local scalar/RMS summary, not recordings.

Keep independent implementation: Vencord and PhoeCord are behavioral/RE references, not source to transplant. GPL compatibility and maintainers' preferred license/attribution must be checked before any reuse. Structural locators, verified original operands, bounded targets, all-or-none readiness and fail-closed behavior; fixed RVAs/hashes are research fixtures, not production fallbacks. Test on a real client or VM, not merely stand-ins.

## Baseline evidence at Native First reset (historical)

- 2383 SHA-256 2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945, v13 4a1166a and merged regression: subjective audible A/B/A at stock 1.9953 versus injected 4.0, manual restore. No measured PCM gain.
- 2498 SHA-256 30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898. Scope shadow and bounded active A/B (facf970e, 138 matched events), active mute/unmute (8b16cb84, 16 distinct matched events) passed at setter boundary; no active reconnect, replay, objective audio or automatic restore established.
- Named local_volume read returned A=14.3587293624878 at UI 50 and B=199.526229858398 at UI 200, with exact explicit account checks; initial getter script used wrong units. Getter v3 reverse/change isolation incomplete, not a blocker to offline work. set_local_volume user_id/volume fields and shared core identified statically; no live invocation, input scale or side effects proven. Missing desktop.main_account on operator install: read-only explicit ID path is NOT foreground/write authorization. Native cache.sqlite existence is NOT proof of volume persistence.
- Four stock clamp layers investigated on 2383: client raw 0..200, receiver raw 0..200, percent-to-gain conversion, participant dispatcher 0..2. Exact corresponding 2498 sites and active paths must be mapped independently. Replay is a separate branch, may overwrite gain; never infer its execution from static presence. v11 mixed synthetic burst probes, cap changes and incomplete leaf observation; negative listening is not a controlled native-state extension failure.
- Native reference formula through UI 100: g=(ui/100)^2.8; above 100 candidate g=10^((ui/100-1)*6/20). At UI 200 g=1.9952623. Earlier measured forward UI 400 -> raw 794.3282, not verified persisted/effective gain. UI 300 nominal g~3.981. Do not conflate UI, raw=100*g, and gain; two measured getter points do not prove entire inverse, snapping or setter semantics. Reject previous linear-above-200 policy as default, not as impossible alternative.
- 44/44 Cargo volume_ tests passed on aa54ea9 after upstream merge; standalone 40/40 tests passed at 0364dd4; nine additional storage tests at 3195dc4 not run. These sets overlap, not additive proof of functionality. No production integration of five offline model modules.
- Latest checked upstream Sunbird main [54433f4](https://github.com/sunbird-tools/sunbird/commit/54433f4ea800e0b234d1e1b748f8057f62fd5dc3), release 0.7.0, one commit beyond merged 00f0f95. Merge 4298165 was compiled/tested, not launched on merged runtime. Keep working DLL/injector and avoid silent executable update; new upstream sync must not change experimental fingerprint unnoticed.

## Competing designs and decision rule

A (preferred): extend native UI and actual native stored values; keep the native producer/receiver/conversion/participant path, adjusting only demonstrated local caps, including relevant lifecycle paths. Protect synchronization at the proven account boundary. Native persistence if safe and sufficient.

B (next): same native UI/state/producer, but retain the proven scoped downstream gain mechanism where a cap or native audio limitation actually requires it. Must carry the correct requested scalar and identity through the real path; current near-max x2 hook alone cannot reconstruct an arbitrary higher native volume. Prove this before implementation; do not silently replace native curve or add an unrelated reapply service.

C (fallback only): stock native state plus separately stored extended overlay, scoped gain and minimal recovery logic. Consider only after documenting an observed failure of A/B that cannot reasonably be resolved by a narrow native change. Even then prefer existing Sunbird plugin storage and narrow lifecycle support over wholesale promotion of offline models. A small synchronization cache may be sufficient for A/B if local values otherwise lost; that is not the same as a parallel audio state machine. Never implement competing production paths simultaneously.

A/B selection requires end-to-end live evidence, native state safety and sync containment, not the number of offline tests. If evidence incomplete, stop at the current gate.

## Gate N0 — freeze and baseline (offline)

Keep experimental branch, working build outputs, existing tests and reports; no deletion/rewrite. Pause volume_policy/preferences/transaction/coordinator/storage development; they remain test-only fallback models. The only production-surface change in the latest storage iteration was exposing atomic_file for reuse, not necessary for A/B. Do not carry that visibility change into a clean PR unless justified. Record exact current branch, binary hash, opt-in flags, active upstream and toolchain. Sync current upstream separately, compare trees and compile/test only when needed; no forced rebase, no silent Phoenix upgrade. No need to run untested fallback storage suite just to unblock native research.

**Exit:** one authoritative plan, reproducible saved gain proof, verified baseline and no active experimental amplification. Current checkpoint satisfies documentation freeze; verify local state before new experiments. Start new native-first prototype from a clean baseline or isolated research branch only after mapping, retain the old branch as evidence.

## Gate N1 — cross-reference the actual implementations (offline)

Read Vencord volumeBooster/index.ts at blob 0592fca5b26c7bc48f8e3ac1291b9732cde24ba3: both slider replacements, desktop vs web branch, outbound cap and incoming protection. Read PhoeCord a32930c1089e3000c601433c7a49d944616ffc42 hooks/volume.rs, ui/voice.rs, volume_booster.rs, PRs #219/#221/#246/#249, actual registration and signature data. Their volume cap patch redirects only the instruction operand, not shared 200 literal; group failures attempt rollback. Their KV remembers boosted user/stream keys during outbound sync and restores on incoming REST/gateway; not proof of account isolation or persistence. In their 2026-12-06 docs, 2.3.16 code closed, live verification 2.5.1 pending, 2498 volume signatures task 2.4.21 open. Don't equate count of sites with count of clamp layers.

Produce a pinned crosswalk table per site: build/architecture, semantic operation, UI/raw/gain units, caller and callee shape, original cap and operand, user/stream scope, update vs replay, observed vs static status, equivalent PhoeCord site or unknown, proposed local-only patch/probe or none. Trace existing 2383/2498 evidence first, then bounded read-only sigscan on operator's exact exe for gaps. Identify whether both UI range and inverse/display clamp need changes; don't repeat broad scans or old failed tests. Prove corresponding 2498 client setter (afb5470), receiver, conversion (cfb8268 call), dispatcher and replay independently; prior sites only seed hypotheses. Capture no tokens/IDs/raw account frames. Include negative or ambiguous matches as such.

**Exit:** verified semantic correspondence or explicit gap for each path; shortlist of minimal sites with reasons and no actual mutation. If new build, revalidate before continuing. This can be done without voice partners.

## Gate N2 — native state, persistence and synchronization boundaries (offline + controlled stock-only trials)

Trace ordinary setter and getter to the actual in-memory state owner, per-user/per-stream map, defaults, update/same-value rules, snap, account ownership. On 2498 follow the shared native handler's post-clamp consumers including default/user branch and deferred tasks; identify persistence serialization, reload and incoming/outgoing merge by dataflow, not symbol name or telemetry. Examine source of runtime/store.rs (read-only SQLite, main account key can be absent), existing runtime transport APIs and settings/proto handling. Metadata/table/schema inspection only on a safe local copy or read-only database access; no SELECT * over user data, no modifying SQLite, device prefs or native map memory. Store only aggregate findings; do not commit real IDs or content.

Compare local retention vs remote account state vs ephemeral audio state. Determine where raw values are rounded/clamped on write, read and deserialize; what is genuinely persisted locally, where outgoing settings cap belongs, and how incoming ordinary updates interact with local extended values. PhoeCord's observed reference is PreloadedUserSettings audio_context_settings field 16, user/stream maps, volume f32; verify schema and actual route separately on Phoenix, do not assume all paths covered. Check existing transport support on current build, especially streamed responses. Prefer native serialization/merge boundary if it covers all paths; don't add generic network interception solely because reference project uses it. No arbitrary HTTP requests.

Use synthetic fixtures for outgoing stock/extended/mute/stream/unknown fields, inbound capped echo, explicit local reduction/reset, unrelated account updates, malformed data, new session and restart semantics. Preserve unrelated data; verify outgoing bound in every enabled path. If extension may be exported and boundary unproven, remain read-only/stand-in; do not enable above-stock native writes on a connected real account. If possible use an isolated offline/local-only stand-in for extension, never tamper with a real account to establish protocol.

**Exit:** evidence-backed source of truth and lifetime, identified sync routes/unknowns, precise testable containment contract. Native storage preferred; only propose small cache if a specific loss/overwrite is demonstrated. No broad persistence module work yet. Can proceed largely solo.

## Gate N3 — minimal controlled native-state experiment (requires N1/N2)

Verify exact binary and client/foreground binding before every experimental write path; normal operator native UI preferred over synthetic commands. Build distinct opt-in research DLL in new target dir, stock mode default, retain tested gain DLL. Do not run overlay and native-range probes together. Prove stock controls unchanged first. Validate patch readiness as a group; on locator mismatch skip extension. Restore paths and outbound containment must be ready before enabling. Use quiet synthetic source, low output level, modest raw gain extension just beyond stock (for example 250 raw = 2.5 gain; nominal UI ~233, not 250 UI). Bound first trial gain at 2.5, subsequent validated trials at 4.0; choose UI max consistent with actual curve/units (nominal UI ~300.7 at gain 4). No adoption of Vencord's full 1..5 multiplier until safe native range proven.

For the same operation correlate requested UI, forward raw, client store readback, receiver raw, conversion output, final setter original/output and normal mute state; only then measure audible/RMS result if another participant available. Distinguish getter success from final application. Test small extension and revert via ordinary native control; no timers, synthetic sentinel values, simultaneous patches that obscure causality, or unverified queue completion. No cached native pointer invocation. If native UI is not ready, consider named setter only after exact foreground ownership, ABI, units, side effects and outbound protection verified, with ordinary stock control and safe rollback; do not use general fallback command selection. Account switch or lost identity stops test. Compare original vs narrowly modified path. When no participants, only validated read-only/offline work; live audio remains pending.

**Exit:** repeatable native extended state and actual gain through path A, or exact failing boundary and evidence. If A fails, test B only at identified boundary with correct scalar transport; if A/B fail, record reason before C. No product claims from a single read or patch flag. Establish subjective A/B/A plus optional objective RMS under non-clipping conditions; report expected gain vs measured.

## Gate N4 — native UX, isolation and lifecycle (live)

Complete A/B selection using two consenting participants: A stock/B stock; A boosted/B unchanged; A reduced while B unchanged; reverse; mute/unmute, deafen/undeafen; repeat same value, drag and keyboard if supported, reopen native menu, 0/50/100/199/200/just above and several extended points within verified cap. Verify native raw values and final gain, no jumps except documented native snap, no global gain, no shared stream/voice state. Test leave/rejoin, participant rejoin, restart and incoming settings echo using safe fixture where live network test is not permitted, account isolation, disable/uninstall and restoration to safe stock. Do not equate disconnect with proven teardown or command ack with effective output. If disable requires restart, state that explicitly and verify that no out-of-range stored state escapes on startup with plugin disabled. Prefer standard native updates over inventing reapply; add targeted recovery only on observed failure. No forced unsupported values, no recording of voice conversation. Stream parity is a separate gate: keys/defaults, controls, engine paths, mute, concurrent streams; if unavailable ship voice-only explicitly.

**Exit:** documented PASS/FAIL per criterion, no unresolved safety-critical sync/restore/account bugs. Prefer native semantics over feature count; defer unsupported platform/stream functionality honestly.

## Gate N5 — minimal Sunbird integration and review

Use current upstream runtime/locate structural conventions, typed SDK/WIT and held tweak if appropriate, e.g. no-animations plugin pattern. Inspect real user context-menu slider separately from new add-menu-action (adds menu rows, not slider extension); redraw API may be useful but is not a volume API. Plugin should expose only opt-in and supported maximum/multiplier settings, retain native UI, no raw addresses/debug-only APIs. Define runtime resource lifetime/disable behavior from N4; no always-on range patch. Separate structural locator and runtime behavior only if reviewer prefers a stack of focused changes. No full research history in upstream PR. No copied GPL code. Run sigscan on validated builds; unit/stand-in tests, cargo fmt/clippy relevant targets, build and actual Windows runtime test. Unsupported build fail closed. No macOS/Linux claim without device test.

Before submission recheck public issues/PRs, current Gerrit and author parallel work; user already asked on Sunbird #130 on Dec 5 (no response as of prior audit). Sunbird 0.7.0 CONTRIBUTING.md: Gerrit authoritative, GitHub PR imported as one squashed change, merge commits rejected in Gerrit, +2 review/+1 verified and trusted CI gate. Use clean focused branch based on latest upstream, submit only after user approval, include sanitized test evidence and limits. No PR/comment sent by this plan.

**Exit:** installable opt-in plugin on supported platform, reproducible tests, meaningful small review change and accurate scope.

## Current execution order

Current evidence checkpoint: [013221b](https://github.com/01M/sunbird/commit/013221b156cdd2802dd69729397e834df414b605), 2026-12-06. Detailed results in [NATIVE_STATE_TRACE.md](NATIVE_STATE_TRACE.md), [NATIVE_SITE_CROSSWALK.md](NATIVE_SITE_CROSSWALK.md) and [TEST_RESULTS.md](TEST_RESULTS.md). Earlier plan checkpoints moved verbatim to [PLAN_CHECKPOINTS.md](PLAN_CHECKPOINTS.md).

| Gate | State | Remaining requirement |
| --- | --- | --- |
| N0 | Documentation freeze complete | Recheck actual local baseline before new experiments. |
| N1 | Sufficient to start N2; not fully closed | Exact 2498 task/dispatcher/replay linkage, stream controls, production locators and independent live confirmation. |
| N2 | Active (N2.6 offline; N2.5 unresolved) | Native ownership/lifetime, outgoing containment and incoming reconciliation. |
| N3 | Blocked | N1/N2 prerequisites and rollback/outbound safety before any extended native write. |
| N4 | Not started | Full UX, lifecycle, isolation, restart and stream parity validation. |
| N5 | Not started | Minimal opt-in integration, compatibility and upstream review. |

### N2 progress

| Substep | Status |
| --- | --- |
| N2.1: Vencord/PhoeCord and protocol review | Reference review complete; native behavior is not inferred from prior art. |
| N2.2: bounded static routes | Complete as a discriminator: audio-settings literal absent in scan; AUDIO_SETTINGS_UPDATE xrefs form one chain, not two proven handlers. |
| N2.3: passive Sunbird probe | Live registration and REST callbacks verified. Both Gateway subscriptions unavailable. |
| N2.4: route correlation | Stock change/restore each followed by PATCH settings-proto/1 HTTP 200; no exclusive route claim. |
| N2.5: native state and synchronization | In progress. Pinned schema, four live response shapes and two outbound shapes verified. Native storage, exact scalar path, serializer and merge remain open. |
| N2.6: containment contract | Started offline: 13/13 outgoing fixture groups and 16/16 incoming decision cases. Actual runtime containment, complete route coverage and incoming merge remain open. |

### Next single action (N2.5/N2.6)

Outgoing route, response and outbound field shapes, native getter/writer family, live route origin and bounded caller/metadata discriminators are complete as recorded in [NATIVE_STATE_TRACE.md](NATIVE_STATE_TRACE.md). Exact native serializer not located; defer generic static recursion and RIFT. The copy-only outgoing fixture candidate passed 13/13 groups at 2b74266; 16 incoming synthetic decision cases now passed. These are not runtime containment or merge implementations. Source review found that final send action processing can fail open and ordinary gateway subscriptions require a registry entry. READY has separate parsing paths; native DispatchObserver wrappers outside the registry provide a candidate observation point, not a pre-merge boundary.

The [name-only DispatchObserver census](RUNTIME_INCOMING_NAMES.md) passed 11/11 targeted tests and live READY/heartbeat/four USER_SETTINGS_PROTO_UPDATE callbacks (013221b). Observer coverage established for that name, not reducer identity or unique dispatch count. Budget exhausted; AUDIO_SETTINGS_UPDATE remains unknown. Upstream v0.7.0 merged at fd12d8d; version-only change verified and research base64 dependency preserved. New tree not compiled; no Phoenix update.

Incoming name-based static series closed at 73ba1e7. Both success-path bodies consume 0xa8-stride/tag-0x0c records and schedule tasks, but do not establish native audio merge or ownership. Shared record size with c867260 is a clue only. Do not follow task descriptors or unknown helpers on this evidence alone.

Next single action: N2.6 concrete offline Rust final-body decision and local test sink, as specified at the end of NATIVE_STATE_TRACE.md. Reuse bounded wire logic where justified, compare existing goldens, test actual output and rejection behavior across modeled immediate/deferred action paths and failures; no network, real payloads or live transport integration. No new user trial, scanner or build required until implementation review. Native ownership, persistence, incoming reconciliation, complete outbound containment and rollback remain open. N3 blocked.


The response-shape experiment is finished. Keep the temporary probe disabled unless a new scoped test needs it. Never assume that observing a response identifies the outbound body or proves application of incoming settings. The lack of a cache key match is not proof of absent native persistence. Operator-reported restart retention is not a controlled extended-state test.

Do not develop separate preference storage, coordinator or recovery modules unless a specific native failure demonstrates need. Keep N3 blocked until the relevant N1 paths and N2 containment requirements are met. Preserve all prior evidence and record exact build/source, executed checks, limitations, rollback and next single action after each step.
