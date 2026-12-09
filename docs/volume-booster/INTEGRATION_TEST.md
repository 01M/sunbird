# Combined 400% integration trial

Windows x86-64, archived Phoenix 2498 reference only. This candidate combines the two previous experiments in one loader build, not in an enabled standalone plugin. No runtime validation is claimed. Keep the existing clean/stock build and review the diff before testing.

With Discord running under the experimental loader and outside the voice call, run `pwsh -File scripts/volume-integration-test.ps1`. The script prompts for the participant ID before you join, records the initial counters, guides the volume changes and stops the trial before asking you to restore the original volume.

## Test scope

Use a single account, one voice connection, and one consenting quiet test participant; no streams, reconnect or account switches. The archived reference executable SHA-256 is 30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898. Verify the exact installed executable before testing. If it differs, do not enable the trial.

Set the compile-time environment variable SUNBIRD_VOLUME_INTEGRATION_TEST=1 for the experimental loader build. Normal builds remain stock. Use the existing Windows desktop build workflow, review build output, and do not distribute this artifact.

The experimental build extends the archived native slider constructor from 200% to 400% when it initializes. The constructor is shared by the user and stream menu, so the visual range can appear in both. Gain starts inactive and remains scoped to the selected voice participant. Start with the participant ID as a string, open their menu and move the slider to two distinct nonzero stock values such as 50% and 150%. Enabling requires an extended constructor call, a selected user-menu call and two matching stock observations.

The explicit enable action permits local gain changes for two minutes. Check that the selected menu shows 400%. Test an extended value from a lower stock value on a quiet source, compare with stock, and verify another consenting participant is unchanged. Test a direct transition between two extended values to detect native deduplication at the stock endpoint. If boosts remains zero, the extended path did not produce a matching local update. Stop the trial and restore the ordinary participant volume via a nonzero stock value before leaving the call. Require restore_required=false before changing the test participant.

Record the source commit, executable hash, compile/test result, status before and after each phase, and subjective hearing result. Do not send raw IDs, pointers or recordings. On any failure stop, restore, and restart the stock loader. The standalone plugin remains unavailable; this trial does not qualify disable/reconnect/replay/streams or complete synchronization containment across unobserved UI paths.

## Expected policy

The 400% UI selection corresponds to native raw ~794.3282, but the normal forward path receives the observed stock endpoint (~199.52623). A fresh matched scoped update may receive gain ~3.9905 instead of ~1.9953. The same policy maps intermediate selections continuously. Whether the client produces a new update for each extended selection, and whether the native menu builder supplies the expected identity, are the two principal live test questions. No upstream submission or release.
