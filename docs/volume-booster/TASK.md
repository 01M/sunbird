# VB-W01 — Local workflow bootstrap

State: READY for Codex. Owner: local Codex once the operator starts the task.
Base: current experiment/volume-booster head, including workflow reset.
No concurrent writer on the branch. Product work paused for this task only.

## Outcome

Make routine offline work executable locally with one reusable command and
one concise handoff, instead of asking the operator to copy individual commands
and reports. Keep existing research tools and validated artifacts intact.

## Scope

Read root AGENTS.md, this directory's AGENTS.md, STATUS.md, and the relevant
implementation-plan constraints. Check branch, HEAD, worktree and remotes first.
Do not reset, stash, clean or overwrite any local modifications. Fast-forward
only when clean, or stop and report conflicts. Inspect scripts/dev.ps1,
existing volume scripts, Cargo configuration and Windows build conventions
before implementing anything.

Implement scripts/volume-lab.ps1 as a narrow offline entry point. Prefer existing
commands over duplicated logic. Initial actions: status, test, build and a
dry-run/plan mode. Use the existing GNU toolchain on this Windows machine.
Status reports current commit, branch, dirty flag, tool availability, expected
vs actual reference fingerprint (missing/mismatch is a status, not permission
to launch), and existing compatible build locations. No raw environment dump,
account data or process memory. Test runs the existing volume_route_origin::
suite with --locked --profile dev-fast; build runs only the loader/injector
build, with no install or launch. Default to stock compile flags (clear or
reject experimental flags without silently modifying the operator's shell).
No generic arbitrary command runner, runtime injection, automatic updates,
network capture, account actions, or deletion.

Reuse a compatible existing Cargo target for ordinary offline builds only
when explicitly selected and provenance can be checked; otherwise use a new
dedicated target-volume-lab directory. Do not overwrite any previously verified
experimental DLL or injector. Explicitly report target and flags. Test/build
failure must be nonzero and stop dependent commands. Report what actually ran;
do not infer a test pass from a build. No new dependencies or CI changes in
this task. Keep scope small; do not migrate all 50 historical scripts.

## Acceptance

- PowerShell parse and dry-run checks succeed; dry-run performs no build,
  client launch or file mutation. Status succeeds or reports a precise blocker.
- Verify nonzero failure behavior with a safe synthetic/mock command or an
  isolated temporary fixture, not a real client. Demonstrate missing/mismatched
  reference handling without editing the installed binary.
- Run the existing 11-test suite on current v0.7.0 source, if local toolchain
  prerequisites are available; report exact commands, counts and exit codes.
  Optional build only if tests pass and it adds value. Do not rebuild old
  diagnostic modes, install, launch, or perform a live trial.
- Source changes limited to the wrapper, narrowly scoped tests if needed,
  and a short usage section in this README or an existing workflow document.
  No VolumeBooster functional changes. Review diff and git status before
  committing; no generated artifacts or private logs.
- Update this task state to REVIEW with the evidence summary below. Keep
  STATUS.md changes limited to new verified baseline facts. Commit focused
  changes. Push only if the operator authorizes this exact research branch.
  Stop at handoff; do not start N2.6 or modify upstream/main.

## Handoff (fill with actual results)

Task / base / head / branch:
Files changed:
Checks run (command, source revision or dirty-tree marker, exit, counts):
Checks not run / blockers:
Safety review / limitations:
Next recommended task:
