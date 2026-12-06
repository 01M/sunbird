# Reference implementation and upstream requirements

## Vencord VolumeBooster

Source reviewed 2026-12-04: [src/plugins/volumeBooster/index.ts](https://github.com/Vendicated/Vencord/blob/main/src/plugins/volumeBooster/index.ts), observed Git blob 0592fca5b26c7bc48f8e3ac1291b9732cde24ba3. This is a behavioral reference, not copied implementation code.

- Configurable multiplier 1 to 5, step 0.5, default 2.
- Extends user and stream slider maxima (embedded desktop stock maximum 200).
- Web/Vesktop-specific path removes rounding, creates a Web Audio gain node and uses the media volume divided by 100 (zero when muted).
- Outgoing Audio Context Settings sync values are capped at 200.
- Incoming synchronized values should not overwrite local volume above 200.

The native Rust Phoenix client has a different audio pipeline. Do not assume the same internal gain representation or synchronization mechanism. A slider maximum of 400 is currently a UI experiment, not evidence that the final gain is exactly 4x or 8x. At the observed forward conversion boundary it maps to 794.3282. A product decision about mapping the above-stock UI scale should follow engine measurements.

### Re-review after native clamp discovery

The same source blob (0592fca5b26c7bc48f8e3ac1291b9732cde24ba3) was fetched again. The five patch groups distinguish three responsibilities:

1. Two slider patches multiply the existing maximum by the setting. The user label patch sets the maximum to 200 times the multiplier; the other retains the higher maximum captured by its pattern. The multiplier is a UI ceiling, not a measured physical gain.
2. Only on non-Discord-Desktop builds, the web/Vesktop patch group replaces a rounding expression, ensures audio updates for video, mutes the original audio element, and routes the existing MediaStream source through a Web Audio GainNode. Gain is zero when muted, otherwise media volume divided by 100. It also retains output device selection via setSinkId where supported. The desktop path has no explicit native gain-node or native-engine patch in this file. This suggests reliance on the existing desktop audio path, not proof of its full native range.
3. Three outgoing AudioContextSettingsMigrated replacements cap synchronized values at 200. The incoming MediaEngineStore replacement protects an already-local value above 200 from being overwritten by the synchronized value and uses that local value for setLocalVolume. The plugin does not implement a separate per-user persistent volume store in this source. Persistence across restart is not established by this file alone.

### Comparison with Phoenix after the eleventh downstream inspection

| Concern | Vencord | Phoenix experiment |
| --- | --- | --- |
| Slider maximum | Configurable multiplier | Fixed 400 in v4 |
| Volume coordinate | Uses existing media volume; Web Audio divides by 100 | Nonlinear forward/inverse conversion recovered |
| Native setter clamp | No explicit desktop clamp patch in this file | Both inspected A/B branches clamp to 200 |
| Local state | Existing MediaEngineStore | Separate native keyed f32 maps identified statically |
| Read path | Existing local volume | Getters return stored f32 unchanged, or 100/18 default |
| Local engine | Existing native desktop path or web gain node | Immediate tasks traced; engine boundary unconfirmed |
| Outgoing settings sync | Capped at 200 | Unknown |
| Incoming settings sync | Protect boosted local values | Unknown |
| Persistence | No independent store in reviewed plugin | Unverified |

Prefer testing extension of Phoenix's existing volume state, with narrowly scoped local and sync handling if needed, over prematurely duplicating its storage. This is a research/design preference, not an implemented decision: native write semantics, engine acceptance, telemetry handling, persistence and incoming/outgoing synchronization need proof first. Keep stock behavior below 200 and preserve existing default/mute/snap semantics. Separate storage remains a fallback if native-state reuse is not viable. Do not assume a Phoenix slider coordinate of 400 means the same gain as Vencord 400.

## Sunbird

Pinned upstream [AGENTS.md](https://github.com/sunbird-tools/sunbird/blob/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/AGENTS.md) was re-read. It requires Rust-backed plugin APIs, native locators under crates/sigs, no hardcoded build-address fallback, real device validation, no private credential or chat captures, and no committed build output. Follow its style (edition 2024, three-space Rust indentation, nightly rustfmt for touched files only, explicit SAFETY invariants and targeted lints). Current experimental source has not yet been cleaned up for upstream style/lints.

Relevant entry points:
- [Desktop native DevTools](https://github.com/sunbird-tools/sunbird/blob/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/runtime-desktop/src/js/native.rs): console-only inspection and observation functions.
- [Plugin API declaration](https://github.com/sunbird-tools/sunbird/blob/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/runtime/phoenix.d.ts) and [WIT package](https://github.com/sunbird-tools/sunbird/tree/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/wit): future typed API integration.
- [Locator crate](https://github.com/sunbird-tools/sunbird/tree/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/sigs) and [sigscan](https://github.com/sunbird-tools/sunbird/tree/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/sigscan): locator validation.
- [PR #239](https://github.com/sunbird-tools/sunbird/pull/239) was reviewed during earlier reconnaissance as a notification/UI sound-volume proposal; it was not established as a per-user voice gain API. Its current status is not asserted here.

No public volume booster API has been established for the pinned baseline. The prototype exposes a trusted developer-console-only toggle, not plugin capability. Recheck upstream before designing any new public interface or opening a PR.

## 2026-12-05 verification

Current upstream 49ae9ed (0.6.9), Vencord blob remains 0592fca5b26c7bc48f8e3ac1291b9732cde24ba3. Reviewed current AGENTS.md, phoenix.d.ts, wit/{tweaks,settings,worlds,types}.wit, runtime-desktop/{holds,stream,located}.rs and bundled silent-typing Rust plugin. No per-participant gain API found in reviewed interfaces. Existing held-resource semantics and Rust SDK settings support a thin bundled plugin; configurable gain may need a typed parameterized host extension, not unrestricted memory access. GitHub issue search `volume` returned zero issues and six PRs, only #239 related to audio settings (UI sound volume, not participant gain). Gerrit review search inaccessible; absence of parallel work there not established. Official Discord Social SDK Call::SetParticipantVolume documents local user volume [0,200] and distinct mute; this supports respecting stock control contracts, not identity of Phoenix's internal implementation: https://discord.com/developers/docs/slayer-sdk/classdiscordpp_1_1Call.html . New upstream Gerrit flow in https://github.com/sunbird-tools/sunbird/blob/49ae9edb09bff405b89509868435262427cac837/AGENTS.md . Vencord GPL source is behavioral reference only; implement independently under Sunbird's EUPL-1.2, no copied code.

## Additional prior art found 2026-12-05

See [UPSTREAM_AND_PRIOR_ART.md](UPSTREAM_AND_PRIOR_ART.md). Sunbird #130 contains macOS ARM64 200->500 ceiling patch, closed unmerged; maintainer explicitly requests focused opt-in structural locators and live checks. PhoeCord has a merged Windows clamp/slider implementation and Vencord-derived synchronization plugin, but task 2.5.1 still lists live in-call validation pending as of December 4. The latter is a behavioral comparison only, not a source to copy. No evidence that it reaches our validated final participant setter. No independent live success or current private development claim.

## Native First protocol checkpoint (2026-12-06)

Vencord's desktop plugin does not contain a separate per-target persistence mechanism. The operator reports above-stock retention across restart; that observation is consistent with native local state but does not locate its persistence file. PhoeCord's pinned a32930c implementation uses separate KV for boosted entries; this is a reference alternative, not a requirement for our design.

Community reverse-engineered [PreloadedUserSettings.proto](https://github.com/discord-userdoccers/discord-protos/blob/9b656e10bd067c5db9441e4bea56e6c497f4b413/discord_protos/discord_users/v1/PreloadedUserSettings.proto) (blob c947bb48f4887bfcbcf5b61e371797ee220414da): audio_context_settings field 16, fixed64-keyed user map 1 and stream map 2, volume field 2 float32, muted field 1, modified_at field 3 fixed64 and soundboard_muted field 4. [Community protocol documentation](https://docs.discord.foundation/resources/user-settings-proto) is not an official API guarantee. The observed live PATCH settings-proto/1 responses contained both maps and explicit volume fields. A separate [audio settings route](https://docs.discord.foundation/resources/user-settings) and event are documented but not confirmed active by our trial. See [NATIVE_STATE_TRACE.md](NATIVE_STATE_TRACE.md) for exact evidence and unknowns. Schema verification does not identify native units, outgoing payloads, local storage or incoming merge.

## External reference index

The broader public-source survey, including independent Rust/GPUI and Rust/egui clients and Rust binary recognition tools, is maintained in [REFERENCES.md](REFERENCES.md). It does not replace the pinned Vencord/PhoeCord behavioral review or change the Native First plan.
