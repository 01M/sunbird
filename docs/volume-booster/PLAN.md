# Product roadmap

Deliver a working native VolumeBooster on current Windows Phoenix and Sunbird. Use Vencord as a behavioral reference, independently implement the product, and prefer existing client UI, audio behavior and supported integration interfaces. Historical research is evidence, not a mandatory task queue.

Current stage: **1 — voice integration**. See [STATUS.md](STATUS.md).

## 1. Local voice amplification

- Establish a supported host or SDK capability for controlling the local received-audio gain of the selected participant. It must identify the active voice connection and participant and support ordinary gain restoration.
- Use the existing pure volume policy where applicable; keep stock-range behavior unchanged, preserve mute/deafen and do not export extended values to the service.
- Acceptance: on the current client, a controlled listening comparison demonstrates above-stock amplification for A without changing B, and restoring A returns the ordinary volume. Numerical evidence alone is not sufficient.

## 2. Integrate the native slider

- Extend the existing participant slider to 400% for the first functional version; do not introduce a parallel volume-control UI unnecessarily.
- Acceptance: 0–200% behaves as stock; 201–400% produces a continuous local increase with correct displayed readback when reopening the menu. A and B have independent values. The plugin does not change unrelated sounds.

## 3. Qualify lifecycle and persistence

- Retain each local preference across menu reopen, reconnect and restart. Prefer the existing native preference mechanism where it supports the required behavior; add separate storage only if a concrete requirement makes it necessary.
- Acceptance: mute/deafen, account switch, participant departure, disable, Safe Mode and unsupported builds are handled without stale gain or cross-participant effects. Restore ordinary playback when disabling. Verify extended settings remain local and stock synchronization continues normally.
- Record the actual Windows build, source commit, tests and operator observations; distinguish numerical traces from audible or measured audio results.

## 4. Reach Vencord feature parity

- Add configurable multiplier 1–5 in increments of 0.5, default 2, and extend stream volume as well as voice.
- Acceptance: voice and streams behave independently, settings work, changes remain local, and ordinary playback is unchanged with the multiplier at 1.
- Review a minimal diff, build on Windows, run targeted tests and complete live checks before enabling/listing the package. Verify compatibility against the current supported client. No publication or upstream PR without operator approval.

## Working rules

Do not repeat completed historical experiments or make old task IDs mandatory milestones. Do not import the entire diagnostic runtime or introduce speculative architecture. Keep the existing package disabled/unlisted until the feature works and is qualified. Follow root AGENTS.md and CONTRIBUTING.md; preserve privacy, consent and archive history. Report unresolved integration limitations directly. An offline policy, successful build, or status-only UI is not a working VolumeBooster.
