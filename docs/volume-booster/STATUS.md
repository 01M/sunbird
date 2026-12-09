# Current status and handoff

Updated: 2026-12-09. Branch: `experiment/volume-booster-clean`.

## Goal

Match the user-facing behavior of Vencord VolumeBooster on current Windows Phoenix/Sunbird: extend the existing participant volume control, actually amplify the selected participant above the stock maximum, retain independent preferences, and later support streams and a configurable multiplier.

## Product baseline

- Clean base: Sunbird 0.8.0, `14bc5ea8`.
- Initial product shell: [03b342f4](https://github.com/01M/sunbird/commit/03b342f4fcdbecb8f212888dc431c54abc737b04).
- Latest implementation checkpoint: [67b71f5](https://github.com/01M/sunbird/commit/67b71f544bd0aae0afbc7927aa3ac047c31b2f73).
- `plugins/volume-booster/src/lib.rs`: disabled/unlisted package; status button only.
- `plugins/volume-booster/src/volume.rs`: bounded 0–400% policy, unchanged stock coordinates, extra multiplier, finite-value and mute checks. Five unit tests are present; execution has not been reported.
- No native slider extension, voice backend, live audio operation or persistence is connected to this policy in the clean branch.

## Progress

| Capability | Historical evidence | Clean branch |
| --- | --- | --- |
| Native menu up to 400% | User and stream menu observed on 2383 | Not connected |
| Above-stock audible gain | Subjective A/B and A/B/A on 2383 | Not connected |
| Per-participant isolation | Bounded 2498 diagnostic results | Not integrated |
| Mute/unmute | Bounded 2498 diagnostic results | Policy only |
| Volume mapping | Stock endpoint observed; continuous extension proposed | Pure policy authored; tests not run |
| Integrated menu + audible boost | Not demonstrated | Not implemented |
| Persistence and lifecycle | Not qualified | Not implemented |
| Multiplier and streams | Behavioral reference in Vencord | Not implemented |

See [EVIDENCE.md](EVIDENCE.md) for precise distinctions between historical live observations, numerical traces and offline checks.

## Where to resume

The next functional milestone is **local voice amplification through a supported participant-volume capability**. The reviewed current SDK does not expose a dedicated participant-volume interface; no supported binding to a live voice session has been established. A supported host extension or a maintainer-confirmed integration path is needed. The issue [#530](https://github.com/sunbird-tools/sunbird/issues/530) is a parallel route to discuss that capability, not a requirement to wait indefinitely.

Once available, the milestone is complete only when the operator can hear an increase for one selected participant and confirm that stock volume, other participants and mute are unaffected. Then connect the native slider and qualify the complete behavior against [PLAN.md](PLAN.md).

The operator will build and perform live Windows verification. Do not report a passed live test without its result. Do not repeat historical diagnostics merely to complete old task numbers. No new build, test, or client run was performed for this documentation handoff.

## 2026-12-10: opt-in combined integration candidate

The Windows x86-64 experimental loader has a combined trial using archived UI and 2498 scoped gain call sites. It is inactive in normal builds; the standalone plugin stays disabled. Stock validation requires two distinct matching slider-to-participant observations before the explicit extended-menu trial can be enabled. The archived forward path is capped to stock raw values; the selected request is local, and only a fresh matching scoped participant update may receive extra gain. No stream test, account switches, reconnect, or persistence. This is a bounded operator-controlled trial, not a released plugin or complete same-value reapplication/lifecycle solution. No Windows build or live result yet. See [INTEGRATION_TEST.md](INTEGRATION_TEST.md).
