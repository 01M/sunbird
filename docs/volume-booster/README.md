# Phoenix VolumeBooster

Experimental native per-user and eventual per-stream volume extension for
Discord Phoenix through Sunbird. Behavioral reference:
[Vencord VolumeBooster](https://github.com/Vendicated/Vencord/tree/main/src/plugins/volumeBooster).
Research only, Windows x86-64. Native First; not a released plugin.

## Start here

| Active document | Role |
| --- | --- |
| [AGENTS.md](AGENTS.md) | Research and handoff rules (also read root AGENTS.md). |
| [STATUS.md](STATUS.md) | Current verified evidence, blockers and baseline. |
| [TASK.md](TASK.md) | Single current executable task and acceptance. |
| [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) | Architecture and N0–N5 gates. |

Local Codex works from TASK.md; ChatGPT reviews results and defines the next
task. Do not run old commands from the archive merely because they exist.
Current workflow task: local offline bootstrap. See TASK for exact scope.

## Research library

| Topic | Document |
| --- | --- |
| N1 native sites | [Native site crosswalk](NATIVE_SITE_CROSSWALK.md) |
| N2 state and synchronization | [Native state trace](NATIVE_STATE_TRACE.md) |
| Reference behavior and protocol | [Reference implementation](REFERENCE_IMPLEMENTATION.md), [external references](REFERENCES.md) |
| Upstream and prior art | [Upstream audit](UPSTREAM_AND_PRIOR_ART.md) (dated snapshot) |
| Earlier native transport | [Transport](TRANSPORT.md), [reverse engineering](REVERSE_ENGINEERING.md), [discovery index](DISCOVERY_INDEX.md) |
| Original selected evidence | [Binary evidence](BINARY_EVIDENCE.md), [v4 numeric trace](TRACE_V4.md) |
| Development and reproduction | [Development](DEVELOPMENT.md), [reproduction archive](REPRODUCTION.md) |
| Research history | [Research history](RESEARCH_HISTORY.md), [native-first plan checkpoints](PLAN_CHECKPOINTS.md) |
| Superseded designs | [Architecture](ARCHITECTURE.md), [historical roadmap](ROADMAP.md), [hybrid plan archive](IMPLEMENTATION_PLAN_HYBRID_ARCHIVE.md) |

Use the active plan for execution, not historical next-step instructions. Preserve evidence and keep future upstream submissions focused; this research library is not a PR payload.
