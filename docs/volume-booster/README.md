# Phoenix Volume Booster

Experimental native per-user and per-stream volume extension for Discord Phoenix through Sunbird, inspired by [Vencord VolumeBooster](https://github.com/Vendicated/Vencord/tree/main/src/plugins/volumeBooster).

**Status: research prototype, 2026-12-04. Not a released plugin.**

- Native sliders extended to 400%.
- Forward conversion and elevated arguments in both user and stream operation constructors verified dynamically.
- Effective audio amplification above the stock range remains unverified.
- Per-object persistence, settings synchronization, SDK and WASM integration are unfinished.

Code checkpoint: [fd9a439](https://github.com/01M/sunbird/commit/fd9a439477cf56fe269ed4c60894aa2c117ef27f). Upstream baseline: [d488d63](https://github.com/sunbird-tools/sunbird/commit/d488d63f44a4e8658833d35ca1d6d3c65acf7efc). Upstream version observed during builds: 0.6.7.

The experiment is compile-time opt-in (`SUNBIRD_VOLUME_BOOST_TEST=1`) and runtime-disabled by default.

## Research index

- [Architecture](ARCHITECTURE.md)
- [Reverse engineering](REVERSE_ENGINEERING.md)
- [Test results](TEST_RESULTS.md)
- [Raw numeric trace](TRACE_V4.md)
- [Development](DEVELOPMENT.md)
- [Roadmap and resume point](ROADMAP.md)

## Detailed evidence and handoff

- [Research history and failed attempts](RESEARCH_HISTORY.md)
- [Discovery and candidate index](DISCOVERY_INDEX.md)
- [Selected original machine bytes and disassembly](BINARY_EVIDENCE.md)
- [Vencord reference and upstream requirements](REFERENCE_IMPLEMENTATION.md)
- [Reproduction and next inspection](REPRODUCTION.md)

The retained evidence is a consolidated subset of available conversation results, not a complete raw archive. The inspected executable is Phoenix 0.1.0.2383; see [BUILD_FINGERPRINT.md](BUILD_FINGERPRINT.md).

- [Build fingerprint and upstream synchronization](BUILD_FINGERPRINT.md)
- [Downstream transport investigation](TRANSPORT.md)

## Current research finding

Both inspected downstream setter paths contain an explicit [0, 200] clamp (normal finite values, non-skipped branch). User and one stream branch share the same setter. See [TRANSPORT.md](TRANSPORT.md#sixth-downstream-inspection-shared-userstream-clamp). This is a static explanation of the reported plateau, not a confirmed post-clamp measurement or final audio gain. No setter patch has been applied.

The subsequent native map lookups show separate keyed volume tables returning stored f32 without an upper clamp (defaults 100 and 18). The immediate B task passes its float to a nested operation, while the deferred path is correlated with user_volume_setting_updated telemetry. Native write, persistence and engine acceptance remain unresolved. The updated Vencord comparison favors investigating native-store reuse first, not adding parallel storage prematurely. See ARCHITECTURE.md and REFERENCE_IMPLEMENTATION.md.
