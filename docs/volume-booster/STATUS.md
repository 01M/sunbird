# VolumeBooster status

Updated 2026-12-06. Research baseline: 2d890f5; upstream main 30b2793 integrated at eb1c7b9 (post-merge stock build and targeted tests verified at ef39975).
Last accepted task: [VB-N26-03](TASK.md) (reviewed 472c0a6, not independently rerun). Next: pending stock getter A/B test when prerequisites are available, based on the [independent review](INDEPENDENT_REVIEW_2026-12-06.md).
Windows x86-64 only. Native First; no production architecture selected.

## Baseline

- Reference Phoenix 2498 SHA-256:
  `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`.
  Recheck on-disk executable before native work; installed host version is not
  an executable fingerprint.
- Latest offline baseline: ef39975 (upstream 30b2793 integrated), stock locked GNU dev-fast,
  18 targeted tests passed and loader/injector built in `target-volume-lab`.
  Artifact and scanner hashes are recorded in [VB-N26-03](TASK.md). Previous baseline: ad00d3e (11 tests).
  The on-disk Phoenix 2498 hash matched when the executable was supplied
  explicitly. See [VB-W01 handoff](https://github.com/01M/sunbird/blob/be5b2e3f7304434726e4a2d28d1ea1441537aeb4/docs/volume-booster/TASK.md) for commands and scope.
- Last verified diagnostic build: 013221b (Sunbird 0.6.9), locked GNU dev-fast,
  11 targeted tests passed and loader/injector built. Observer live trial
  complete. The nested WASM lockfile is historical. Regenerate with Cargo
  only if that completed probe is needed.
- Preserve existing target directories and binaries. No active experimental
  amplification is authorized; local process state must be verified, not assumed.

## Product evidence

| Capability | Evidence level and remaining work |
| --- | --- |
| Voice gain beyond stock | LIVE: subjective 2383 A/B/A; no objective PCM measurement or complete 2498 gain/lifecycle validation. |
| Participant isolation and mute | LIVE: scoped 2498 setter/mute trials; end-to-end replay, reconnect and account ownership unresolved. |
| Native UI/state | STATIC + LIVE: native getter, two raw readbacks, writer family and deferred getter linkage; extended native UI, actual persistence and merge unproven. |
| Outgoing settings | LIVE: stock PATCH settings-proto/1 HTTP 200; four response shapes, two pre-verdict outbound shapes; field 16 and both maps. Not complete export coverage. |
| Incoming settings | LIVE: USER_SETTINGS_PROTO_UPDATE appears in native observer callbacks despite missing public registry entry. Callback fan-out not unique events. STATIC: filters and task scheduling, no merge site. AUDIO_SETTINGS_UPDATE coverage unknown. |
| Containment | TESTED (synthetic): Rust final-body model and recording sink matched 7 positive and 6 rejected outgoing fixture groups. The Node oracle also passed 16 incoming decision cases with assumed facts. Native containment remains unverified. |
| Restart/persistence | UNVERIFIED for extended native state. Stock restart retention operator-reported, not a controlled local-vs-server test. |
| Stream boost / production locators / release | UNVERIFIED. No upstream submission authorized. |

## Gates and next work

N0 frozen. N1 sufficient for N2 research but not closed. N2.5 unresolved.
N2.6 offline Rust final-body decision accepted at 1ada4d1 after source
review ([handoff](https://github.com/01M/sunbird/blob/1ada4d17c9a53febecef96f4b8a10401c06506be/docs/volume-booster/TASK.md)). The earlier Node run reported 29/29 cases.
VB-N26-02 accepted at 80c7810 after source review ([handoff](https://github.com/01M/sunbird/blob/80c7810b77b4a6fd7d2f7d57f0e92ca23389ea12/docs/volume-booster/TASK.md)). Codex-reported 6/6 ownership and 18/18 route-origin tests, ordinary Clippy passed, strict Clippy blocked by two baseline locator warnings. Not independently rerun. No production transport changes. The Rust-owned adapter is feasible only in its synthetic subset; native cleanup and full export coverage remain unproven. VB-N25-01 accepted at c15ec5c: reported bounded resolver decode confirms conditional shared context for named getter and deferred readback, not account/session ownership or live map publication. No independent rerun. Stock online restart protocol cannot discriminate local persistence from server reload; defer as redundant to operator-reported stock retention. VB-N26-03 verified ef39975 with 18 targeted stock tests and a locked offline GNU dev-fast loader/injector build after the approved locked fetch. Current sigscan on fingerprinted Phoenix 2498 parsed 93 events and 80 handlers, with READY and MESSAGE_CREATE present and both incoming settings events absent. Send and poll resolved statically. Ordinary WASM interception lacks the entries required for both incoming events. Live response rewrite, native merge and complete export protection remain unverified (see [handoff](TASK.md)). Capability census closed. Getter A/B script revision 4 adds manual original-value restoration and readback verification; source-reviewed only, requires local validation and consenting participants before execution. No new Codex assignment.
N3 blocked on native evidence, complete containment and rollback. N4/N5 not
started. VB-W01 accepted after source review of be5b2e3; operator/Codex-reported Windows checks, not independently rerun. The lab target marker identifies intended stock build directory, not individual DLL provenance; explicitly specify reference executable for future native work. Further wrapper migration and CI automation deferred until concrete repeatable needs.

Closed experiments: current registry/transport capability census, cache census, route/response/outbound shape and route
stack, Rust metadata, incoming names and bounded static name-based series.
No new dump or live trial without an explicit decision-changing question.
No separate preference store, coordinator or recovery implementation.

## Evidence pointers

[Site crosswalk](NATIVE_SITE_CROSSWALK.md) · [Native state trace](NATIVE_STATE_TRACE.md)
· [Test history](TEST_RESULTS.md) · [Fingerprints](BUILD_FINGERPRINT.md)
· [References](REFERENCES.md). Open only the relevant section.

The workflow reset rechecked four available report/console pairs with Python
(see TEST_RESULTS.md). This verifies report transcription and instruction counts,
not native execution or semantic interpretation. Other historical checks
retain their original provenance; do not promote them to independently verified
without the actual evidence.
