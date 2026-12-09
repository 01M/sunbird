# Active plan

Deliver a working native VolumeBooster on current Windows Phoenix and Sunbird. Historical research is evidence, not a mandatory task queue. Reuse the demonstrated extended menu and participant gain behavior without importing the diagnostic runtime wholesale.

- First product target: native user volume slider 0–400%, unchanged stock behavior through 200%, local per-participant amplification above it.
- Reuse the native UI and audio state; keep extended preferences local. Preserve mute/deafen and restore ordinary gain on disable or loss of the active connection.
- Test independent participants, menu readback, reconnect and restart. Add configurable multiplier and streams after voice works.

The pure volume policy in `plugins/volume-booster/src/volume.rs` defines a bounded, continuous extension of the observed stock endpoint. It is not connected to a live voice backend; the package remains disabled/unlisted. The policy does not prove a native integration, persistence or audio gain. The host still needs a supported participant-volume capability and lifecycle ownership. Do not interpret a successful policy test as working audio.

Follow root AGENTS.md and CONTRIBUTING.md. Preserve archive history, privacy and consent. No publication or upstream PR without operator approval. Report source, test and live results separately.
