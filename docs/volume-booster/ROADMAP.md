# Historical roadmap

**Current authoritative plan:** [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md), native-first revision 2026-12-06. The entries below retain historical evidence and are not the current sequence. Do not treat historical unchecked items as tasks. The current gate and next action are maintained only in the active plan.

## 1. UI and diagnostics

- [x] Locate shared user/stream control and slider constructor.
- [x] Recover math and extend UI with scoped hooks.
- [x] Confirm 400% UI.
- [x] Instrument inverse, forward, user and stream operations.
- [x] Confirm elevated numeric operation arguments.
- [x] Record exact tested Phoenix executable version and SHA-256 (2383); full DevTools commit/channel still pending.
- [ ] Explicit journal reset and privacy-preserving object correlation.

## 2. Voice engine (current blocker)

- [x] Disassemble user downstream target 0x32ae03b.
- [x] Disassemble stream dispatch target 0xdc8018e.
- [x] Inspect user next call 0x32b5f11 and stream calls 0xdc7c42d / 0xb00ae51.
- [x] Inspect metadata 0x16c00190, user dispatch 0xdc7f7e3 and helper 0x400b9b5; identify common wrapper 0xb00ae51 and candidate trait vtable (72 bytes, align 8).
- [x] Inspect stream method 0xdcc9f50 and user conversion 0xdc7a4a9; identify stream f32 call 0x31cadc4 and user metadata 0x16bffbf0.
- [x] Decode user metadata and inspect 0x31cadc4: user method 0xdcb26a0, stream tail targets 0x5b7b5a0 / 0x5b79dc0.
- [x] Inspect user method and both stream tail targets: shared setter B 0x5b79dc0, alternate A 0x5b7b5a0, both clamp finite volume to [0, 200] on the inspected branch.
- [x] Inspect remaining tails and substitution constants: snap references 54.2033208 -> 18 and 100 -> 100; common consumer 0x5b7b1c0, conditional B consumer 0x5c6e0e0.
- [x] Inspect both post-clamp consumers and decode labels stream/default/user; identify deferred update candidate with 300-ms-like constants and additional user record.
- [x] Inspect immediate paths and deferred metadata: B obtains a new float through 0x577fc40 and constructs a 496-byte task, A iterates records via 0x5b79930, deferred task candidate method 0x5a40520.
- [x] Decode immediate B metadata, inspect getter wrapper and A handler; identify B method 0x5a3ef20, separate float getters 0x6aeb1a0 / 0x6af1680, and deferred call to known telemetry event function 0x6551d80.
- [x] Inspect immediate B method and both getters, decode A task table: native keyed maps return raw f32 (defaults 100/18), nested B method 0x59cbf70, A method 0x5a40250.
- [x] Inspect nested B and immediate A methods: both converge on 0x59cbf70, which constructs tag 0x27 / flag / f32 and calls 0x5a39af0.
- [x] Inspect shared consumer 0x5a39af0: copies command to buffer and calls 0xaf8a65b.
- [x] Inspect 0xaf8a65b: copies 88-byte command and calls 0xaf90686.
- [x] Inspect 0xaf90686: context predicate; calls 0xaf90f43 or copies 96-byte record.
- [x] Inspect 0xaf90f43: short context-adjusting thunk to 0xaf943aa.
- [x] Dynamically verify user slider and native map update route: six hits each, expected mutation caller 0x59cc243.
- [x] Decode captured snapshot: 156 -> 147.2312 and 400 -> 200.0000, three repetitions each; user clamp confirmed dynamically.
- [x] Build/start v5 and confirm the shared command-handoff locator and hook install (all diagnostic flags true, probe idle).
- [x] Validate v5 pass-through command values: 184-event journal; stock-range values preserved, above-cap user values arrive at handoff as 200.
- [x] Controlled v5 one-shot probe: 200 -> 400 at #0189, followed by two stock 200 commands; actual gain unverified.
- [x] Build/start v6; all three observed duplicate commands modified 200 -> 400, expected burst timeout, no later stock command in supplied journal.
- [x] Record v6 subjective listening outcome: no audible increase above UI 200 despite modified handoff commands.
- [ ] Inspect actual downstream command receiver/transport, starting from 0xaf943aa; distinguish delivery from disposal and identify float consumer. Check whether state is reread.
- [ ] Establish objective gain and verify restoration. Final engine receipt remains unverified.
- [ ] Complete insertion/audio-command trace; characterize receiver before permanent native-store extension.
- [x] Inspect state-update wrapper 0x58139b0; identify descriptor dispatch call 0x62476f0.
- [x] Inspect A/B callback metadata headers and state dispatch: first methods 0x59cc910 / 0x59cc200; actual indirect call appears to use slot +0x20.
- [x] Decode callback slots +0x20 and inspect A/B methods: shared mutation candidate 0x6067f70, A state offset +0x30 and default 18, B base state and default 100.
- [x] Inspect 0x6067f70: reads R9 f32, compares defaults/existing value, prepares unchanged f32 in record+8, calls 0x68c41b0; no upper clamp in shown body.
- [x] Inspect 0x68c41b0: both update and insert copy the 16-byte record unchanged into 24-byte buckets, float at bucket+0x10.
- [ ] Verify runtime state commit and boosted value retention; inspect 0x6aea4d0 if needed.
- [ ] Determine common transport, actual receiver and gain representation.
- [ ] Measure gain at engine boundary and distinguish clamp from dynamic processing.
- [ ] Verify effective amplification objectively (quiet repeatable input, fixed output settings, no clipping).

