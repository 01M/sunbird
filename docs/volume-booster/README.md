# VolumeBooster

Native Sunbird/Phoenix volume extension. [Vencord VolumeBooster](https://github.com/Vendicated/Vencord/blob/main/src/plugins/volumeBooster/index.ts) is the primary reference and target for feature parity. Reuse the client's existing behavior; add only missing functionality.

Target: Windows x86-64, voice calls first, streams later. Support the current Phoenix and Sunbird releases; build compatibility is a normal maintenance requirement, not a separate product milestone.

Base: Sunbird 0.8.0 (`14bc5ea86842ebb876d4422c141913c0fbb65dbe`).

**Current stage: Native First.** The product uses the client's existing slider, volume state, audio path and storage. The branch currently contains a disabled plugin shell and the opt-in Hybrid experiment. Its combined 2498 run demonstrated an extended menu and above-stock gain at the audio setter. Native persistence, synchronization and lifecycle are still open.

- [Current status and handoff](STATUS.md) — start here.
- [Product roadmap and acceptance criteria](PLAN.md).
- [Historical evidence and limitations](EVIDENCE.md).
- [Archived research at an immutable revision](https://github.com/01M/sunbird/tree/2113f8970d9aec3e4a48608024fee520435e9332).

The research branch is preserved. Historical tasks are references, not an active task queue. Do not confuse an experimental result with a feature shipped by this branch.
