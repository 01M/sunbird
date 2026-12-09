# VB-W02: Restore the Windows laboratory baseline on Sunbird 0.8.0

State: READY. Planning base: bfd9ae4 (upstream 14bc5ea integrated at 0ca4afe).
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
