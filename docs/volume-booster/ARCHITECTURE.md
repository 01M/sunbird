# Architecture — historical investigation

**Current decision (2026-12-06):** [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) supersedes every product proposal below. Native-first A/B evaluation; hybrid is frozen fallback only. The observations below remain evidence, not an active implementation prescription.

## Goals

Extend native user/stream controls while keeping volume independent for every object, preserving stock behavior when disabled, avoiding global constant changes, and failing closed on incompatible binaries. Keep local amplification separate from account synchronization if the latter has a stock range restriction (not yet verified for Phoenix).

## Historical implementation (diagnostics v4)

- [Runtime](../../crates/runtime-desktop/src/volume_boost.rs): compile-time environment gate, runtime toggle, call-site detours for inverse conversion and slider construction.
- [Locators](../../crates/sigs/src/locate/volume_boost.rs): PE64 pattern matching, call-edge validation, source labels, original constants, unique filtered matches.
- Integration: runtime-desktop/src/lib.rs, runtime-desktop/src/js/native.rs, sigs/src/locate.rs.
- Stock limit 200; experimental limit 400. Forward math is not changed.
- Diagnostic detours record inverse input/output, forward input/output, and f32 at +0x10 in user/stream operation arguments. All observed values are passed through unchanged.
- 256-entry bounded mutex-protected journal, monotonic event IDs; enabling after disabling clears journal (not sequence counter). Repeated enabled calls return existing journal. No per-object identifiers or explicit reset yet.
- Core hook readiness and diagnostic hook readiness are distinct. If a diagnostic locator fails, the other hooks may still work. Partial installation of core hooks leaves the experiment disabled if readiness fails; no transactional unhook is implemented.

## Observed flow (v4 dynamic evidence and subsequent static analysis)

```text
UI slider -> forward conversion -> user/stream operation [measured]
  -> async execution -> setter A/B [static, clamp to 200]
    -> state update callback -> shared map update -> native map insertion [static]
      -> native per-key volume maps [bucket write static; commit/retention pending]
      -> distinct direct f32 getters [static]
      -> immediate 496-byte tasks -> shared nested operation [static, A/B]
      -> command-like object (tag 0x27, flag, f32) -> shared consumer [static]
      -> voice engine receiver / effective gain [unverified]
    -> deferred update -> user_volume_setting_updated telemetry [static]
    -> conditional B user consumer -> destination [unclassified]
```

The inverse call is a read/display path, not proof of persistence. A constructor is not the engine receiver. Numeric arguments are not measured PCM gain. See TRANSPORT.md for exact instructions and evidence distinctions.

## Architecture preference after Vencord re-review

Native state first, separate local override storage only if necessary. The two native getters exhibit distinct keyed maps and return the f32 directly with no upper clamp in the inspected code. The shared update helper now also prepares an insertion record with its input f32 unchanged, after stock default/equality checks. The insertion helper also copies the 16-byte value directly into the bucket in both update and insert branches. This establishes native read/write layout statically and strengthens the native-store-first preference; runtime writes above 200, subsequent commit behavior and persistence remain untested. Avoid direct bucket writes or global changes to the shared 200 constant.

Investigate the normal state mutation path and immediate audio command, then choose a scoped extension that preserves:

- independent user and stream keys; stock defaults and mute behavior;
- stock input range, snap-to-reference behavior and finite-value handling;
- local amplification above the stock cap, with stock-range synchronized values if Phoenix's sync contract requires this;
- protection of a boosted local value from incoming capped sync, where applicable, without blocking ordinary stock-range updates;
- correct reconnect, restart, disable/rollback and per-account behavior.

The alternative is a dedicated per-object local override layer if the native store cannot retain extended values safely. Do not implement both until the evidence justifies a design. The debounce path is correlated with volume telemetry, not established as settings sync; the conditional B consumer is still unclassified. Preserve both in early experiments. Keep the final gain-scale decision separate from the slider maximum (400 maps to 794.3282 at the recovered forward boundary).

## Limitations

No custom persistence, account sync handling, public SDK/WASM API or production compatibility tests. User and stream independence must be tested with multiple targets, menu reopening, reconnect and restart. The diagnostic journal cannot attribute adjacent records to an identity without a controlled test.

Before shipping, review the hook ABI, locator robustness across builds, logging overhead and failure/rollback semantics. Never log raw user IDs, private audio or authentication material.

## v5 source experiment

Commit fbee70c introduces the optional shared command-handoff probe; UI/store/stock clamp remain unchanged. The new volumeBoostProbe console control is idle by default, records tag 0x27 command floats while enabled, and can explicitly arm a one-shot 200 -> 400 internal-value substitution. This is not a permanent per-target booster; receiver semantics and any network effects remain unverified. A consumed probe is not evidence of audible gain. Duplicate stock commands can overwrite a one-shot result. Cancellation/disable cannot retract a command already sent. Use controlled single-target validation and explicitly restore stock volume. The first three signature anchors were confirmed on build 2383; generic epilogue must be validated in the resolved target. No v5 build or runtime test yet.

### v5 runtime installation checkpoint

