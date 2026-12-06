# VB-W01 — Local workflow bootstrap

State: REVIEW. Owner: ChatGPT for handoff review.
Base: ad00d3ec30dfd4aa7fd401ef11ad494bf321121f (workflow reset).
Product work remains paused pending review.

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

## Handoff

VB-W01. Clean `experiment/volume-booster` fast-forwarded from `73ba1e7`
to `ad00d3e` from `fork` (`01M/sunbird`). Review head is the commit containing
this handoff. Changes cover `scripts/volume-lab.ps1`, its README usage, this
handoff and the verified baseline in STATUS.

### Workflow checks

- TESTED on Windows x86-64, source `ad00d3e` with wrapper and README edits.
  PowerShell `Parser.ParseFile` returned zero errors. `test -Plan` and
  `build -Plan` each exited 0 in an isolated fixture whose paths, file sizes
  and modification timestamps were unchanged.
- TESTED with `pwsh -NoProfile -File scripts/volume-lab.ps1 status` and
  `status -ReferenceExe <path>`. Exit 0 for both missing and mismatched
  synthetic references. The mismatch reported the computed hash and left the
  fixture hash unchanged. The sandbox default LocalAppData path reported
  missing. With the installed `DiscordPhoenix/app/Discord.exe` supplied
  explicitly, the on-disk SHA-256 matched the Phoenix 2498 reference
  `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`.
- TESTED in isolated fixtures. A malformed Cargo manifest propagated Cargo
  exit 101 through `test`. An inherited synthetic `SUNBIRD_VOLUME_*` flag
  exited 1 before target creation and left the caller's flag intact.
  `build -ReuseTarget` on an unmarked target exited 1 and preserved the
  synthetic DLL's hash.

### Stock GNU tests and build

- TESTED with Rust 1.100.1, Windows GNU x86-64, using the dedicated ignored
  `target-volume-lab` directory. Cargo compiled the unchanged v0.7.0 Rust
  source at `ad00d3e`. `pwsh -NoProfile -File scripts/volume-lab.ps1 test`
  exited 0 with 11 passed, zero failed or ignored, 119 filtered out.
- TESTED after the suite passed. `pwsh -NoProfile -File scripts/volume-lab.ps1
  build -ReuseTarget` exited 0 in 17.33 s and produced `phoenix.dll` and
  `phoenix-inject.exe` in the dedicated GNU dev-fast output.

```powershell
cargo +stable-x86_64-pc-windows-gnu test --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-volume-lab -p phoenix-runtime-desktop --lib volume_route_origin::
cargo +stable-x86_64-pc-windows-gnu build --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-volume-lab -p phoenix-loader -p phoenix-inject
```

The wrapper passes the absolute target path. Builds use cached dependencies
and stock VolumeBooster flags.

### Scope and handoff

SOURCE review covered the action allowlist, Cargo argument construction, exit
propagation, explicit target reuse and stock flag guard. Existing research
targets were left in place. No Discord launch, install, update, process
inspection, account action or live validation occurred. N1/N2/N3 gates are
unchanged. After review acceptance, the recommended task is N2.6 offline
final-body containment with a local test sink.
