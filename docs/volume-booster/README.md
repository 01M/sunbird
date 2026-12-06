# Phoenix VolumeBooster

Experimental native per-user and eventual per-stream volume extension for Discord Phoenix through Sunbird. Behavioral reference: [Vencord VolumeBooster](https://github.com/Vendicated/Vencord/tree/main/src/plugins/volumeBooster).

**Research only · Windows x86-64 · 2026-12-06.** Not a released plugin. Native First is the active strategy; the hybrid prototype and its separate preference/storage models are frozen fallback research. No production architecture selected.

## Start here

[Research instructions](AGENTS.md) apply alongside the upstream rules.

- [Implementation plan](IMPLEMENTATION_PLAN.md): authoritative gates, constraints, current status and next action.
- [Test results](TEST_RESULTS.md): actual executed checks and limitations.
- [External research references](REFERENCES.md): curated sources with provenance and limits.
- [Build fingerprints](BUILD_FINGERPRINT.md): distinguish executable, source and installed host versions.
- [Volume Sync Probe](../../diagnostics/volume-sync/README.md): temporary passive diagnostic, not VolumeBooster.

## Current status

| Area | Evidence / status |
| --- | --- |
| Audible voice gain | 2383 v13 subjective A/B/A above stock passed; no objective PCM measurement. |
| Scope and mute | 2498 scoped A/B and local mute/unmute passed at final setter boundary. |
| Native state | Named getter returned two correct raw values; static capture confirms the deferred setter task reads via the same getter. Map writer family and getter layout now corroborated statically; actual insertion/commit, independent live change, named setter invocation, ownership and restart lifetime remain open. |
| Native mapping | N1 crosswalk sufficient to start N2; task/replay linkage, stream controls and production locators remain open. |
| REST sync | Stock participant change and restoration correlated with PATCH settings-proto/1 HTTP 200. |
| Response schema | Probe v0.1.1: four successful responses with audio field 16 and both user/stream maps; operator also tested stream volume. No values/keys decoded. |
| Gateway | Both plugin subscriptions returned not-in-this-build; native DispatchObserver later saw USER_SETTINGS_PROTO_UPDATE. Native incoming merge not established. |
| Offline fixtures | 13/13 outgoing fixture groups checked (copy-only candidate vs goldens); 16/16 synthetic incoming decision cases checked; standalone Rust route/shape tests passed 2/2 and 4/4. Not a production codec. Diagnostic Cargo.lock captured from the tested workspace. |
| Product readiness | Outbound containment, native persistence, lifecycle and actual stream amplification unproven. N3 blocked. |

**Next: N2.6**, concrete offline Rust final-body containment and local test sink, as scoped in [native state trace](NATIVE_STATE_TRACE.md); incoming static series closed at 73ba1e7 without a proven native merge site; [name-only DispatchObserver census](RUNTIME_INCOMING_NAMES.md) established event coverage; upstream v0.7.0 merged at fd12d8d (new tree not compiled); [outbound aggregate diagnostic](RUNTIME_OUTBOUND_SHAPE.md) trial completed and 13/13 offline synthetic candidate fixture groups passed; Rust metadata census and [Runtime Route Origin](RUNTIME_ROUTE_ORIGIN.md) caller analysis are complete but inconclusive for serialization. See [current execution order](IMPLEMENTATION_PLAN.md#current-execution-order). No repeat of completed cache, route or response-shape experiments unless a new discriminator justifies it. No above-stock live writes or separate storage implementation while N2 is open.

## Research library

| Topic | Document |
| --- | --- |
| N1 native sites | [Native site crosswalk](NATIVE_SITE_CROSSWALK.md) |
| N2 state and synchronization | [Native state trace](NATIVE_STATE_TRACE.md) |
| Reference behavior and protocol | [Reference implementation](REFERENCE_IMPLEMENTATION.md), [external references](REFERENCES.md) |
| Upstream and prior art | [Upstream audit](UPSTREAM_AND_PRIOR_ART.md) (dated snapshot) |
| Earlier native transport | [Transport](TRANSPORT.md), [reverse engineering](REVERSE_ENGINEERING.md), [discovery index](DISCOVERY_INDEX.md) |
| Original selected evidence | [Binary evidence](BINARY_EVIDENCE.md), [v4 numeric trace](TRACE_V4.md) |
| Development and reproduction | [Development](DEVELOPMENT.md), [reproduction archive](REPRODUCTION.md) |
| Research history | [Research history](RESEARCH_HISTORY.md), [native-first plan checkpoints](PLAN_CHECKPOINTS.md) |
| Superseded designs | [Architecture](ARCHITECTURE.md), [historical roadmap](ROADMAP.md), [hybrid plan archive](IMPLEMENTATION_PLAN_HYBRID_ARCHIVE.md) |

Use the active plan for execution, not historical next-step instructions. Preserve evidence and keep future upstream submissions focused; this research library is not a PR payload.
