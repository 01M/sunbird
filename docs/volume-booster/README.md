# Phoenix Volume Booster

Experimental native per-user (and eventually per-stream) volume extension for Discord Phoenix through Sunbird, inspired by [Vencord VolumeBooster](https://github.com/Vendicated/Vencord/tree/main/src/plugins/volumeBooster).

**Status: research proof of concept, 2026-12-06; not a released plugin. Native-first reassessment.**

[Current implementation plan](IMPLEMENTATION_PLAN.md) is authoritative. The previous hybrid proposal and test-only modules are frozen as a fallback, not the active product design. Preserve all earlier evidence; use native UI, state and audio path wherever viable.

- 2383 v13 subjective audible A/B/A above stock passed with final scoped gain setter, ordinary stock restoration; no PCM measurement.
- 2498 scoped A/B and local mute/unmute passed at setter boundary. Named getter returned two correct raw values; independent change test and named setter still pending.
- No native extended-state persistence, sync containment, active reconnect/replay, stream parity or full plugin implementation confirmed.
- 44/44 merged Cargo tests at aa54ea9, 40/40 standalone candidate model tests at 0364dd4; overlapping sets. Nine storage tests at 3195dc4 pending. Model tests do not establish native integration.
- Latest checked upstream 0.7.0 (54433f4); merged baseline 00f0f95/4298165 was compile-tested, not relaunched. Keep known executable and gain DLL, check SHA before experimentation. Next: offline N1 site crosswalk, then N2 native state/storage/sync investigation.

## Research and evidence
- [Architecture (historical research + active decision pointer)](ARCHITECTURE.md)
- [Historical roadmap](ROADMAP.md)
- [Historical hybrid plan](IMPLEMENTATION_PLAN_HYBRID_ARCHIVE.md)
- [Test results](TEST_RESULTS.md)
- [Reverse engineering](REVERSE_ENGINEERING.md)
- [Raw numeric trace](TRACE_V4.md)
- [Development](DEVELOPMENT.md)
- [Research history](RESEARCH_HISTORY.md)
- [Discovery index](DISCOVERY_INDEX.md)
- [Selected original disassembly](BINARY_EVIDENCE.md)
- [Reference implementation](REFERENCE_IMPLEMENTATION.md)
- [Reproduction](REPRODUCTION.md)
- [Build fingerprint](BUILD_FINGERPRINT.md)
- [Transport](TRANSPORT.md)
- [Native site crosswalk (N1)](NATIVE_SITE_CROSSWALK.md)
- [Native state and synchronization trace (N2)](NATIVE_STATE_TRACE.md)
- [Upstream and prior art](UPSTREAM_AND_PRIOR_ART.md)

Historical instructions are evidence only; follow the current plan for execution. No new runtime modifications in the planning checkpoint.
