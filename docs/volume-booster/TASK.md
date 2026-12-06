# VB-N25-01 — Native owner and retention discriminator

State: READY for local Codex. Base: 80c7810 (VB-N26-02 accepted); pull the
task-publication commit before implementation. One writer, research branch.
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
