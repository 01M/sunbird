# VB-W03: Prepare the existing read-only 2498 getter trial

State: READY. Planning base: 0de30ec7 (VB-W02 accepted).
Prior [VB-W02 acceptance and report](https://github.com/01M/sunbird/blob/0de30ec7e6fa31b2beda49c2ac41eb4c0cbd2740/docs/volume-booster/TASK.md).
The operator reports readiness for the pending trial. This assignment covers
offline preparation only; it does not authorize launching the client or
running the trial.

## Outcome

Produce a fresh, reproducible diagnostic build for the existing stock-range
getter v4 experiment, or report a concrete compatibility blocker. Preserve
the verified stock artifacts, prior diagnostic builds and all research.
Do not promote the existing unverified shadow DLL to a trusted artifact.

## Scope and acceptance

1. Fast-forward the clean experimental checkout from fork; record HEAD.
   Read both AGENTS.md files, STATUS.md, and the relevant plan gates.
   Verify the explicit local Phoenix executable against the reference
   2498 SHA-256. No update, downgrade or installation. Verify the current
   source's existing read-only/shadow configuration and its compatibility
   with the existing getter script. Do not invent a new diagnostic mode,
   add instrumentation, or enable any active amplification, writes,
   additional tracing or transport experiments. If read-only behavior
   cannot be established from the existing configuration, stop.
2. Use the already verified GNU stable dev-fast toolchain and locked
   dependencies, offline. Compile only the existing eligible diagnostic
   configuration in a fresh dedicated target directory, separate from
   target-volume-lab and all historical targets. Record the exact
   configuration, toolchain, commands, exit codes, revision and DLL/injector
   SHA-256. Scope environment changes to this build. No dependency or
   lockfile changes, no new tools, no cleanup of other target directories.
   Stop on build failure or incompatibility; do not broaden the task.
3. Check readiness for the later authorized operator trial: existing
   read-only getter script revision 4, its expected runtime revision and
   readiness checks, isolated research home, correct executable and
   absence of staged updates and competing diagnostic modes. Inspect
   only non-sensitive configuration and artifact metadata; do not read,
   print or save credentials, tokens, private data or account IDs.
   Do not launch, attach, inject, invoke debug endpoints, change
   application settings, or execute the getter. Report prerequisites
   that require the operator or a live check separately as pending.
   No assertion of live compatibility from build success.
4. Update TASK to REVIEW with the actual results and STATUS only for
   durable facts. Include the exact artifact paths and hashes, a concise
   readiness matrix and any blockers. Commit and push only to the
   experimental branch. Stop. No new code, no additional reverse
   engineering, no Native API migration, no extended-value experiments.
   N2 stays open; N3 stays blocked.

The subsequent A/B trial remains separate: two consenting participants,
known original stock percentages, neither muted, manual restoration and
readback as in the existing v4 protocol. The operator must remain able to
restore the original values even if the script or client stops. Do not
perform this trial as part of VB-W03.
