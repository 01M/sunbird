# Research history and negative results

This is a consolidated research notebook reconstructed from the project conversation through 2026-12-04. It is not a full transcript. Exact byte excerpts and directly reported numeric results are distinguished from earlier analytical notes. All Phoenix offsets refer to the investigated build, whose current SHA-256 is recorded in [BUILD_FINGERPRINT.md](BUILD_FINGERPRINT.md).

## Discovery

The objective is a native equivalent of Vencord VolumeBooster, not global Windows output amplification. User volume and stream volume must remain independent. The Rust Phoenix client does not use Vencord's JavaScript media store implementation.

Initial string searches identified two functions referencing both User Volume and Stream Volume: 0x32d32a0 and 0x4ae39ae. The first became the verified shared UI call-site anchor. A standalone user_volume search also found telemetry, UI dimensions and async metadata; these are not interchangeable with an audio setter.

The callback path 0xdb33cb0 -> 0x6d98d25 -> 0x6da7c1c was dynamically correlated with volume changes. The constructor label contains discord_desktop_voice::voice::user_volume::slider_for. An early observation run gave cumulative hits 0 (idle/menu open), 3, 18, 35, 47 after slider interactions. These are counts, not sample counts of PCM.

A generic native observation hook reports integer argument registers and only a short pointer preview. It did not expose the float at argument offset 0x10 in the 24-byte operation structure. Rather than guessing from unrelated pointer bytes, a later typed diagnostic hook read the confirmed float directly.

## Prototype iterations

| Iteration | Change | Result |
| --- | --- | --- |
| UI prototype | Call-site hooks for inverse wrapper and slider constructor, max 250 | Build/run and menu extension verified |
| UI extension | Limit 400 | User and stream UI extended; subjective boost not clearly audible |
| Diagnostics v2 | Forward and stream trace; bounded journal | cargo check passed in 6.44 s; both new locators failed at runtime |
| Diagnostics v3 | Restore missing forward NOP; source-label/target validation for stream; remove dedup, sequence counter and 256 entries | Forward and stream hooks installed; forward reached 794.3282 |
| Diagnostics v4 | Add typed user constructor trace | Both operation types preserve values above stock range; 57-event journal saved |

The initial forward signature missed a literal NOP between CALL and MOVDQA. The stream generic signature hit the 64-result cap. Even the longer constructor anchor matched three sites. Source-label and callee validation was necessary; one raw hit alone is not adequate ABI evidence.

Earlier inverse traces often showed only 100 -> 100 despite volume interaction. This cannot be attributed solely to deduplication: the read path may not run on every write/menu reopening or may use cached state. It is not proof of persistence or a clamp.

## Audio observations

Initial 200 vs 250 tests did not reveal a clear difference. A music bot sounded louder initially but the difference seemed to disappear when bass/louder content entered. Tests with other voice participants and stream audio at 400 also did not establish a clear above-stock improvement. These are informal listening reports. No calibrated input, recorded waveform or output RMS exists. A limiter, normalization, clamp and alternative gain route are hypotheses, not confirmed mechanisms.

The user did not want to install a virtual audio cable for these initial tests. Phone microphone measurement was unsuitable because of audio processing. Do not treat either as completed objective testing.

## Avoid repeating dead ends

- Shared 200 constants have unrelated references; global replacement is intentionally rejected.
- UI layout, telemetry names and string matches alone do not identify a volume setter.
- A generic Rust future poll state machine, task allocation, or refcount operation is not evidence of delivery to the voice engine.
- 0x10615fd6 was investigated and found to concern user_id and disabled, not the desired volume field.
- Raising the maximum again cannot answer the current downstream question.
- A successful cargo check does not validate signatures or native ABI at runtime.
- Absence of stream events during user-only interaction is expected and cannot establish a stream failure.

## Historical v4 reproducible checkpoint

Git fd9a439 includes all five Rust source changes. The v4 numeric trace demonstrates matching forward and operation arguments. The planned follow-up was completed: 0x32ae03b and 0xdc8018e were disassembled on the fingerprinted build. The subsequent calls were investigated in [TRANSPORT.md](TRANSPORT.md). See [historical roadmap](ROADMAP.md) and [binary evidence](BINARY_EVIDENCE.md).

## Native First reassessment (2026-12-06)

The hybrid proposal was frozen, not deleted. The [active plan](IMPLEMENTATION_PLAN.md) prefers native UI/state/audio, with evidence-driven fallback. See [plan checkpoints](PLAN_CHECKPOINTS.md), [native site crosswalk](NATIVE_SITE_CROSSWALK.md) and [native state trace](NATIVE_STATE_TRACE.md) for subsequent research. No new architecture decision is implied by this index.
