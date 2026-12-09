# VB-W02: Restore the Windows laboratory baseline on Sunbird 0.8.0

State: ACCEPTED. Planning base: bfd9ae4 (upstream 14bc5ea integrated at 0ca4afe).
Read root and research AGENTS.md, STATUS.md, and relevant gates in
IMPLEMENTATION_PLAN.md. Prior accepted [VB-N26-03 and getter v4 handoff](https://github.com/01M/sunbird/blob/bfd9ae4e03660f949450dfb93763dac582f3fac0/docs/volume-booster/TASK.md).
The operator expects to be available for a separate voice test soon.

## Outcome

Establish a reproducible current stock Windows build and determine whether
the previously prepared read-only getter v4 trial can be resumed later.
Do not start that trial. This is a build/readiness task, not new reverse
engineering or a product implementation assignment.

## Execution

1. Verify the research checkout, fork remote and clean working tree;
   fast-forward only to the assigned branch. Record exact execution HEAD.
   Do not merge more upstream work, clean targets, reset or overwrite
   previous research artifacts. Check the explicitly selected local
   reference executable against the recorded 2498 SHA-256 in STATUS.md.
   Report mismatch or absence; do not install, update or downgrade the
   client. Ensure no experimental VolumeBooster build flags are inherited.
2. Run the existing stock scripts/volume-lab.ps1 status with the explicit
   ReferenceExe, then test and build using the documented -ReuseTarget
   option when the target marker is valid. Use the existing locked GNU
   dev-fast toolchain. Tests and builds remain offline. If the sole
   blocker is a missing locked dependency, one cargo fetch --locked
   --target x86_64-pc-windows-gnu with the existing GNU toolchain and
   configured sources is authorized; verify Cargo.lock and tracked files
   are unchanged. Retry only the blocked step once after a successful
   fetch. No dependency upgrades, alternative sources, toolchain changes
   or disabling security checks. If another blocker occurs, report it.
3. Record the test count and exit codes, exact source revision and hashes
   of newly built stock artifacts. The stock DLL is not a getter-only
   diagnostic artifact. Check the existing getter v4 PowerShell script
   using the PowerShell parser without executing it; report any parse
   errors. Review its original-value restoration and failure handling
   against the existing handoff. Inventory whether a previous diagnostic
   artifact has sufficient recorded build provenance for later reuse.
   Do not compile new diagnostic variants, launch, attach, or run the
   getter. If its provenance or compatibility is uncertain, report it
   as unverified. Separate participant availability and any future
   diagnostic build/launch decision from this task.
4. Return a short readiness matrix: stock build, reference executable,
   getter script syntax, diagnostic artifact provenance, and outstanding
   prerequisites. Include only sanitized results, no account IDs,
   session data, raw payloads or credentials.

## Scope and stop

- No native writes, amplification, account changes, Discord requests,
  runtime diagnostics, client launch, new locators or new scans.
- No Native API migration, new storage, UI, transport or CI work.
- No source changes except a minimal, clearly justified ordinary
  build-system compatibility repair if necessary; stop for review if
  a change touches native runtime behavior, dependency versions,
  lockfile or test semantics. Do not mask failures or weaken tests.
- Update TASK to REVIEW with the actual results and STATUS for durable
  facts only. Preserve older evidence through the pinned handoff.
  Commit focused changes and push only to experiment/volume-booster.
  Stop even if all checks pass. N2 open, N3 blocked. No live test or
  subsequent task authorized by this assignment.

## Execution handoff, 2026-12-09

The clean research branch fast-forwarded from `0ca4afe7` to execution HEAD
`1d46d9090aacd18f966b39d39ed0f2104047f310` with
`git pull --ff-only fork experiment/volume-booster` (exit 0, fork
`01M/sunbird`). Windows x86-64, GNU stable (rustc and Cargo 1.100.1),
dev-fast, stock flags. No inherited `SUNBIRD_VOLUME_*` entries.
The checkout stayed clean through verification. Cargo.lock SHA-256 stayed
`8BE2A603BA36C52FFDFEEFFA6B52468EBE0F92ACFEAC34EE1682C011388E8589`.
No dependency fetch was needed.

| Check | Result |
| --- | --- |
| Stock workflow | TESTED: `pwsh -NoProfile -File scripts/volume-lab.ps1 status -ReferenceExe <explicit path below>` accepted the existing stock target marker (exit 0). The same wrapper's `test -ReuseTarget` passed 18 `volume_route_origin::` tests (0 failed, 151 filtered, exit 0). `build -ReuseTarget` built phoenix-loader and phoenix-inject (exit 0). Both Cargo steps used `--locked --offline`. |
| Reference executable | STATIC: `Get-FileHash` on the explicitly selected `%USERPROFILE%\AppData\Local\DiscordPhoenix\app\Discord.exe` matched Phoenix 2498 before and after the stock workflow. SHA-256 `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`. |
| Getter v4 | TESTED (syntax): PowerShell `Parser::ParseFile` on `scripts/volume-command-read-2498.ps1` returned zero errors. SOURCE: both original stock values must be read successfully before any change prompt. The phase block enters manual UI restoration on success or error. Operator confirmation and both readbacks within 0.001 of the originals are required. The report retains restoration status without original values or IDs. Abrupt termination or unavailable participants can prevent verification and leave manual restoration pending. |
| Diagnostic artifact | UNVERIFIED: `target-scope-2498-shadow/dev-fast/phoenix.dll` exists (SHA-256 `6887361A1B9488B59D76F66873A9F79913FA4E2DC7115BA59353E206A36CD7AF`). The historical revision 2 readback in [TEST_RESULTS.md](TEST_RESULTS.md#build-2498-named-getter-revision-2--91dbb106) supplies no hash or build record tying it to this file. The newly built stock DLL is not eligible. |
| Trial prerequisites | Pending: establish diagnostic DLL provenance and compatibility (getter API 2, shadow 1 ready, active/lifecycle absent), isolated research home, no staged update or competing diagnostics. Separately confirm two consenting participants in the same call, both unmuted, with original UI percentages known and an unchanged account and call for the trial. That trial and any diagnostic build or launch require separate authorization. |

Stock output directory: `target-volume-lab/x86_64-pc-windows-gnu/dev-fast/`.

| Artifact | SHA-256 |
| --- | --- |
| `phoenix.dll` | `F6B694DADC08DD939365FD54CE856C146A76F1634E46631436B4A2242F2C30B0` |
| `phoenix-inject.exe` | `C844270593792E135BCE3718770FACE9AA9C2DF24C81C230AB5906C08C810887` |

The current stock baseline is verified offline. Getter v4 is syntax-checked
and source-reviewed, with live readiness pending a proven diagnostic DLL
and the operator prerequisites. No client launch, attach, diagnostic build,
getter execution or subsequent task. N2 open, N3 blocked.

## Planning acceptance

Accepted after reviewing the published report at 9bb5a3ef and its diff from
1d46d909. Only TASK and STATUS changed. Windows execution is Codex-reported,
not independently rerun. Stock baseline restoration meets VB-W02's scope;
no dependency fetch or source repair was needed. Getter v4 syntax and
restoration design are reviewed, not live-validated. The old shadow DLL
remains unverified and is not approved for reuse. Do not repeat the stock
build without a source or environment change. Next, when the operator is
ready for the trial, establish a reproducible compatible diagnostic build
and isolated test environment in a separately scoped preparation step.
No launch or extended-value test is authorized by this acceptance.
N2 remains open; N3 remains blocked.
