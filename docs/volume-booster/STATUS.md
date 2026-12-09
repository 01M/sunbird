# Current status and handoff

Updated 2026-12-10 on `experiment/volume-booster-clean`.

## Goal

Match the user-facing behavior of Vencord VolumeBooster on current Windows Phoenix/Sunbird: extend the existing participant volume control, actually amplify the selected participant above the stock maximum, retain independent preferences, and later support streams and a configurable multiplier.

## Product baseline

- Clean base: Sunbird 0.8.0, `14bc5ea8`.
- Initial product shell: [03b342f4](https://github.com/01M/sunbird/commit/03b342f4fcdbecb8f212888dc431c54abc737b04).
- First combined Windows candidate: `e0ae42e0`.
- `plugins/volume-booster/src/lib.rs`: disabled/unlisted package; status button only.
- The opt-in Windows loader connects the shared 0–400% policy to the native menu and the scoped local gain update.

## Progress

| Capability | Historical evidence | Clean branch |
| --- | --- | --- |
| Native menu up to 400% | User and stream menu observed on 2383 | Connected in the 2498 trial |
| Above-stock audible gain | Subjective A/B and A/B/A on 2383 | Gain update connected, live audio unverified |
| Per-participant isolation | Bounded 2498 diagnostic results | Scoped update in the trial, live isolation unverified |
| Mute/unmute | Bounded 2498 diagnostic results | Policy only |
| Volume mapping | Stock endpoint observed | Eight policy tests passed on Windows |
| Integrated menu + gain update | Separate historical tests | Live 2498 trace confirms both paths in one run |
| Persistence and lifecycle | Not qualified | Not implemented |
| Multiplier and streams | Behavioral reference in Vencord | Not implemented |

See [EVIDENCE.md](EVIDENCE.md) for precise distinctions between historical live observations, numerical traces and offline checks.

## Where to resume

Native First is the sole product architecture. Reuse the archived native setter, receiver and conversion crosswalk to identify the local volume record, its save/reload path, and both sync boundaries. The archive observed stock outgoing requests and native stock readback. The final outgoing serialization and incoming reducer for audio context settings are still unproven, as is native persistence of an extended value. See [PLAN.md](PLAN.md) and the [archived native state trace](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/NATIVE_STATE_TRACE.md).

The results below describe the Hybrid experiment retained at `fc34728d`. Its existing procedure remains available in [INTEGRATION_TEST.md](INTEGRATION_TEST.md).

## Native First state and storage checkpoint

- On the pinned Windows 2498 executable, the user-volume getter at RVA
  `afb3260` calls `c867e10`. It reads the per-user map at offset `0x670`
  of the resolved audio settings object. The archived writer path through
  `ae53730` calls the 24-byte entry updater at `b8ac840` with the user's
  key and captured scalar. This connects the native getter and writer family
  statically. The live Hybrid trace verified the UI-to-audio path separately.
  A same-change native write, getter readback and playback trace is still open.
- The second caller of the updater, `ae53e40`, advances the map pointer by
  `0x30` and uses the same default literal as the alternate getter. That
  getter reads the map at offset `0x6a0`, consistent with a separate stream
  volume map. The voice work uses the user-volume path.
- Read-only inspection of one on-disk `cache.sqlite` found nonempty
  `prefs` and `user_settings_proto` tables, each with a text key and a blob
  value. The inspection used the immutable database image, excluded pending
  WAL changes and read no row keys or blobs. This identifies candidate
  containers. It does not show that the user-volume map is written locally
  or restored before a server refresh. The next discriminator is native
  readback after restarting without a network connection, compared with
  readback immediately after a stock slider change.

## 2026-12-10: opt-in combined integration candidate

The trial checks the Discord file version before installing hooks. The archived constructor receives the extended range at initialization, before the interactive trial starts. Stock validation requires two distinct matching slider-to-participant observations before the extra gain can be enabled. The forward path caps extended selections at the stock endpoint, and the scoped participant update consumes each matching selection once. The standalone plugin stays disabled. Stream audio, account switches, reconnect, and persistence remain outside the trial.

The Windows GNU loader builds with the trial enabled, and ten focused tests pass. In the live 2498 trial the native slider reached 400%, and the scoped audio setter received gain 3.9905 at that endpoint instead of the stock 1.9953. A direct 250% to 400% move increased the boost counter from 132 to 134. Restoring stock volume cleared the restoration flag. Audible comparison, mute, and isolation from another participant remain unverified in this combined build.

The follow-up binds each pending selection to the participant carried by the native UI callback and requires that identity at the audio setter. The callback layout was checked against the pinned Windows executable. The combined live result above predates this change.
