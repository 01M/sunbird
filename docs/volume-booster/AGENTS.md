# VolumeBooster research instructions

Follow the repository-root [AGENTS.md](../../AGENTS.md) and [CONTRIBUTING.md](../../CONTRIBUTING.md). These instructions specialize the experimental branch; they do not replace upstream rules.

## Resume work

- Start with this file, [STATUS.md](STATUS.md), [TASK.md](TASK.md), and the relevant gates in [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md). README is an index, not another status source. Historical notebooks are evidence, not task lists. Read only the sections needed for the task.
- Native First: prefer native UI, state, storage and audio path. The hybrid preference/transaction/coordinator/storage models are frozen fallback research. Do not develop or promote them without a demonstrated native failure and a documented decision.
- Consult [REFERENCES.md](REFERENCES.md) for pinned external sources and limitations. Third-party implementations are comparisons, not evidence of official Phoenix internals; do not add dependencies or execute new tools merely because they are listed.
- Check current branch head, relevant source and executable fingerprint before new native experiments. Do not silently update the client or reuse old RVAs as production locators.
- Do not repeat completed experiments without a new discriminator. Prefer one bounded diagnostic with a clear question, expected evidence and stop condition.
- Keep N3 blocked until the relevant N1 and N2 gates are satisfied. No above-stock native writes on a connected real account before outbound containment and rollback are established.

## Evidence and repository hygiene

- Distinguish observed, inferred, synthetic, source-reviewed and untested results. A build or fixture pass is not live native validation.
- Record new results in the appropriate evidence notebook and test results; keep the active plan and README status concise. Preserve previous evidence and failed experiments.
- Follow upstream privacy rules: no credentials, private payloads, account IDs, raw caches, screenshots, proprietary binaries or recordings in commits. Use only sanitized aggregates and synthetic fixtures.
- Diagnostics remain separate from production plugins. Commit the standalone diagnostic workspace's actual Cargo-generated lockfile; do not hand-construct it. Keep build artifacts and local reports ignored.
- Do not alter upstream main, force-push research history, publish releases or submit an upstream PR without explicit authorization. A clean focused review branch belongs to N5.

For runtime changes outside this documentation directory, explicitly consult this file and the root instructions first. Keep routine documentation maintenance separate from experiments.

## Agent handoff

- One writer per research branch. ChatGPT owns planning/review and publishes a
  single active TASK; local Codex owns implementation and local verification
  while that task is active. The operator transfers ownership by starting the
  task or reporting completion. No direct agent-to-agent channel is assumed.
  Do not change the same branch from another agent while Codex is working.
- Start clean or stop with an explicit conflict report; verify branch/HEAD and
  expected remote. Fast-forward only. No force, destructive cleanup, automatic
  launch/update, or upstream changes. Local commits/push only as authorized.
- Every task states outcome, scope, acceptance and stop condition. Batch related
  operations. For research, explain which result changes a decision; stop when
  evidence is inconclusive rather than following arbitrary helpers.
- Evidence tags: SOURCE (read source), STATIC (binary observation), TESTED
  (executed tests with scope), LIVE (observed client behavior), INFERRED,
  UNVERIFIED. Operator-reported results are labeled as such. Record command,
  revision, environment/fingerprint where applicable, actual exit and counts.
  Never claim execution because a command was authored, or a test because a
  build passed. If evidence is absent, mark it unverified.
- Update TASK at handoff, STATUS only when durable facts/gates change, and
  detailed research logs only for substantive results. Do not create a new
  notebook per small action. Keep historical paths stable.
- Review diff independently in a fresh context before accepting a substantive
  change. Reviewer checks task acceptance, safety, evidence provenance and
  regressions; does not silently edit the implementation. A second context
  is not proof of a separate agent unless one actually executed.
- User input is needed for product decisions and authorized live testing,
  not routine offline commands. Never weaken N1/N2/N3 gates to reduce friction.
