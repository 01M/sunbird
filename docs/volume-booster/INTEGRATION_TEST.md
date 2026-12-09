# Combined 400% integration trial

Windows x86-64, archived Phoenix 2498 reference only. This candidate combines the two previous experiments in one loader build, not in an enabled standalone plugin. No runtime validation is claimed. Keep the existing clean/stock build and review the diff before testing.

## Test scope

Use a single account, one voice connection, and one consenting quiet test participant; no streams, reconnect or account switches. The archived reference executable SHA-256 is 30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898. Verify the exact installed executable before testing. If it differs, do not enable the trial.

Set the compile-time environment variable SUNBIRD_VOLUME_INTEGRATION_TEST=1 for the experimental loader build. Normal builds remain stock. Use the existing Windows desktop build workflow, review build output, and do not distribute this artifact.

The trial starts inactive. The existing native developer console exposes a narrow volumeIntegration control. Start with the consenting participant ID as a string; the first phase is stock-only. Move the participant's existing volume slider to two distinct nonzero values below the maximum (e.g. 50% and 150%). Check status: menu_seen=true and stock_proofs>=2 must hold, with no failure, before enabling. If either is missing, stop; that is the concrete UI/identity linkage failure to report, not a reason to bypass the gate.

The explicit enable action then permits the existing selected menu to show 400% for two minutes. Test an extended value from a lower stock value on a quiet source, compare with stock, and verify another consenting participant is unchanged. For each extended step, return to a lower stock value first if the native stock endpoint deduplicates. No automatic reapplication is claimed. If boost remains zero, the extended path did not produce a matching local update. Stop the trial and restore the ordinary participant volume via a nonzero stock value before leaving the call. A stopped/expired trial is not itself proof of restored gain. Require restore_required=false before changing the test participant.

Record the source commit, executable hash, compile/test result, status before and after each phase, and subjective hearing result. Do not send raw IDs, pointers or recordings. On any failure stop, restore, and restart the stock loader. The standalone plugin remains unavailable; this trial does not qualify disable/reconnect/replay/streams or complete synchronization containment across unobserved UI paths.

## Expected policy

The 400% UI selection corresponds to native raw ~794.3282, but the normal forward path receives the observed stock endpoint (~199.52623). A fresh matched scoped update may receive gain ~3.9905 instead of ~1.9953. The same policy maps intermediate selections continuously. Whether the client produces a new update for each extended selection, and whether the native menu builder supplies the expected identity, are the two principal live test questions. No upstream submission or release.
