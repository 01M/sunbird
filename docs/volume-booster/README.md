# Phoenix Volume Booster

Experimental native per-user and per-stream volume extension for Discord Phoenix through Sunbird, inspired by [Vencord VolumeBooster](https://github.com/Vendicated/Vencord/tree/main/src/plugins/volumeBooster).

**Status: working research proof of concept, 2026-12-05; not a released plugin.**

- v13 demonstrated audible above-stock user gain in a controlled subjective A/B: native stock 1.9953 -> 4.0 at the final scoped participant setter, with no upstream cap patches.
- Separate UI extension and native state/transport investigations are retained as evidence, not the chosen production architecture.
- Stable identity, stream parity, update/replay/restore semantics, UI mapping, local persistence, multi-build compatibility and SDK integration are unfinished.
- [Current implementation plan](IMPLEMENTATION_PLAN.md) supersedes historical next-step instructions.

Working source checkpoint: [4a1166a](https://github.com/01M/sunbird/commit/4a1166a58272cb4a1ad05ccc026372f7df679ef2). Experimental branch merged Sunbird 0.6.9 ([49ae9ed](https://github.com/sunbird-tools/sunbird/commit/49ae9edb09bff405b89509868435262427cac837)) in [7415db6](https://github.com/01M/sunbird/commit/7415db631c1ecca7c53c0ec6c511c48efc7aa7a7). The merged source is not Windows-tested. Keep the 2383 executable and old injector until the regression checkpoint passes. Both SUNBIRD_VOLUME_BOOST_TEST=1 and SUNBIRD_VOLUME_BOOST_MINIMAL=1 select the minimal build, disabled by default.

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

## Historical research finding (before v13)

Both inspected downstream setter paths contain an explicit [0, 200] clamp (normal finite values, non-skipped branch). User and one stream branch share the same setter. See [TRANSPORT.md](TRANSPORT.md#sixth-downstream-inspection-shared-userstream-clamp). This is a static explanation of the reported plateau, not a confirmed post-clamp measurement or final audio gain. No setter patch has been applied.

The subsequent native map lookups show separate keyed volume tables returning stored f32 without an upper clamp (defaults 100 and 18). The immediate B task passes its float to a nested operation, while the deferred path is correlated with user_volume_setting_updated telemetry. At that historical stage native write, persistence and engine acceptance were unresolved. The updated Vencord comparison favors investigating native-store reuse first, not adding parallel storage prematurely. See ARCHITECTURE.md and REFERENCE_IMPLEMENTATION.md.

**Latest checkpoint:** reported merged 0.6.9 runtime A/B/A passes, stock restoration via slider confirmed. Exact executable fingerprint recheck and minimal unit tests pending before v14. See TEST_RESULTS.md and IMPLEMENTATION_PLAN.md.

**Gate 0 closed:** SHA-256 matched and all 3 targeted minimal tests passed on Windows. Next: stock-only identity correlation, see IMPLEMENTATION_PLAN.md.

**Upstream/prior-art audit:** [UPSTREAM_AND_PRIOR_ART.md](UPSTREAM_AND_PRIOR_ART.md). Source merged to cf53563; Windows regression pending. GitHub PR import into Gerrit supported. Prior macOS attempt and PhoeCord implementation identified.
