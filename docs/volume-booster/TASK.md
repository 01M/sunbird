# VB-W03: Prepare the existing read-only 2498 getter trial

State: ACCEPTED. Planning base: 0de30ec7 (VB-W02 accepted).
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

## Execution handoff, 2026-12-09

The clean experimental checkout fast-forwarded from `9bb5a3ef` to
`3dc487793bfdd72f3a4835460795cfb65c77cd8c` with
`git pull --ff-only fork experiment/volume-booster` (exit 0, fork
`01M/sunbird`). The checkout stayed clean through verification.

### Offline build

Windows x86-64, GNU stable (rustc 1.100.1, Cargo 1.100.1, MinGW GCC
16.2.0). In a build-only PowerShell process with no inherited
`SUNBIRD_VOLUME_*` entries, the following flags were set to `1`:

- `SUNBIRD_VOLUME_BOOST_TEST`
- `SUNBIRD_VOLUME_BOOST_MINIMAL`
- `SUNBIRD_VOLUME_SCOPE_SHADOW`
- `SUNBIRD_VOLUME_SCOPE_2498_SHADOW`
- `SUNBIRD_VOLUME_COMMAND_READ_PROBE`

All other VolumeBooster flags were unset. The fresh target's `wintools`
directory held the toolchain's self-contained `dlltool.exe` and
`C:/msys64/mingw64/bin/as.exe`. For this process only, `wintools`
and `C:/msys64/mingw64/bin` were prepended to PATH in that order.

```powershell
cargo +stable-x86_64-pc-windows-gnu build --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-vb-w03-getter-2498 -p phoenix-loader -p phoenix-inject
```

TESTED (build): exit 0 in 2m 27s. No dependency fetch or runtime tests.
The SHA-256 of `Cargo.lock` stayed
`8BE2A603BA36C52FFDFEEFFA6B52468EBE0F92ACFEAC34EE1682C011388E8589`.
The VB-W02 stock DLL and injector and the historical shadow DLL matched
their previously recorded hashes.

| Artifact path relative to the checkout | SHA-256 |
| --- | --- |
| `target-vb-w03-getter-2498/x86_64-pc-windows-gnu/dev-fast/phoenix.dll` | `90D1F1CC6A35BC94FBE00E2C5D12CE149B235F685B2AF5F236118F53D262CEB4` |
| `target-vb-w03-getter-2498/x86_64-pc-windows-gnu/dev-fast/phoenix-inject.exe` | `AFE1F2084971655A18D05C6B3FB7BEF1EEBCAEEABCE0FC9B5B48F3ACF0DC8329` |

### Readiness

| Check | Result |
| --- | --- |
| Reference executable | STATIC: `Get-FileHash -Algorithm SHA256` on the explicit `%USERPROFILE%\AppData\Local\DiscordPhoenix\app\Discord.exe` matched before and after the build: `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`. It was the sole known client executable in that app directory, and there was no packaging manifest. |
| Getter v4 | TESTED (syntax): PowerShell `Parser::ParseFile` returned zero errors. SOURCE: the script requires getter revision 2, shadow revision 1 with readiness true, and absent active and lifecycle revisions. `js/native.rs` registers the matching API under the flags above and checks shadow readiness before calling `client_commands::volume_read_probe`. The latter issues the named `local_volume` getter with no value argument, verifies account binding and accepts only finite numeric results in 0–200. |
| Shadow scope | SOURCE: the minimal install path uses the 2498 shadow checks. `volume_scope::observe_update` gates replacement on active mode, and the scoped replay path forwards the original input. The build omitted active, lifecycle, identity, route, outbound and incoming-name flags. |
| Research home | STATIC (metadata): `%LOCALAPPDATA%\DiscordPhoenix\sunbird-volume-boost-v5` exists as a separate directory and matches the home expected by v4. Its plugins directory contains one WASM file, `fakenitro.wasm`. The later trial must bind `PHOENIX_HOME` to this directory and confirm the plugin is inactive. Plugin settings were not read or changed. |
| Staging and competing modes | STATIC (point in time): `%LOCALAPPDATA%\Sunbird\discord` was empty, no named Discord or Sunbird process was observed, and `netstat -ano -p tcp` returned zero listeners on port 4242 (exit 0). Recheck staging and process state before the separately authorized launch. |
| Trial prerequisites | UNVERIFIED: actual DLL loading, locator readiness, named getter behavior and absence of competing runtime plugins. The later trial still requires two consenting, unmuted participants in one unchanged call, known original stock percentages, manual restoration and both restoration readbacks. |

Build provenance is recorded for the fresh diagnostic artifacts. No client
launch, attach, injection, debug endpoint call or getter execution occurred.
N2 remains open and N3 blocked.

## Planning acceptance

Accepted after reviewing cd382108 and its documentation-only diff from
3dc48779. Offline preparation meets the assigned scope. Build and hash
results are operator/Codex-reported, not independently rerun. Use the fresh
recorded artifacts rather than the historical unverified shadow DLL.
Live readiness is not established by this acceptance: recheck executable,
artifact fingerprints, staged updates and process state before launch;
confirm the isolated research home, inactive unrelated plugins and the
existing v4 readiness handshake before changing any volume. The operator
has reported readiness for the separate stock-only trial. Do not change
account or call during it; retain original percentages for manual recovery.
No extended values, active amplification or new research are authorized.
N2 remains open, N3 blocked. No further Codex assignment.

## Getter v4 live result — 2026-12-09

LIVE (operator-run; report and console reviewed, not independently executed).
Checkout reported as 5800aeb7; fresh VB-W03 artifacts from 3dc48779 and
matching artifact hashes reported before launch. The existing script ran
against the pinned 2498 executable, passed its runtime readiness handshake
(getter revision 2, shadow revision 1 ready, active/lifecycle revisions
absent), and completed all three stock-range phases. No rebuild reported.
Only sanitized numeric evidence is retained.

| Phase | UI A / B (%) | Raw A | Raw B | Result |
| --- | --- | --- | --- | --- |
| initial | 50 / 200 | 14.358729362487791 | 199.52622985839844 | PASS |
| A200 | 200 / 200 | 199.52622985839844 | 199.52622985839844 | PASS |
| B50 | 200 / 50 | 199.52622985839844 | 14.358729362487791 | PASS |

All six readings match the existing reference points within 0.001.
At each single-participant UI change, the other participant's getter result
was unchanged. UI values and runtime operation are operator-reported;
no independent launch-time artifact or unrelated-plugin audit occurred.

Restoration: the operator subsequently confirmed restoring both original UI
values manually, but submitted an empty confirmation rather than YES. The
JSON records operatorConfirmed=false, readbackMatchesOriginal=false,
status=unconfirmed. The script did not attempt the final readback and exited
with its expected restoration-not-verified exception. This is not a measured
restoration mismatch. Original raw values were not retained, so retrospective
automatic verification is impossible. The three-phase research result is
accepted as bounded evidence; the full v4 protocol is not accepted. Do not
repeat the entire trial just for the omitted confirmation; require verified
restoration before any later experiment for which it is an acceptance gate.
No evidence of extended gain/state, persistence, complete account isolation,
native merge, export containment or automatic rollback. N2 open, N3 blocked.

## Next checkpoint: integration design review

Documentation-only decision recorded in [STATUS.md](STATUS.md#integration-decision--2026-12-09-design-only). Native API is preferred for standalone delivery; Held/Tweak is a conditional fallback. No runtime changes or active Codex assignment. The next proposed task is bounded offline stand-in package/lifecycle validation, not a real-client prototype. Independent design review pending. N2 open, N3 blocked.
