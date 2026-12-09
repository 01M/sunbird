# Active plan

Native First: use existing native UI, volume state and audio behavior through supported interfaces. No separate session manager, storage, generic audio framework or parallel integration architecture unless a specific demonstrated requirement justifies it. Previous VB-W08 and roadmap are superseded on this branch.

1. Establish the smallest supported integration contract for extending existing participant volume behavior. Compare existing evidence and supported APIs; do not repeat completed diagnostics. If unavailable, identify the narrow host capability needed. Upstream issue #530 is parallel, not a mandatory response gate.
2. Implement only the supported product increment. Keep the package disabled and unlisted until qualified. Do not treat a stub or synthetic check as working audio.
3. Qualify actual gain, participant isolation, native UI/readback, persistence, synchronization/local-only behavior, mute/deafen and restoration on disable, reconnect, account change, restart and Safe Mode. N1/N2 remain prerequisites to active above-stock gain (N3); no above-stock writes on a connected real account before containment and rollback are established.
4. Review minimal diff and build/test on the intended Windows client before release or upstream submission. No publication or upstream PR without operator approval.

Follow root AGENTS.md and CONTRIBUTING.md. One writer at a time; preserve archive history, privacy and consent. Never commit credentials, private payloads, proprietary binaries or build output. Distinguish source, static, synthetic and live evidence; report unverified checks explicitly.
