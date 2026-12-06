# Volume Sync Probe instructions

Read the root [AGENTS.md](../../AGENTS.md) and the project-specific [research instructions](../../docs/volume-booster/AGENTS.md).

This isolated workspace is a temporary passive diagnostic, not the production VolumeBooster. The [active plan](../../docs/volume-booster/IMPLEMENTATION_PLAN.md) controls whether a new diagnostic is justified. Keep scope and permissions narrow. No synthetic account requests, rewrite, raw payload logging or separate persistence. Any broader field inspection or permission requires a separately agreed scope.

Keep fixtures synthetic. Track actual Cargo-generated Cargo.lock at this workspace root; use the pinned toolchain and avoid opportunistic dependency updates. Keep target, out and all real reports untracked. The standalone Rust tests and fixture validator are offline checks, not evidence of native sync containment or persistence.
