# VolumeBooster research instructions

Follow the repository-root [AGENTS.md](../../AGENTS.md) and [CONTRIBUTING.md](../../CONTRIBUTING.md). These instructions specialize the experimental branch; they do not replace upstream rules.

## Resume work

- Start with [README.md](README.md), then [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md), especially Current execution order. The plan is authoritative; historical notebooks are evidence, not task lists.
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
