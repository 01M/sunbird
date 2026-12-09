# Native First roadmap

Native First is the target architecture for Windows Phoenix and Sunbird. The
client's participant or stream volume record is the single source of truth
for display, playback and persistence. The Hybrid implementation at
`fc34728d` is a reference experiment and remains available until its native
replacement passes the checks below.

## Native state, audio, storage and sync

- Use the existing per-participant setter, getter and playback path. Trace one
  native write through readback and the audio engine, including the path that
  reapplies a value on mute changes or reconnect.
- Verify that the native local store saves and reloads an extended value for
  the correct participant and account. A readback from memory or a value
  restored from the server does not establish local persistence.
- Find the outgoing serialization and incoming merge boundaries before
  widening a native write on a connected account. Keep outgoing values in the
  supported range and preserve the existing network schema. Verify that an
  incoming stock-range echo does not replace a retained extended local value,
  while explicit local reductions and unrelated updates still take effect.
  Exercise these cases with offline fixtures before a connected trial.

## Volume curve

- Preserve stock behavior across 0–200%, including the forward conversion,
  native readback and effective playback gain.
- Treat the UI percentage, stored native value and engine gain as separate
  quantities. Extend the forward and inverse conversions together. The
  extended curve must join the stock curve at 200% without a gain jump.
  Reopening the menu must reproduce the selected percentage within the native
  slider's rounding.
- Define the maximum engine gain independently of the slider range and
  Vencord feature parity. The 400% endpoint is a UI target. The engine gain
  at that endpoint is a separate decision and remains open.

On the observed 2498 curve, 200% produces raw 199.5262. Extending the same
conversion to 400% would produce raw 794.3282 and about 7.94 gain through the
raw/100 path with its caps lifted. The Hybrid trial sent about 3.99 at 400%.
That difference is about 6 dB. Both values are reference points for selecting
the native maximum.

## Sunbird integration

- Use the native 0–400% slider when enabled and the native 0–200% slider when
  disabled. Use Sunbird's ordinary plugin toggle.
- Define and verify what happens to previously saved extended values on
  disable, including an already active voice session and the next startup.
  The disabled client must play at stock levels and stay in the stock range.
- Once the voice replacement passes, extend the same behavior to streams and
  expose a configurable maximum. Use Vencord's multiplier range of 1–5 in
  0.5 steps, with 2 as the default. Vencord is the behavioral reference for
  voice, streams and sync.

## Acceptance

1. The native slider reaches 400% when enabled and preserves stock behavior
   through 200%.
2. At 400% the same source is audibly louder than at 200%.
3. Reopening the menu reads the saved native value and displays the selected
   percentage within native slider rounding.
4. Participants A and B have independent values and playback.
5. Mute and unmute retain their normal behavior.
6. Reconnecting reapplies the native value.
7. Restarting restores the value from native local storage.
8. Sync preserves local extended values and the stock wire format.
9. Disabling restores stock UI and playback through the Sunbird toggle.
10. Stream volume passes equivalent checks.

The Hybrid results do not count as Native First acceptance. After the native
replacement passes, remove the trial, pending selections and timers, manual
restore state and participant entry, console control, gain substitution and
required diagnostic script workflow.