The native map read paths and immediate tasks have now been inspected. Continue from [TRANSPORT.md](TRANSPORT.md), using read-only DevTools on the fingerprinted binary; handle missing function bounds for thunks. Do not keep raising the UI maximum. Avoid blind patches or a lengthy walk through unrelated async bookkeeping.

## 3. Correct semantics

- [ ] Verify independent per-user and per-stream volumes with multiple targets.
- [ ] Verify reopening, reconnect, restart and account sync.
- [ ] Evaluate native-store-first design against actual write, persistence and sync contracts; use separate local storage only if needed (see ARCHITECTURE.md).
- [ ] Identify outgoing settings sync and incoming update paths; preserve stock sync range and boosted local values where required. Do not confuse deferred telemetry with sync.
- [ ] Design predictable above-stock scale, preserving stock behavior below 200.
- [ ] Verify rollback and disabled behavior, including boosted stored settings.

## 4. Upstream integration

- [ ] Review native API design and ABI/locator robustness.
- [ ] Implement a Rust/WASM plugin and configuration.
- [ ] Automated regression tests and cross-build sigscan validation.
- [ ] Prepare clean upstream PR; separate research-only instrumentation.

## Checkpoint

Code fd9a439 (diagnostics v4) is the observed working research checkpoint. All three added trace status flags true. Forward 400 -> 794.3282 -> user operation 794.3282; stream 270 -> 323.5937 -> stream operation 323.5937. Actual audible boost unverified. Keep the existing prototype intact while investigating the next boundary.

## Handoff materials

Before investigating further, consult [REPRODUCTION.md](REPRODUCTION.md) and [BINARY_EVIDENCE.md](BINARY_EVIDENCE.md). Earlier candidate searches and failed approaches are in [DISCOVERY_INDEX.md](DISCOVERY_INDEX.md) and [RESEARCH_HISTORY.md](RESEARCH_HISTORY.md). Do not restart from string discovery unless the binary has changed.

## Research strategy reset

Bundle receiver-side dynamic observation and independent engine-symbol reconnaissance in scripts/volume-receiver-capture.ps1. The script checks the known disk executable fingerprint, uses authenticated localhost eval/events, temporarily observes three known function entries, records idle and interaction hit counts, extracts only producer tag and finite f32 for 0x27, resolves actual receive callers and searches selected engine-side anchors. Distinct event observations are not counts; logging can saturate or be evicted. No gain changes, final receiver result, or new build. Prefer confirmed float consumption, target scope and objective audio verification before further prototype changes. Source review only; the script has not run on Windows.

## v7 checkpoint

- [x] Resolve outer tag 0x34 and nested tag 0x27, locate second [0,200] clamp in receiver 0x8b15f3f.
- [ ] Validate v7 locator/patch installation, repeat controlled v6 listening test with receiver cap 400, restore stock manually. If still negative, trace the two post-clamp consumers (0xaf8d06b and 0x8b2bb90); do not infer final gain.
- [ ] Verify numeric gain and independent target semantics before considering permanent native-store implementation.

## v8 diagnostic decision

v7 negative. Add scoped pass-through receiver input (sixth f32) and first post-clamp call (fourth f32) traces, preserving existing receiver cap and bounded upstream probe. Require both diagnostic hooks and cap installation before arming. New arm-zero replaces stock 200 with zero through the same bounded probe; compare against normal slider zero and restore manually. This is a causal control, not a new amplification patch. If zero reaches the post-clamp call and does not attenuate, investigate application/alternative routing; if zero attenuates and 400 arrives, investigate downstream range or audio processing. Traces are global and not identity-correlated; isolate a single consenting target/test source. Second downstream task call remains uninstrumented pending ABI verification. Rust code and signatures not compiled/tested on Windows yet.

## v8 zero-control checkpoint

- [x] v8 receiver entry and first post-clamp trace hooks installed; zero control passed: five upstream zero substitutions, five receiver zeros and five post-clamp zeros, audible silence equivalent to stock zero.
- [ ] Repeat normal v8 arm with replacement 400 and short cleared trace. If post-clamp is 400 and sound still unchanged, inspect downstream consumers rather than guessing another cap. If not 400, diagnose delivery or cap. Confirm ordinary stock restoration before/after each run.

## v8 paired-control checkpoint

- [x] 400 received and passed second clamp on all three observed commands; listening negative.
- [ ] Inspect first downstream consumer 0xaf8d06b and second 0x8b2bb90 and their direct callees, prioritizing actual scalar transport, state lookup or conversion over async plumbing. Use volume-downstream-capture.ps1; no new native mutation. Third clamp, reread of upstream stock-limited state, later overwrite and signal limiter remain hypotheses. Need objective level measurement or a controlled quiet source before claiming effective amplification.

