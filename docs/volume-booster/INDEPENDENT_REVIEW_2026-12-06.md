# Independent engineering review, 2026-12-06

Review baseline: [eb1c7b9](https://github.com/01M/sunbird/commit/eb1c7b948bb84552164c704bee0adc959c598312), upstream [30b2793](https://github.com/sunbird-tools/sunbird/commit/30b27939f4aab9771e08d03d8896c8a403e15c36). Fresh-context ChatGPT review requested by the operator. This is a dated assessment and proposed execution order, not an accepted implementation task. [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md), [STATUS.md](STATUS.md) and [TASK.md](TASK.md) remain authoritative. N3 remains blocked.

## Verdict

The research has established the feasibility of per-participant amplification, but the project has spent too long in exploratory mode. Convert the evidence into a compact, safe product by resolving specific decision-changing blockers rather than accumulating additional static reports. Retain Native First, preserve research history, and do not weaken safety gates.

At the reviewed revision, the [comparison with upstream](https://github.com/01M/sunbird/compare/30b27939f4aab9771e08d03d8896c8a403e15c36...eb1c7b948bb84552164c704bee0adc959c598312) reported 116 changed files, 18,104 additions and 5 deletions; upstream lag was zero at the merge. These are research-branch statistics, not intended release scope. Phoenix reference is Windows x64 build 2498. The post-merge build has not yet been verified.

## Assessment

| Area | Assessment |
| --- | --- |
| Native reverse engineering | Strong: multiple caps, nonlinear curve, native maps, getter/setter families and actual audio application path investigated. |
| Amplification | Subjective A/B/A demonstrated on 2383; not objective PCM evidence or full 2498 end-to-end proof. |
| Participant isolation | Good scoped setter and mute evidence on 2498; account/session ownership, replay and lifecycle unresolved. |
| Synchronization | Deep but incomplete: stock route and envelope observed, synthetic containment and ownership models tested; real complete containment and incoming reconciliation unproven. |
| Documentation | Detailed, sometimes excessive. |
| Architecture | Native First is the preferred direction, not yet a selected production A/B implementation. |
| Product readiness | Low: no released plugin, native extended state, lifecycle or final integration established. |
| Development efficiency | Improve by assigning only decision-changing tasks and avoiding repeated research. |

## Lessons

- Five frozen fallback modules total 1,552 lines: volume_coordinator.rs (446), volume_transaction.rs (340), volume_storage.rs (299), volume_preferences.rs (249), volume_policy.rs (218). Their necessity was never demonstrated. Keep as research reserve; do not promote them.
- Static analysis has reached diminishing returns. We do not need to reconstruct all Phoenix internals, only establish reliable intervention points and contracts.
- volume_boost.rs (917 lines in the comparison) mixes generations of diagnostic mechanisms. Preserve it as a laboratory tool, not a release implementation. A final focused branch from current upstream should include only validated components.
- Physical storage location is not itself a product requirement if native value retention, account isolation, safe restoration and sync behavior are convincingly established. Unknown persistence provenance still matters when assessing those guarantees.

## Current upstream opportunities and risks

### FakeNitro

SOURCE: [plugins/fakenitro/src/lib.rs at review baseline](https://github.com/01M/sunbird/blob/eb1c7b948bb84552164c704bee0adc959c598312/plugins/fakenitro/src/lib.rs#L1688-L1758) contains restoration of local theme settings in incoming settings-proto/1 GET/PATCH responses, USER_SETTINGS_PROTO_UPDATE and initial READY. Registration is visible around lines 1786–1849 and handlers around 1948–1997. This is useful precedent for the same category of settings synchronization, not proof that volume restoration works or that the event is available on 2498. Some registration errors are discarded with .ok(). Ordinary request interception is not a fail-closed final-export guard; review precedence, deferred paths, failure behavior and actual coverage. No new runtime or network test was performed during this review.

Prefer a bounded source review of this infrastructure before returning to more native disassembly. Identify which existing interfaces could genuinely reduce the required native work. Do not copy theme behavior blindly, assume account ownership from cached state, or treat a theme cache as evidence that volume needs its own store.

### Safe Mode

SOURCE: [runtime-desktop/src/lib.rs:420–424](https://github.com/01M/sunbird/blob/eb1c7b948bb84552164c704bee0adc959c598312/crates/runtime-desktop/src/lib.rs#L420-L424) installs experimental volume hooks during native preparation, whereas [start():501–512](https://github.com/01M/sunbird/blob/eb1c7b948bb84552164c704bee0adc959c598312/crates/runtime-desktop/src/lib.rs#L501-L512) calls safe_mode::begin later. The new Safe Mode disables plugins for that start, but cannot be assumed to disable earlier experimental native patches. This is a source-derived risk, not a live failure report. Final opt-in/disable/Safe Mode behavior must be tested, including absence of unwanted native changes and safe handling of previously extended state. Evaluate existing Held/tweaks lifecycle conventions where appropriate.

## Target architecture (proposal)

Native slider with extended range -> native per-target state -> native audio path (or narrowly justified scoped downstream gain) -> local output.

At the synchronization boundary, protect outgoing stock-range values and prevent unintended incoming reset of local amplification while preserving other settings, native semantics and explicit user changes. Prefer native state and storage. No independent coordinator or preference database unless a specific observed native failure warrants it. This is a target design, not an implemented dataflow. Keep A/B evaluation and all existing N1/N2/N3 gates.

Indicative review estimates (subjective, not measured completion or additive progress): amplification understanding 90%; identity/isolation 70%; native UI/state 55%; synchronization/retention 40%; lifecycle/restore 25%; SDK/plugin integration 10%; upstream PR preparation 5%. These are maturity impressions at this date, not acceptance metrics.

## Proposed next sequence

1. Verify the current post-merge base once, using the existing stock lab workflow, targeted tests, loader/injector provenance and the reference executable fingerprint. No rebuild of all historic variants. Can be done solo.
2. Review FakeNitro and current Sunbird transport/gateway registration, response and rewrite contracts through GitHub first. Identify precise reusable capabilities and remaining blockers; do not assign Codex merely to repeat source review. This is the preferred immediate planning investigation and may proceed before a local build if it needs no runtime.
3. Finish the stock-only native getter A/B test with two consenting participants: initial A50/B200, change only A to 200, then only B to 50. Current scripts/volume-command-read-2498.ps1 revision 3 lacks a final original-value restoration step; correct the procedure before execution, including restoration on failure where possible. This test establishes UI/readback independence only, not ownership across accounts, storage provenance, or above-stock behavior.
4. Close concrete containment, incoming reconciliation, account/session and rollback blockers using existing evidence and fixtures. Verify the actual runtime boundary and failure handling, not another speculative model. N3 remains blocked until its prerequisites are met.
5. Minimal voice-only Native First prototype: bounded extension, native slider, actual gain and independent participants, quiet controlled source. No connected above-stock write before containment, rollback and ownership prerequisites; no simultaneous competing architectures.
6. Verify full user behavior: mute/deafen, reconnect, restart, retention, disable/uninstall, Safe Mode, account isolation. Streams are a separate parity gate; defer or label unsupported rather than claiming parity.
7. Clean focused upstream implementation from current main: structural locators, minimal runtime, thin typed Rust/WASM integration if suitable, tests, actual Windows validation and review preparation. Submission requires separate approval. No historic experimental branch as PR payload.

## Explicit non-goals

No broad recursive static analysis, speculative storage/coordinator development, copied GPL source from Vencord or PhoeCord, simultaneous multi-platform support, unnecessary new notebooks, or Codex usage for work that can be performed through the planning chat. Do not send account-mutating test requests, inject synthetic account frames, capture private account data or audio, or deliberately export extended values.

## Review limitations

The review compared the actual GitHub diff and inspected key sources, active documentation and relevant previous conversation context. It did not independently audit every added line, run Phoenix, rerun historic Windows experiments or validate the merged binary. No implementation change or new live experiment is claimed. This dated snapshot preserves recommendations for future contexts; use STATUS and TASK to determine current evidence and authorized work.
