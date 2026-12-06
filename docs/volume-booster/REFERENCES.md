# External research references

Curated 2026-12-06. Read [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) first:
external research informs experiments but does not override Native First or
authorize a new test. For our actual evidence see [NATIVE_STATE_TRACE.md](NATIVE_STATE_TRACE.md)
and [TEST_RESULTS.md](TEST_RESULTS.md). For previously analyzed plugin behavior
and contribution rules see [REFERENCE_IMPLEMENTATION.md](REFERENCE_IMPLEMENTATION.md)
and [UPSTREAM_AND_PRIOR_ART.md](UPSTREAM_AND_PRIOR_ART.md).

Evidence labels: **source-reviewed** = relevant implementation inspected;
**documented** = relevant documentation reviewed; **candidate** = repository
or description located, not validated on Phoenix. Pinned links identify the
revision inspected or inventoried, not a promise of compatibility. Web
documentation is a dated observation, not an immutable snapshot. No external
tools were installed or executed in this survey. No third-party source is
vendored or added as a build dependency.

## 1. Direct Discord and Phoenix references

| Source | Evidence / applicability | Limitation |
| --- | --- | --- |
| [Sunbird upstream](https://github.com/sunbird-tools/sunbird/tree/cf53563922538caeeefd11da2dbd369544777afb) | Source-reviewed in previous upstream audit. Native locators, transport, hook library, typed plugin interfaces and integration rules. Current fork source must be inspected for actual implementation. | Pinned historical baseline, not latest upstream. |
| [Discord Protos](https://github.com/discord-userdoccers/discord-protos/blob/9b656e10bd067c5db9441e4bea56e6c497f4b413/discord_protos/discord_users/v1/PreloadedUserSettings.proto) | Source-reviewed; schema blob c947bb48f4887bfcbcf5b61e371797ee220414da. Audio settings field 16; user/stream maps; fixed32 float volume. Our passive response probe confirms compatible live field shape. | Community extraction; not a native memory layout or proof of outgoing payload. |
| [Discord Userdoccers: settings proto](https://docs.discord.foundation/resources/user-settings-proto) and [user settings](https://docs.discord.foundation/resources/user-settings) | Documented; settings-proto/1, base64 envelope, documented volume bounds and version checks. Entire changed top-level field must be provided according to community docs; omitted subfields can reset. | Not official API contract. Alternate audio-settings route not established in our trial. No synthetic live PATCHes. |
| [Vencord VolumeBooster](https://github.com/Vendicated/Vencord/blob/main/src/plugins/volumeBooster/index.ts) | Source-reviewed earlier, blob 0592fca5b26c7bc48f8e3ac1291b9732cde24ba3; verify blob if moving link changes. Behavioral reference for extended slider, outbound cap and protection against incoming capped values. | GPL behavioral comparison only; JS implementation does not prove Rust internals. |
| [PhoeCord](https://github.com/Nanda070/phoecord/tree/a32930c1089e3000c601433c7a49d944616ffc42) | Source-reviewed earlier: [native hooks](https://github.com/Nanda070/phoecord/blob/a32930c1089e3000c601433c7a49d944616ffc42/crates/phoecord-loader/src/hooks/volume.rs), [sync plugin](https://github.com/Nanda070/phoecord/blob/a32930c1089e3000c601433c7a49d944616ffc42/crates/phoecord-plugins/src/volume_booster.rs). Independent patch and KV-based synchronization reference. | Live acoustic verification not established in pinned audit. Separate storage is not our active strategy. No GPL code reuse. |
| [Discord Social SDK Call](https://discord.com/developers/docs/slayer-sdk/classdiscordpp_1_1Call.html) | Official documented local participant volume and mute contract; distinct controls. | SDK is not Phoenix's internal API or gain conversion implementation. |

## 2. New comparative Rust clients — source reviewed

These are independent unofficial clients, not the source of Discord's
official native Phoenix. Do not execute or sign into them for this research.
Their code can inform synthetic test design, not prove Phoenix internals.

### RoxasYTB/project-phoenix

Pinned [c4b51092](https://github.com/RoxasYTB/project-phoenix/tree/c4b51092db43628fef4fc98840a0721ed0723ace).
Rust/GPUI reimplementation. Relevant inspected files:

- [REST settings](https://github.com/RoxasYTB/project-phoenix/blob/c4b51092db43628fef4fc98840a0721ed0723ace/crates/phoenix-api/src/rest/settings.rs):
  Prost message decoding and base64; ProtoWriter queues edits, serializes
  access using an async mutex, reads raw current settings, computes a
  top-level delta, skips empty deltas and decodes the response. See
  edit_settings_proto and flush_settings_proto (lines 654–685). This
  demonstrates one independent implementation of a settings write pipeline,
  not how official Phoenix performs it. No API invocation performed.
- [Audio mixer](https://github.com/RoxasYTB/project-phoenix/blob/c4b51092db43628fef4fc98840a0721ed0723ace/crates/phoenix-voice/src/audio/mixer.rs):
  per-track gain and output clamp, tests for one-speaker scaling, voice/stream
  independence, mute, stream ceiling and deafening. Useful N4 test scenarios.
  Its numeric scale and synthetic stream key convention are not ours.
- Neither file establishes native official Phoenix's serializer library,
  compiled layout, durable storage, or above-stock behavior.

### r0sc/Rustcord

Pinned [fce91eb2](https://github.com/r0sc/Rustcord/tree/fce91eb2e7474123ab081f32a79098b640675bff).
Rust/egui client. Relevant inspected files:

- [VolumeBooster](https://github.com/r0sc/Rustcord/blob/fce91eb2e7474123ab081f32a79098b640675bff/src/plugins/voice.rs):
  local per-user 0–400 percent setting, plugin-specific TOML storage,
  normal mixer gain/mute respected when disabled or silent. Its boost
  gain path is linear; do not transplant its scale to Phoenix.
- [Built-in levels](https://github.com/r0sc/Rustcord/blob/fce91eb2e7474123ab081f32a79098b640675bff/src/voice/levels.rs):
  independent voice/stream values and mute, default-entry removal, bounded
  entries, local device-wide storage across accounts. Explicitly states
  synchronized audio settings are not implemented. This is a useful
  negative comparator for our Native First/account-ownership requirements.
- [Settings protobuf](https://github.com/r0sc/Rustcord/blob/fce91eb2e7474123ab081f32a79098b640675bff/src/api/settings_proto.rs):
  independent wire-format parser without a protobuf crate. Useful for
  offline fixture comparison; not evidence of official client sync.

Both repositories are valuable comparative sources. Do not adopt a separate
settings writer, local store, or proxy simply because it appears in them.

## 3. Rust binary recognition and offline analysis

| Source (pinned inventory) | Why it matters | Status / limits |
| --- | --- | --- |
| [Microsoft RIFT](https://github.com/microsoft/RIFT/blob/a72edfe13b0f22331ae4f066eaed815d60a4e4a5/readme.md) | Compiler/crate metadata extraction and toolchain-specific library signatures (FLIRT and Ghidra Function ID). Potential discriminator between generic library code and app logic. | Documented at exact revision; experimental Ghidra generation not validated on a real toolchain per README. Author requires an isolated VM. Test on self-built synthetic PE first. No install or run approved by this index. |
| [Ghidra](https://github.com/NationalSecurityAgency/ghidra/tree/2cd632d165458b778557647ad81bd0b3ac93b68e) | Mature disassembly, function boundaries and decompiler; potential cross-check of sigscan output. | Candidate; no Phoenix import or analysis executed. |
| [GhidRust](https://github.com/DMaroo/GhidRust/tree/e24fdf08e0db8ecedb9427b94b8248f69b9d4a2c) | Rust-specific function recognition and decompiler assistance. | Documented; README notes Ghidra's Rust identification has surpassed the plugin. Secondary, not default tooling. |
| [cargo-auditable](https://github.com/rust-secure-code/cargo-auditable/tree/74ae287406c16070a2410bd0b9791cd515ca9e16) | Explains opt-in dependency metadata embedded in Rust binaries. | Candidate. Absence of such metadata would not rule out a dependency. |
| [REA Rust](https://github.com/nanashili/rea-rust/tree/0fb566c88620004af8a4c6f63ccfb56fe7f39962) | Local CLI/MCP binary-analysis workflow and Ghidra worker. | Candidate only; no tool installation, audit, access grant or Phoenix test. Evaluate source and permissions separately if needed. |
| [Hashbrown](https://github.com/rust-lang/hashbrown/tree/f5c588ae047169f30474a541668cc1a57cab2650) | SwissTable implementation reference for control-byte search, bucket iteration and allocation behavior. | Candidate; resemblance to our map is not proof of crate/version or ABI. |

Keep existing sigscan as the primary tool for the current gate. A new RE tool
must answer a specific unresolved question. Any RIFT/Ghidra exercise should
begin with owned synthetic binaries in an isolated offline environment and
record toolchain/optimization details; avoid uploading proprietary binaries,
private captures or data to analysis services.

## 4. Specifications and codec references

| Source | Application / boundary |
| --- | --- |
| [Protobuf wire encoding](https://protobuf.dev/programming-guides/encoding/) and [unknown fields](https://protobuf.dev/programming-guides/editions/#unknowns) | Official encoding reference: map entries, fixed32 floats, tags, field presence and unknown-field preservation. A valid decoder/encoder is not necessarily byte-identical after re-encoding. |
| [Prost](https://github.com/tokio-rs/prost/tree/894f4a7f9c41f1afb8455fb6e521c067815f608d) | Candidate for offline controlled codegen experiments. The independent GPUI client uses it; official Phoenix's choice is unknown. |
| [prost-reflect DynamicMessage](https://docs.rs/prost-reflect/latest/prost_reflect/struct.DynamicMessage.html) | Documented preservation of unknown fields across decoding/re-encoding; useful synthetic codec comparator. Not a byte-preservation guarantee or dependency decision. |
| [Rust type layout](https://doc.rust-lang.org/reference/type-layout.html) | Official limits of layout guarantees; do not assume repr(Rust) or tuple field offsets across builds. |
| [Rust await expressions](https://doc.rust-lang.org/reference/expressions/await-expr.html), [Rust Book async traits](https://doc.rust-lang.org/stable/book/ch17-05-traits-for-async.html) | Future/poll and suspension semantics; why synchronous stacks can omit the original producer. |
| [Microsoft x64 exception handling](https://learn.microsoft.com/en-us/cpp/build/exception-handling-x64), [CaptureStackBackTrace](https://learn.microsoft.com/en-us/windows/win32/debug/capturestackbacktrace) | Official PE unwind table and bounded return-address capture reference. Important for interpreting Runtime Route Origin; no guarantee across generated trampolines. |

## 5. Screened but not recommended as a project direction

- [Ashcord](https://github.com/Tjabooo/ashcord/tree/5ade8b98ba7d2ea001d35231379607d97b10320a):
  network proxy alternative, not a native-state implementation. README
  reviewed. Adds an unnecessary trust and transport boundary for our task;
  do not install a proxy or CA or intercept account traffic for this project.
- [discord-rea-analysis](https://github.com/brkNx/discord-rea-analysis):
  repository description/README describes a legacy Electron Windows build
  1.0.9264, not official native Phoenix 2498. Evidence format may be useful,
  but not a source of equivalent function addresses or native layout.
- [Rust reverse engineering skill](https://github.com/jingjing2222/rust-reverse-engineering-skill)
  and [Fission](https://github.com/fission-systems/Fission):
  discovery-level candidates, not selected. No execution or adoption; the
  current workflow already has bounded static and runtime discriminators.
- [Older extracted schema gist](https://gist.github.com/RuslanUC/3d3f0a075e4e32e21623ed42542837c7):
  corroborative older extraction, missing newer fields; prefer the pinned
  Discord Protos schema rather than maintaining competing copies.

## 6. How this changes research priorities

1. **Now (N2.5):** complete existing Runtime Route Origin build and bounded
   stock-only trial. Use official unwind/async semantics to classify results.
   This survey does not change the active execution order.
2. **If the origin is inconclusive:** review RIFT metadata/library recognition
   feasibility for one concrete unresolved edge, using synthetic PE controls
   first. No broad library-identification campaign or arbitrary new tools.
3. **N2.6:** use the official wire spec and independent codec references to
   strengthen synthetic unknown-field and top-level-field preservation tests.
   No real-account payload dumps or rewriter based on third-party examples.
4. **N4:** use the comparative mixer tests as inspiration for isolation,
   voice/stream independence, mute, clipping and reset checks.
5. Keep Vencord the behavioral reference; PhoeCord and Rustcord are alternative
   architectures to evaluate, not reasons to abandon Native First.

## Maintenance and provenance

Search covered public repositories and technical documentation for Phoenix
mods, Rust Discord clients, settings protobuf, library identification and
Windows unwind semantics. Exact relevant code was inspected for the two
comparative Rust clients; RIFT documentation was inspected at its pinned
revision. Other tooling is documented or discovery-only as labeled. Earlier
reference review is linked rather than repeated. This is not exhaustive of
private projects, Discord communities, unindexed repositories or Gerrit.
No new independent proof of a native official-Phoenix serializer or
persistence path was obtained. Recheck exact source/version before making
claims, and do not infer licensing compatibility from repository metadata
alone. Keep links and original analytical notes, not copied implementations.

### RIFT feasibility follow-up (8ef4b56)

Source-reviewed pinned [rift_meta.py](https://github.com/microsoft/RIFT/blob/a72edfe13b0f22331ae4f066eaed815d60a4e4a5/librift/rift_meta.py), [meta_extractor.py](https://github.com/microsoft/RIFT/blob/a72edfe13b0f22331ae4f066eaed815d60a4e4a5/librift/meta_extractor.py) and [rift_cli.py](https://github.com/microsoft/RIFT/blob/a72edfe13b0f22331ae4f066eaed815d60a4e4a5/rift_cli.py). Metadata derives from strings and a compiler hash table; missing environment marker defaults to MSVC, which we must not treat as evidence. First test narrow local path-marker census without RIFT dependencies; see latest N2.5 journal. No tools installed or executed.

### Exact-reference metadata result (2823cea)

Observed rustc source-path hash [73dc9167](https://rust.googlesource.com/rust/+/73dc9167f1cd099e525c9ade2e068d1907b78564/), corroborated by [Rust issue 160374](https://github.com/rust-lang/rust/issues/160374) as 1.99.0-nightly (2026-08-01), and [hashbrown 0.17.1 source](https://docs.rs/crate/hashbrown/0.17.1/source/) path marker. These are not full ABI or dependency attestations. No codec markers found; defer RIFT signatures. See NATIVE_STATE_TRACE.md for next scoped proposal.
