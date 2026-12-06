# VB-N25-01 — Native owner and retention discriminator

State: ACCEPTED. Execution base: 2c4f634 (fast-forward from 80c7810).
One writer, research branch.
Read root and research AGENTS.md, STATUS.md, relevant N1/N2/N3 constraints.
Previous [ownership handoff](https://github.com/01M/sunbird/blob/80c7810b77b4a6fd7d2f7d57f0e92ca23389ea12/docs/volume-booster/TASK.md).

## Decision

Return to the native state owner, not another synthetic transport model.
Determine whether the already mapped local_volume getter, mutation context
and deferred readback can be tied to the same account-scoped state, and
identify the smallest controlled retention check that would distinguish
native local retention from server reload. If evidence does not establish
ownership, report the exact missing edge and stop. No presumption that
a context resolver establishes account identity or disk persistence.

## Scope

Read the relevant sections of NATIVE_STATE_TRACE.md, NATIVE_SITE_CROSSWALK.md,
TRANSPORT.md and existing local static reports (if available). Review the
actual read-only named local_volume command path and identity/foreground
checks in the repository. Distinguish the caller's supplied account ID,
the client selected by dispatch, and the resolved native audio context.
The main_account fallback in runtime/store.rs is not write authorization.
Do not repeat the cache census, route/response capture, incoming-name
series or generic setter/map/async helper scans.

On the exact reference Phoenix 2498 on-disk executable, first verify
SHA-256 against STATUS. Use only the existing read-only sigscan and already
recorded call edges. Known anchors: afb3260, ac05650, ac96f10, b06f930,
shared context resolver b85e380, getter c867e10, writer family b8ac840.
The actual account/context selection is the question, not another volume
scalar trace. Reuse earlier full bodies where present. If not already
captured, inspect at most the single b85e380 body, only after confirming
exact PE function start and a bounded decode (max 4096 bytes/900 instructions).
No recursive helper analysis, new hooks, binary modifications, process
memory inspection or broad string searches. If the body exceeds the cap,
hash mismatches, or context ownership remains ambiguous, report that rather
than enlarging the capture. Verify fingerprint again after static work.

## Acceptance

- Give a compact dataflow table from account/client selection through
  context resolution to getter and known writer/readback paths. For each
  edge cite repository source or exact observed instruction/RVA and mark
  SOURCE, STATIC, LIVE, INFERRED or UNVERIFIED. Identify distinctions
  between voice and stream and whether ownership can actually be established.
- Explain what existing stock retention reports do and do not establish.
  Provide one operator-controlled stock-only retention protocol with
  explicit prerequisites, original-value restoration, normal client
  startup, bounded actions, no sensitive outputs, and discriminating
  expected observations. Distinguish simple online restart retention
  from local-vs-server persistence: if a safe supported way to distinguish
  them is not established, say so. No forced offline startup, account
  switching, network manipulation, real cache value queries or account
  changes by the agent. Do not execute the protocol in this task.
- Identify which result would change A/B feasibility, and what would justify
  a later narrow native experiment versus stopping. Do not propose separate
  storage solely from an unknown. Do not infer export containment from
  offline RawBytes tests. Native cleanup, all export paths, incoming merge
  and rollback remain prerequisites for above-stock writes.
- Record actual commands, exit codes, exact source revision and binary hash,
  skipped checks and limits. If no new static evidence is necessary or
  available, a source/evidence-based blocker report is a valid result.
  No Rust rebuild, CI change or new test-only model required.

Update TASK.md to REVIEW and STATUS only for durable facts; add a concise
evidence note to the existing native trace only if substantive new evidence
was found. No new standalone notebook or script for a single inspection.
Commit focused changes, push only to the authorized research branch, stop.
No live trial, no injection, no extended native write. N2 open, N3 blocked.

## Implementation handoff

The shared resolver returns the caller-supplied context pointer unchanged.
For the same native client instance and unchanged slot, the named voice getter
and deferred scalar source therefore read the same context and lookup. The
writer takes the same client-relative route into its guarded context, but
the evidence does not establish account ownership or the lifetime of that
context. N2.5 remains open.

| Edge | Evidence and limit |
| --- | --- |
| Caller account → dispatched client | SOURCE. The [research-only Windows x64 entry](../../crates/runtime-desktop/src/js/native.rs#L366) requires the read-probe build flag and ready 2498 shadow mode. [The probe](../../crates/runtime-desktop/src/client_commands.rs#L345) accepts separate canonical account and target IDs, rejects self-targets, requires one retained client whose own `get_state.ok.user.id` matches the supplied account, and dispatches `local_volume` with only the target ID on that exact Arc. It rechecks identity, preference presence/match and the retained set before and after the call. A missing preference key is allowed, but an unreadable or malformed file or a mismatched key fails. This path does not check the composer’s `ON_SCREEN` client or hold an atomic foreground/session guard. [General dispatch](../../crates/runtime-desktop/src/client_commands.rs#L169) has cached main-account, composer and newest-client choices, and [store selection](../../crates/runtime/src/store.rs#L116) may fall back to another cache. Neither provides write authorization. |
| Named getter → voice context → keyed value | STATIC. The recorded polls call `afb3260` at `a4e8ad8` and `a91abc8`. At `afb327b..afb3294` it takes `S = [[client]+0x6f0]+0x10` and calls `b85e380`; `afb3299..afb32a4` adds 0x10 to the returned pointer and passes that state and the target to `c867e10`. The latter reads state+0x670’s keyed map, returns bucket+0x10 as f32 at `c867f1e`, and defaults to 100. Prior LIVE stock readbacks corroborate voice scalar semantics. |
| Resolver input → returned context | STATIC (new). `b85e39e` saves S in RSI, `b85e3bc` calls `00b1c60` with S and a caller descriptor, `b85e3db` performs a guarded atomic state transition on S, and `b85e3e2` checks S+0x6070. The return at `b85e438..b85e44b` stores S itself in out+0 and copies guard data to out+8/+0x18. No account ID comparison or alternate returned context pointer is visible in this body. Helper semantics remain unverified. |
| Named mutation → guarded context → writer | STATIC. `afb56fa..afb56fd` forwards the client wrapper to `ac96f10`. `ac96f46` dereferences it, and `ac96f71..ac96f96` derives the same S, calls `00b1c60` with mutation mode 2, and attempts its own guard acquisition. `ac9707a..ac970a0` passes context and the tagged callback to `b463bb0`. The recorded callback table leads to `ae53730`, which calls `b8ac840` at `ae5376e` on temporary state. `b463c76..b463caa` passes the original state’s +0x670 map and the temporary map to `c8dc690`. INFERRED. The same client-relative region and compatible map layout tie the paths structurally. Publication of the temporary value into the particular live getter map remains unverified. |
| Mutation follow-up → deferred scalar and user record | STATIC. `afb3bd4` calls `ac05650`. Its `ac0566e..ac056a4` derives S, resolves it and reads the same keyed lookup on S+0x10. The scalar is captured at task+0x1e8 before scheduling at `afb3cf3`. The separate conditional user branch `afb5a5e → b06f930` resolves S at `b06f98c`, then forwards a context/target/scalar/flag record at `b06fb4d`. Neither edge identifies serialization, disk lifetime or eventual execution order. |
| Voice → stream applicability | LIVE. Stock settings-proto/1 observations found field 16 with both user and stream map representations. STATIC. The mapped named getter takes a user ID, and the 2498 crosswalk leaves the alternate stream state/control path open. Stream key, getter/writer parity, independence and ownership are UNVERIFIED. |

The missing ownership edge is the provenance and lifetime of the pointer
stored at `[*client+0x6f0]` relative to the account/session that `get_state`
identifies. The slot could only serve as an ownership discriminator if its
binding and reuse across accounts and session generations were established.
The guards and matching field offsets establish neither that binding nor
the eventual write publication. Stop at this edge without following helpers.

### Stock retention control (operator only, unexecuted)

Use the reference build in ordinary stock Phoenix with experimental patches
disabled, the same signed-in account and one consenting voice participant.
Arrange for the same participant to be available after restart. Read the
original native voice UI percentage. Choose one distinguishable stock
setting (50%, or 100% if already 50%), reopen the menu once to confirm it,
then allow a short normal processing interval. Fully quit through the normal
UI, including the tray, start normally online once and rejoin the same
participant. Read the value once after normal startup and voice readiness.
Restore the original percentage through stock UI and verify it once. If
startup, identity or participant continuity fails, stop and restore as soon
as the same account and control are available. Report only UI percentages,
whether startup was normal online, and whether restoration was confirmed.

Seeing the marker after restart establishes online stock restart retention
for this trial. Seeing the original or another value shows the marker was
not retained under these conditions, with startup, reload and overwrite
still possible explanations. The earlier operator report was from prior
stock Phoenix use, and the Vencord report concerns another client. Neither
identifies a Phoenix local persistence source or a controlled 2498 result.
Stock HTTP success and both map shapes show a potential server contribution.
A local-vs-server discriminator would need provenance of the same keyed
value before any server apply, or direct evidence of a server apply supplying
it. No supported safe observation of that ordering is established. This
control uses no offline startup, account switching, network manipulation,
cache reads or diagnostic capture.

### Decision and verification

A and B both need an account/session-bound commit/readback and a lifecycle
that preserves the intended value. If that is established and a specific
downstream cap alone blocks correct gain, a later narrowly scoped experiment
could distinguish A (native gain path) from B (scoped downstream gain with
verified scalar and identity). A causal native lost/overwritten value would
change the persistence assessment for both. The current unknown does not
justify separate storage. Reopen native research only with a precise edge or
supported read-only observation that resolves ownership or retention
provenance and changes that decision. Above-stock writes still require
native cleanup, containment across all export paths, incoming merge and
rollback. The synthetic RawBytes tests did not establish these.

- SOURCE/STATIC review on Windows x64 at
  `2c4f63494b8c157e2366ee4e2406ceb68abf98cf`. Used `rg -n` and
  `Get-Content` on the cited Rust files, research docs, and existing
  command-core, scalar-source, native-state, native-state-next, map-callback
  and map-writer reports. Earlier captures were reused.
- `Get-FileHash -LiteralPath $exe -Algorithm SHA256` succeeded before and
  after the decode. The installed `DiscordPhoenix/app/Discord.exe` matched
  the reference SHA-256
  `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`.
  The existing `target-scope-2498-shadow/dev-fast/sigscan.exe $exe dis b85e380 1`
  exited 0 and confirmed the exact PE start and exclusive end `b85e45d`.
  An initial combined wrapper returned 1 with no output, so its result was
  discarded. The explicit `dis b85e380 222` exited 0, decoded 70
  instructions over 221 bytes, and emitted the end-of-function marker.
- No extra bodies decoded, client launched, live probe or retention control
  run, process memory inspected, cache queried, or build/test executed.

## Acceptance and next decision checkpoint

Accepted after source/report review of c15ec5c, not an independent rerun of the Windows decode. Conditional shared-context readback established in the reported static subset; account/session binding, live writer publication, local-vs-server retention and incoming merge remain unverified. No new Codex implementation task is authorized by this completed handoff. Do not execute the stock retention protocol merely to repeat the operator's prior observation; it cannot resolve provenance. Before assigning the next task, select a decision-changing discriminator with explicit evidence, expected result and cost, or a separately approved isolated experiment. Preserve Native First and all gates. Prefer batching closely related checks, reuse local captures and existing tools, and keep routine reviews in the planning chat. N2 open, N3 blocked.
