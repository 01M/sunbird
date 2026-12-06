# Reverse engineering notes — 2026-12-04

All RVAs are build-specific evidence, not addresses for production locators. The executable inspected for these historical notes was Phoenix 0.1.0.2383; see [BUILD_FINGERPRINT.md](BUILD_FINGERPRINT.md). Do not assume these addresses apply to another build. Example observed module base: 0x7ff6fa450000.

## UI and math

| RVA | Observed role |
| --- | --- |
| 0x32d32a0 | Shared user/stream UI component (both labels) |
| 0x32d33a5 | Inverse conversion call |
| 0x4ae3be9 | Inverse wrapper |
| 0xbed742a | Inverse math with supplied upper limit |
| 0xdb04aea | Slider builder |
| 0xdb04bc3 | Generic constructor call |
| 0x4f48f90 | Slider constructor |
| 0xdb33cb0 | Change callback |
| 0xdb33d8a | Forward conversion call |
| 0x4ae3c07 | Forward wrapper |
| 0xbed74c0 | Forward math |
| 0x12c629b0 | pow-like routine (inferred from math and data) |
| 0xa606590 | Stores new slider value and compares against threshold; no clamp seen |

Callback observed dynamically: RDX+8 contains slider f32; first dword tag varies (semantics unresolved). The callback calls the forward wrapper before dispatch. Generic constructor receives min, max and current f32 in XMM1, XMM2, XMM3; stores min/max and clamps current. Inverse wrapper supplies f64 200. Shared constants f32 at 0x130200f4 and f64 at 0x130d52b8 have multiple references; do not patch globally.

For ordinary finite slider values v, recovered forward math:

- v <= 0: 0
- 0 < v < 100: 100 * (v / 100)^2.8
- v >= 100: 100 * 10^((v / 100 - 1) * 6 / 20)

Constants recovered: 100, 1, 2.8, -1, 6, 20, 10. Formula matches dynamic observations. No upper clamp observed here. Inverse uses reciprocal power/logarithmic branch and supplied ceiling; its stock wrapper caps display at 200. Nonfinite inputs not investigated.

## User path

| RVA | Role |
| --- | --- |
| 0x6d98d25 | Active async construction path; dynamically observed 0 -> 27 -> 57 calls |
| 0x6d98db4 | User constructor call |
| 0x6da7c1c | User operation constructor, label user_volume::slider_for |
| 0x6da7c77 | Downstream call |
| 0x32ae03b | Disassembled helper; copies argument into larger structure at +8 |
| 0x32b5f11 | User thunk, loads shared metadata and jumps to 0xdc7f7e3 |
| 0xdc7f7e3 | User dispatch, calls 0xdc7a4a9 then shared 0xb00ae51 |
| 0xdc7a4a9 | User conversion, copies 72 bytes and supplies metadata 0x16bffbf0 |
| 0x16bffbf0 | User trait vtable: drop 0xdc6c380, size 72, align 8, method 0xdcb26a0 |
| 0xdcb26a0 | User async method; XMM3 volume forwarded directly to 0x5b79dc0 at 0xdcb2723 |
| 0xdba24a0 | Poll for observed 544-byte future; mostly state handling |
| 0x4b32716 | Nested poll candidate; not proven engine boundary |

The constructor receives the 24-byte argument through R8 and copies it. The f32 at offset 0x10 was dynamically measured, matching forward output up to 794.3282.

## Stream and queue path

