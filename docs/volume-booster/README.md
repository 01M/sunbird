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
Workflow bootstrap accepted; see TASK for the current product task.

## Local offline workflow

From the repository root in PowerShell 7 on Windows x86-64:

```powershell
./scripts/volume-lab.ps1 status
./scripts/volume-lab.ps1 test -Plan
./scripts/volume-lab.ps1 test -ReuseTarget
./scripts/volume-lab.ps1 build -ReuseTarget
```

Use `status -ReferenceExe <path>` to check a different on-disk executable.
The SHA-256 comparison is read-only. Missing and mismatched references are
reported in status and do not block offline tests. `-Plan` prints the Cargo
command for test or build without invoking it or creating its target.

Test and build use the installed GNU toolchain and cached Cargo dependencies
in locked offline mode. They reject inherited `SUNBIRD_VOLUME_*` variables
and report the dedicated `target-volume-lab` directory. Add `-ReuseTarget`
on subsequent test or build runs to select that directory after checking its
stock marker (not an artifact attestation). Omit it on a fresh directory.
Use an explicit reference executable when fingerprint matters. The build compiles the loader and injector only.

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
| Independent review (2026-12-06) | [Engineering assessment and proposed next steps](INDEPENDENT_REVIEW_2026-12-06.md) (dated, non-authoritative) |
| Research history | [Research history](RESEARCH_HISTORY.md), [native-first plan checkpoints](PLAN_CHECKPOINTS.md) |
| Superseded designs | [Architecture](ARCHITECTURE.md), [historical roadmap](ROADMAP.md), [hybrid plan archive](IMPLEMENTATION_PLAN_HYBRID_ARCHIVE.md) |

Use the active plan for execution, not historical next-step instructions. Preserve evidence and keep future upstream submissions focused; this research library is not a PR payload.