The developer reports all four diagnostic readiness flags true, including `audio command probe: true (idle)`. Locator/hook installation has therefore been observed; command execution and actual amplification are not yet established. Keep the probe idle for the first stock-path trace.

## v6 bounded duplicate-command experiment

Code commit ecfd1de replaces the one-shot probe state with a mutex-protected idle/armed/burst/done state machine. Arming expires after 15 seconds if no eligible internal 200 command arrives. The first eligible command starts a fixed two-second window; at most 16 exact-200 tag-0x27 commands become 400. A different volume command terminates an active burst and passes through unchanged. Deadline/count are checked on command processing and status inspection; no background timer or thread. Cancel and disable stop further substitutions, but do not retract commands already handed off. Probe and trace locks are not held together by the detour. The verified locator, call-site ABI, stock state maps, inverse/forward math, and sync code are unchanged. Added two unit tests for limits, timeout and pass-through termination; not yet compiled or run. This remains a non-identity-scoped experiment for a controlled single-target session, not a production feature. Receiver/network semantics and acoustic gain are unresolved. Later stock commands after expiry can still supersede a boosted command.

### v6 runtime checkpoint

The developer observed three consecutive eligible substitutions, all 200 -> 400, and `done; modified 3; burst timeout`. No stock reset command was present in the reported trace. This validates the bounded burst at the observed handoff and eliminates the observed v5 duplicate-command confounder for this sample only. Actual audio gain, receiver processing, persistence and target identity remain unverified. No v6 unit-test run was reported.

## Strategy reset after v11

Retain v11 as a research checkpoint, not production architecture. Vencord desktop extends existing native state/API; web/Vesktop instead applies a local GainNode to each existing media stream. Phoenix's stock setters and multiple clamps make lifting the complete control plane costly. Evaluate (A) native range extension, (B) participant PCM gain before mixing, (C) hybrid stock state plus local per-participant extra gain. No decision yet; distinguish a final native setter from actual sample multiplication, and never apply global endpoint gain as a substitute for per-participant gain. Keep original <=200 behavior, mute, target independence and safe restoration. v11 probe is not identity-scoped or persistent and installed cap patches survive the runtime toggle. Avoid carrying all diagnostic hooks into production. UI scale above 200 must be bounded and intentionally designed, not extrapolated exponentially. Objective success: quiet repeatable source and fixed output, 2x -> 4x should increase RMS by about 6.02 dB in a linear unsaturated path, with no change to other participants. No raw third-party audio collection by default.

## v12 minimal experiment

Compile with both SUNBIRD_VOLUME_BOOST_TEST=1 and SUNBIRD_VOLUME_BOOST_MINIMAL=1. Startup returns after installing only scoped update/replay calls to verified scalar leaf; all four native clamps and stock UI untouched. Test ordinary near-2 stock maximum (1.99..2.0), explicitly substitute 4.0 or 0.5/0 for first selected context within bounded existing state machine. Context equality is transient address comparison, not stable identity or production isolation. Replay is observed only, never overridden. No raw pointers, IDs or audio exported. No extra scalar memory reads; leaf static stores known, second factor and PCM remain unverified. Cancel/expiry does not restore already-applied state. Restore via normal slider. This is diagnostic only; not a new public API or final design.

## v13 minimal persistent test mode

Explicit stock/boost/half/zero modes replace the bounded v12 state machine in minimal mode only. No timer or command limit. First eligible near-maximum explicit update selects transient context address; only matching context's later 1.99..2.0 updates are overridden. Stock mode retains selection for A/B; cancel clears selection and returns stock. All lower values, invalid inputs, other contexts and the second caller pass through. Clear only clears journal. Mode changes do not themselves call native code or restore already written gain: trigger normal 199 -> 200 update. No extra memory reads, no direct console invocation of native setter. Address equality is not a stable participant identity; use one controlled target and cancel/restore before disconnect/reconnect, no unattended use. v11 timed probes unchanged. No production persistence or PCM proof.

## v13 architecture decision after positive A/B

Prefer the minimal downstream participant-gain mechanism as the working research baseline over v11's upstream range extension. The four stock caps remain intact. This is a decision about the amplification boundary, not the final storage/UI design. The existing minimal mode is diagnostic only: transient context address matching, exact near-max substitution, no stable identity or reconnect handling. Next establish safe identity association and replay/lifetime semantics before permanent per-target override state. Use native UI/stock state where practical; separately decide how to represent extended gain locally without exporting unsupported synced values. Do not preserve old upstream detours merely because they were useful in research. Retain historical code for reproducibility until a clean implementation is validated.

## Superseded product architecture proposal, post-v13

See [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md). Use a hybrid native stock control and local above-stock override if verified feasible. Unlike the prior native-map-extension preference, retain stock [0,200] native state and synchronization by default; separate local extra gain only for above-stock values, keyed by stable account/target semantics. This is a proposal, not implementation. Key challenge is forcing a legitimate native gain reapplication when two extended UI positions map to the same stock ceiling; prove a supported update route before building UI. Maintain mute/deafen precedence and safe restore. Never keep raw native pointers as persistent target keys or invoke the leaf from arbitrary thread. Both explicit and second/replay call sites must be understood before persistent gain. Keep core runtime policy and minimal typed plugin handle separate; see plan for acceptance gates.
