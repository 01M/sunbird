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

Native First is the sole product architecture. Stock voice volume has a confirmed offline reload on 2498. Stock cross-client changes were observed outside a call and after an online restart. The final outgoing serialization and incoming reducer for audio context settings are still unproven, as is native persistence of an extended value. See [PLAN.md](PLAN.md) and the [archived native state trace](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/NATIVE_STATE_TRACE.md).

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
  WAL changes and read no row keys or blobs. These remain candidate tables.
- Operator-run Windows 2498 test using the archived read-only getter DLL.
  After moving a participant's stock slider to 50%, the getter returned
  `14.3587293624878` both before shutdown and after a full restart with
  internet disconnected. This confirms recovery of that stock value from
  local state in the tested setup. The backing table, persistence above 200%
  and reconciliation after reconnect were not established. The run did not
  include a final getter readback of the participant's original setting.
- In the cross-client stock test, the primary client's getter remained at
  `14.3587293624878` (50%) after internet access returned. The operator
  saw 50% on the second client. Changing that client to 200% outside a
  call was reflected on the primary client as `199.526229858398`.
  While in a call, the operator changed the second client back to 50% and
  reported that the primary client's slider stayed at 200% until a manual
  online restart, when it displayed 50%. The manually launched client lacked
  the getter listener, so that last result is an operator UI observation.
  Update timing and audio application during the call were not measured.

## Native First extended voice path on 2498

The following locations were checked in the pinned Windows executable.
They describe separate boundaries, so widening one does not widen the
entire path.

| Boundary | Static finding |
| --- | --- |
| Native write | The setter caps raw volume at 200 at `afb55d2`, then runs its snap logic before capturing the value for the native writer at `afb5660`. |
| Audio receiver | The candidate receiver caps raw volume at 200 at `d9bcfeb` before updating its keyed state and constructing a downstream task. Its connection to the conversion wrapper remains unverified. |
| Audio conversion | The call at `cfb8268` uses `5f6ac5`, which caps raw volume at 200 and divides by 100. Its result flows to `d0f2140`, which writes a tag-11 participant command with that gain at record offset `0x20`. |
| Apply and reapply | The tag-11 consumer reads that gain field and clamps to 2.0 at `cda71b5`. The separate reapply branch also clamps to 2.0 at `cda8dfe`. Both call `fc47640`, which stores the nonnegative gain and applies the native multiplier. |

The raw-200 and gain-2.0 literals have 164 and 538 code references
respectively on this executable. Any extended prototype must target the
specific voice instructions and keep the stock conversion and snap behavior.
No native above-stock write, persistence round-trip or playback test was run.
First qualify an isolated extended native value end to end. A connected
extended test still needs the actual outgoing serialization boundary and
incoming merge behavior for that value.

The offline `sigscan <Discord.exe> volume-voice-check 3.9905245` check passed
against the pinned 2498 image. It validated the existing menu callback and
readback sites, the raw-to-gain call that builds the native participant
command, and the apply and reapply sites. The candidate mapping reserves
raw values up through 200 for stock readback. Every whole-percent step from
201 to 400 produces a distinct raw value above that range and round-trips
to its original percentage. At the example maximum, 400% maps to raw
399.05246 and back to 400%. The archive's raw/100 conversion would produce
about 3.99052 if the intervening caps were widened for this voice path.
This is an isolated calculation with a trial maximum, not a live state or
playback result.

Stage one also has an isolated Windows x64 kernel check. Run
`sigscan <Discord.exe> volume-voice-kernels` against the pinned 2498
executable. The check calls copies of the validated native slider constructor,
raw-to-gain converter and gain setter in the test process. Only the cap in
the extended converter copy changes. It uses synthetic slider and mixer
objects and the trial maximum of `3.9905245`. The stock samples produce
bit-identical gains with either converter, and all 200 whole-percent
extended steps retain the expected value in the constructed slider and
gain in the synthetic mixer. This does not execute the native settings
writer or the original participant dispatcher. Live menu reopen, writes
to the native volume record, and actual playback through a voice session
still need a supported host path or isolated client fixture. The public
SDK currently exposes sound effects volume and no voice participant volume
interface.

## 2026-12-10: opt-in combined integration candidate

The trial checks the Discord file version before installing hooks. The archived constructor receives the extended range at initialization, before the interactive trial starts. Stock validation requires two distinct matching slider-to-participant observations before the extra gain can be enabled. The forward path caps extended selections at the stock endpoint, and the scoped participant update consumes each matching selection once. The standalone plugin stays disabled. Stream audio, account switches, reconnect, and persistence remain outside the trial.

The Windows GNU loader builds with the trial enabled, and ten focused tests pass. In the live 2498 trial the native slider reached 400%, and the scoped audio setter received gain 3.9905 at that endpoint instead of the stock 1.9953. A direct 250% to 400% move increased the boost counter from 132 to 134. Restoring stock volume cleared the restoration flag. Audible comparison, mute, and isolation from another participant remain unverified in this combined build.

The follow-up binds each pending selection to the participant carried by the native UI callback and requires that identity at the audio setter. The callback layout was checked against the pinned Windows executable. The combined live result above predates this change.

## Shared Native First policy

The existing offline conversion is now a dependency-free module in
`plugins/volume-booster/src/native_scale.rs`. The plugin and the offline
checker share the same source; the historical Hybrid policy is unchanged.
The module accepts only whole extended UI steps, reserves the stock raw
range, and takes the trial maximum as an input. It owns no volume state and
performs no audio or account operations. Its pure regression tests can run
without a client executable or SDK:

```powershell
rustc +stable-x86_64-pc-windows-gnu --edition=2024 --test plugins/volume-booster/src/native_scale.rs -o "$env:TEMP/volume-native-scale-tests.exe"
if ($LASTEXITCODE -eq 0) { & "$env:TEMP/volume-native-scale-tests.exe" }
```

The remaining host dependency is real support for participant volume beyond
the stock range in the existing client state and playback API. The generic
command wrapper does not establish that capability. Do not advertise or
enable extended volume until the actual backend, readback, lifecycle and
local persistence/sync guarantees are verified. No placeholder SDK command,
second preference store or automatic gain manager is introduced here.
This refactor is not a live Native First implementation; the new Rust tests
and Windows build still need to be run by the operator.
