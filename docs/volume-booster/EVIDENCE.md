# Evidence retained from research

All historical findings refer to [the archive revision](https://github.com/01M/sunbird/tree/2113f8970d9aec3e4a48608024fee520435e9332), not to functionality delivered by the clean branch.

| Evidence | Observed result and limitation |
| --- | --- |
| Phoenix 2383 menu experiment | Native user and stream slider extended first to 250%, then 400%; reopening and stock-range restoration observed. This did not establish audible boost from the extended menu. |
| Phoenix 2383 v13 | Stock slider remained at 200%; scalar 1.9953 versus 4.0, with operator-confirmed audible A/B improvement. Subsequent Sunbird 0.6.9 regression reported audible A/B/A and manual restoration. No calibrated PCM measurement or integrated extended slider. |
| Phoenix 2498 bounded A/B scope | 138/138 matched events; selected target scalar 1.9952623 to 3.9905245, other target unchanged; manual restore phases passed at the observed boundary. Not an objective audio measurement or production lifecycle qualification. |
| Phoenix 2498 mute/unmute | 16 distinct matched events across the reported boost and restoration trials; mute passed through zero, unmute restored the experimental gain. Not full reconnect, persistence or disable coverage. |
| Phoenix 2498 Getter v4 | Six stock-range native readings over three phases; A/B isolation observed. Restoration readback, session transitions and effective gain unverified. |
| Transport fixtures | Synthetic checks only; no proof of complete native outbound or incoming coverage. |
| W04/W05 | Offline fixture and partial native loading evidence; full native consent, lifecycle and restoration qualification outstanding. |
| W06 | Operator-reported package build, locked check and manifest inspection passed. Package unavailable/disabled/unlisted. No live UI or audio validation. |
| W07 | Supported voice-session binding unavailable; no backend implemented. |

Historical references: [test results](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/TEST_RESULTS.md), [task handoffs](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/TASK.md), [archived status](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/STATUS.md), [archived implementation plan](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/IMPLEMENTATION_PLAN.md), [independent review](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/INDEPENDENT_REVIEW_2026-12-06.md), [external references](https://github.com/01M/sunbird/blob/2113f8970d9aec3e4a48608024fee520435e9332/docs/volume-booster/REFERENCES.md).

The clean branch's [67b71f5](https://github.com/01M/sunbird/commit/67b71f544bd0aae0afbc7927aa3ac047c31b2f73) adds a pure volume policy with five authored tests. It does not activate voice gain. Test execution and the current local Phoenix executable fingerprint remain unverified. The archive is evidence, not an instruction to repeat experiments or an active task queue.