| RVA | Role |
| --- | --- |
| 0x31ca716 | Candidate queued update branch; no hits in user-only test |
| 0x31caa04 | Candidate queue processing |
| 0x6d9d253 | Async operation construction |
| 0x6da9cf3 | Stream constructor (observed source label) |
| 0x322edcc | Further async task construction |
| 0x32b16aa | Stream helper; copies 24-byte argument into larger structure at +8 |
| 0x32b612d | Short thunk; adds R8 metadata and tail-jumps |
| 0xdc8018e | Disassembled target of stream thunk |
| 0xdc7c42d | Copies 72-byte structure; passes candidate metadata 0x16c00190 to 0x400b9b5 |
| 0xb00ae51 | Shared user/stream helper; copies 120 bytes, calls 0x406b0 and 0xb00a6e5 |
| 0x16c00190 | Candidate stream trait vtable: drop 0xdc6c380, size 72, align 8, method 0xdcc9f50 |
| 0xdcc9f50 | Stream async state machine; copies f32 from +0x18 to +0x38 |
| 0xdcca030 | Calls 0x31cadc4 with volume in XMM3 |
| 0x31cadc4 | Stream flag-based dispatcher; forwards XMM3 unchanged |
| 0x5b7b5a0 | Stream nonzero flag setter; clamps finite volume to [0, 200] at 0x5b7b6f6–0x5b7b702 |
| 0x5b79dc0 | Shared user/stream zero flag setter; clamps finite volume to [0, 200] at 0x5b79f16–0x5b79f22 |
| 0x5b7b1c0 | Common post-clamp consumer; stores f32 at +0x38, label stream/default, schedules candidate deferred update |
| 0x15b0cd48 | Deferred task vtable: drop 0x590fd70, size 56, align 8, method 0x5a40520 |
| 0x5a40520 | Deferred method checks generation; calls known telemetry function 0x6551d80 (user_volume_setting_updated) |
| 0x6aeb1a0 | User/default native keyed map lookup; direct f32 read, default 100 |
| 0x6af1680 | Stream native keyed map lookup; direct f32 read, default 18 |
| 0x5a3ef20 | Immediate B task; transfers captured f32 +0x1e8 to +0x1e0 |
| 0x59cbf70 | Shared nested A/B operation (calls 0x5a40333 / 0x5a3f003); constructs tag 0x27, flag, f32 |
| 0x5a39af0 | Shared async command consumer; copies 88 bytes and calls 0xaf8a65b |
| 0xaf8a65b | Copies 88-byte command, appends helper result, calls 0xaf90686 |
| 0xaf90686 | Context predicate; calls 0xaf90f43 or copies 96-byte record |
| 0xaf90f43 | Short thunk, adjusts dereferenced RCX by +0x80, tail-jumps to 0xaf943aa |
| 0xaf943aa | Next transport target, not inspected |
| 0x58139b0 | Generic state-update candidate; unpacks descriptor and calls 0x62476f0 |
| 0x62476f0 | State callback dispatch candidate, uses table slot +0x20 and then state-like update helpers |
| 0x15ae76a8 / 0x15ae7600 | A/B callback tables: slots +0x18 and +0x20 both point to respective callback 0x59cc910 / 0x59cc200 |
| 0x59cc910 / 0x59cc200 | A/B callback methods call same mutation helper with state+0x30 / state and defaults 18 / 100 |
| 0x6067f70 | Shared native map update helper; reads input f32 via R9, compares defaults/existing entry and prepares record+8 unchanged |
| 0x68c41b0 | Native map insert/update; copies 16-byte R9 value unchanged into bucket+8; float at bucket+0x10 |
| 0x688fc90 | Candidate default/entry removal path, unclassified |
| 0x60e9c30 | Map maintenance candidate, called with map pointer |
| 0x6aea4d0 | Candidate downstream state commit helper, not yet inspected |
| 0x5b77810 | Immediate B path: obtains float from 0x577fc40, creates 496-byte task |
| 0x15b0cb70 | Immediate B task vtable: drop 0x590f4c0, size 496, align 8, method 0x5a3ef20 |
| 0x15b0ccc8 | Immediate A task vtable: drop 0x590f4c0, size 496, align 8, method 0x5a40250 |
| 0x5b78950 | Immediate A path: iterates 216-byte records, calls 0x5b79930 |
| 0x5c6e0e0 | Conditional B-only consumer, label user; packs f32 into record passed to 0xbe2b1f0 |

Source file recovered: discord-desktop-voice/src/voice/stream_volume.rs. Stream constructor passes the 24-byte argument to its helper; volume at +0x10 moves to +0x18 in the copied structure. Measured stream helper argument matches forward output up to 323.5937. Queue functions store and copy f32 unchanged in the analyzed branches, but the complete queue-to-engine path is not dynamically confirmed.

Observed Rust future tables: 0x15ecf8b0 (0x220 bytes; poll 0xdba24a0), 0x135de710 (0x230 bytes). 0x135d6c58 is Location-like metadata referencing the stream source path, not a vtable.

## Signature evidence and lessons

Forward anchor (one observed match, 0xdb33d86):

```text
66 0F 6F C6 E8 ?? ?? ?? ?? 90 66 0F 6F F0 48 8B 4F 20 48 8B 57 28 80 7F 40 01
```

The initial locator omitted NOP 90 and failed. Call offset +4; second MOVDQA starts +10. Extended stream anchor still yielded three raw matches (0x6da9d20, 0xc807d26, 0xc808c8f); label/callee filtering reduced it to an installable unique result. Current code is the source of truth for full signature patterns.

User constructor call anchor starts at 0x6d98da0; CALL at +20. User constructor contains a 79-byte label with user_volume::slider_for. Stream constructor label length 70. Generic copy sequences are widely shared; validate caller, source label, target shape and unique result. Short thunks may have no unwind bounds (native.fn returns undefined).

## Excluded and open leads

- 0x10615fd6 serializes user_id and disabled, not volume.
- 0x105ec09c references set_user_volume, but appears in serialization/dispatch code, not verified as the audio setter.
- Future polling and allocation alone do not prove an audio command reached the engine.
- The exact command receiver, gain representation at that receiver and effective PCM processing remain unknown.

See [measurements](TEST_RESULTS.md) and [historical roadmap](ROADMAP.md), and [active plan](IMPLEMENTATION_PLAN.md).

For original selected byte excerpts see [BINARY_EVIDENCE.md](BINARY_EVIDENCE.md). For earlier string/reference candidates, getter paths and queue notes see [DISCOVERY_INDEX.md](DISCOVERY_INDEX.md).

New downstream disassembly and inference boundaries: [TRANSPORT.md](TRANSPORT.md).
