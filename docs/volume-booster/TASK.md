# VB-W04: Validate the standalone Native API contract

State: READY. Planning base: 93fa80f4b39113f680b933efff4194163d84eb1d.
Architecture decision accepted by operator after independent review reported
without objections. Prior [Getter v4 handoff and evidence](https://github.com/01M/sunbird/blob/93fa80f4b39113f680b933efff4194163d84eb1d/docs/volume-booster/TASK.md)
is immutable; three phases passed, restoration readback not performed.
Native API selected for delivery; N2 open, N3 blocked.

## Outcome

Build a minimal standalone, non-audio test plugin exercising the documented
Native API contract using only synthetic data and a benign native library.
Determine what is demonstrable offline, what the supported API refuses, and
what must wait for an explicitly authorized real-client lifecycle check.
This is not a VolumeBooster audio prototype.

## Execution

1. Read both AGENTS.md files, STATUS.md, this TASK, and the relevant plan
   gates. Verify clean branch and expected fork, fast-forward only. Use
   existing locked toolchain and local dependencies. Keep existing research
   builds and homes intact. No client launch, install, update or attach.
2. Reuse the repository's existing SDK plugin packaging pattern and published
   WIT interface (wit/native.wit). Use a small unlisted diagnostic under
   diagnostics/volume-native-contract (or the existing diagnostic layout if
   necessary; explain choice). Keep it independent of production runtime
   changes. A minimal library and plugin should expose only a benign fixed
   status/echo operation with synthetic bytes and ordinary documented
   initialization and cleanup where applicable. No hooks, process-memory
   operations, locator scans, audio state, real account data, network
   interception, debug shell, early-start experiments or elevated permission
   tricks. No new framework, third-party dependencies, publishing or
   preapproved consent. No synthetic consent state in a real client home.
   Build/package locally using the supported SDK. If an actual contract
   operation requires a live host or a published HTTPS artifact, leave that
   case pending rather than bypassing the supported interface.
3. Run the existing targeted native runtime tests (native.rs currently has
   two consent-format tests) and the minimum local fixture checks needed to
   verify the diagnostic artifacts and benign library contract. Prefer
   existing unit test machinery; if it cannot exercise the host path, do
   not create a replacement host or claim an end-to-end pass. Reuse existing
   toolchain/locked dependencies and a separate target directory if needed.
   Note that stand-in-demo is Unix-only and exercises gateway frames, not
   the Windows native-plugin lifecycle. Do not port it or build a large
   new harness for this task. Stop on dependency/toolchain blocker, report
   the exact failure rather than fetching or installing without approval.
4. Report each of these separately: plugin package/manifest compatibility,
   benign library build and local operation, consent-format tests, actual
   approval/denial and SHA-256 enforcement, unsupported configuration
   refusal, ordinary native call, plugin disable/reload/uninstall, resource
   cleanup, Safe Mode and restart. Use TESTED only for actual executed
   cases, SOURCE for source-reviewed behavior, UNVERIFIED for host behavior
   not exercised. A local library test is not a Sunbird native.call test.
   No inference from compilation or source alone to real-client lifecycle,
   audio restoration or complete containment.
5. Update TASK to REVIEW with exact paths, commands, actual counts, exit
   codes, artifact hashes where applicable, minimal diff and blocker
   matrix. Append durable evidence to TEST_RESULTS and update STATUS only
   for material changes. Commit/push experimental branch only. Stop for
   independent review. No production changes, new reverse engineering,
   transport work, Held/Tweak implementation, volume experiments or N3.

## Acceptance and stop condition

A small buildable local diagnostic package using documented SDK/Native API,
a benign synthetic library, actual targeted test results or exact blockers,
and a distinction between isolated and live-only cases. If the supported
interface cannot deliver a required property, name the specific missing
contract; do not broaden the research. A separate live trial, if needed, is
not authorized here. No claims of native audio state restoration or
standalone release readiness. The next decision is whether the documented
package and lifecycle contract is sufficient for the next bounded native
voice design step; the existing N1/N2/N3 safety gates remain unchanged.