## v9 checkpoint

- [x] Third clamp located in concrete linear gain conversion; stock 200 and boosted 400 both produce 2.0.
- [ ] Build and verify scoped call hook, require gain conversion trace true, test ordinary stock 200 (approximately 1.995262) versus 400 probe (original 2.0, sent 4.0), listen and manually restore. If unchanged, investigate the gain command after 0x86b2acf rather than increasing amplitude.
- [ ] Only after audible/quantitative gain is confirmed, design general per-target native persistence and sync-safe behavior; verify stream route separately.

## v9 runtime checkpoint

- [x] Windows build and scoped conversion hook verified in supplied trace; three original 2.0 results replaced by 4.0.
- [ ] Audible comparison against normal UI 200 and stock restoration. No new patch until result is known.

## v10 checkpoint

- [x] v9 listening result negative despite verified scalar override.
- [ ] v10 command trace and half control: compare ordinary 200 against 350 token -> 0.5 (expected -12 dB relative to 2x if applied), and 400 -> 4.0. Check gain command values. If half audible and 4x not, prioritize downstream cap/limiter with a quiet stable source; if half not audible despite command trace, investigate nonapplication/overwrite. No larger amplification until resolved.

## v10 attenuation checkpoint

- [x] Windows runtime v10 gain command trace ready; attenuation test 350 -> 0.5 -> command 0.5 audible decrease, three modifications. First arm timeout was a no-op.
- [ ] Repeat normal arm in same build and check gain command 4.0; use a quiet source if practical and record subjective comparison. Investigate engine queue consumer, possible range restriction, clipping/limiter or overwrite. No increased gain amplitude or new patch.

## v11 checkpoint

- [x] Fourth clamp located in exact nested SetParticipantGain case; upper coefficient 2.0.
- [ ] Verify v11 locator/build and compare 200 vs bounded 400 token (gain command 4), restore stock manually. If no audible difference, inspect 0xfc827b0 and use an objective quiet-source comparison; no higher gain.

## v11 result

- [x] Windows build and localized fourth-cap patch reported ready.
- [x] Valid bounded 4x command test: subjective no increase.
- [ ] Verify live cap operand and actual post-clamp application; inspect downstream method and possible absent active object/overwrite. Prefer objective quiet-source level comparison to further blind patches.

## Current priority — data-plane investigation (supersedes older next-step entries)

1. Preserve existing v11 checkpoint and negative listening evidence.
2. In one read-only capture, verify live cap operand, inspect 0xfc827b0 and independent decoder/PCM/mixer/resampler/limiter anchors. Do not equate xrefs or SIMD math with participant DSP.
3. Choose bounded dynamic observation only after ABI/dataflow verification; establish actual participant association and whether native gain is applied/overwritten. Avoid logging on realtime audio threads or exporting audio/IDs.
4. Seek minimal isolated gain mechanism on stock control path; no new cap changes without evidence. Compare quiet-source 1x/2x/4x using local loopback levels, verify restoration and independent target.
5. Choose architecture, then persistence, sync, stream parity, API, tests and cross-build locators. No product completion claimed.

## Minimal v12 checkpoint

- [x] Live fourth cap 4.0 verified; downstream leaf and second caller located. Independent anchor results insufficient to prove PCM processing.
- [ ] Build separate minimal mode and require both hooks ready. Confirm ordinary 100/200 update events, compare 4x substitution at stock 200 with same source, observe selected replay/ordinary overwrite. No extra cap patches.
- [ ] If no audible increase despite direct update, check second multiplier/effective field consumers and controlled loopback RMS, not another speculative upstream patch. If success, simplify architecture and investigate persistent per-target identity/state.

## v13 checkpoint

- [x] v12 both call-site hooks working on build 2383; direct 4x setter inputs observed; subjective first increase, repeated tests confounded by timer/stock writes.
- [ ] Verify v13 build and repeated stock/boost A/B (199 -> 200 per mode switch). Compare consistent quiet source, inspect full journal and replay. No timers in minimal mode. If unclear, measure loopback RMS; if negative despite verified updates, inspect effective coefficient fields/consumers. No additional caps.

## Current milestone — audible boost demonstrated (v13)

- [x] Minimal v13 Windows build and hooks ready.
- [x] Stock -> boost A/B: developer explicitly heard louder sound, three 1.9953 -> 4.0 setter substitutions. No cap patches.
- [ ] Verify B -> A restoration, repeat and optionally quantify quiet-source loopback RMS; compare other participant unchanged. Do not require further clamp searches unless new evidence contradicts the working mechanism.
- [ ] Design stable participant/connection identity and lifecycle-safe mapping to the setter, including replay/reconnect/mute; no retained raw pointers as durable keys.
- [ ] Verify user vs stream routes, extended UI mapping and independent local state, sync/persistence semantics.
- [ ] Clean minimal native implementation with fail-closed locators, rollback/disable, tests, cross-build checks and appropriate SDK/WASM surface. Keep experimental branch checkpoint intact; no production completion claim.
