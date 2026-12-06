# VB-N26-02 — Offline transport ownership feasibility

State: READY for local Codex. Base: 1ada4d1 (VB-N26-01 accepted); pull the
task-publication commit before implementation. One writer, research branch.
Read root and research AGENTS.md, STATUS.md, relevant N2/N3 constraints.
Previous [implementation handoff](https://github.com/01M/sunbird/blob/1ada4d17c9a53febecef96f4b8a10401c06506be/docs/volume-booster/TASK.md).

## Decision to make

Can the existing transport body representation support a narrow final-body
containment adapter without introducing partial mutation, double-drop, an
unvalidated send fallback, or a new general networking subsystem?
The previous Rust sink demonstrates owned-byte behavior only. This task must
test a new boundary (body ownership and commit/reject), not simply add more
protobuf examples. Decide whether this is a feasible candidate for a later
integration review, or requires a different native boundary.

## Scope

Read actual runtime-desktop/src/discord.rs definitions of RawBody, RawBytes,
HostRequest, make_owned_bytes and owned_bytes_* callbacks, finish, fail_message
and deferred ready/drop; relevant locator guarantees in crates/sigs. Review
existing stand-in infrastructure for suitability; do not assume it implements
this desktop transport. Source review at 1ada4d1 found that finish drops the
old Bytes before assigning make_owned_bytes on tag 1; tag 0 sets the tag
before constructing the new body. A caught finish unwind still reaches the
original send. These are source facts, not an observed crash.

Construct an isolated Windows x64 test-only adapter using the existing
Rust-owned RawBytes representation where safe, with synthetic local buffers
and explicitly controlled drop/clone accounting. Prefer actual existing
owned-byte primitives to a duplicate simplified Vec model. Keep the existing
VB-N26-01 byte decision available to tests without changing production
behavior. A small cfg(test) visibility/module change is acceptable. No
production hook installation, real host pointers/vtables, arbitrary memory,
host allocator calls, client launch, sockets, requests, native map or account
writes. Never run actual original send or global INSTALLED against fake
pointers. No new dependencies. If safe reuse is impossible, stop with an
evidence-backed design blocker rather than inventing the host ABI.

## Acceptance

- Map the real finalization control flow (immediate, deferred, wrap refusal,
  cancellation/drop, watch/response tracking) and ownership transitions.
  Distinguish the existing Drop path calling host send for cleanup from proof
  of zero network I/O; no claims about host behavior beyond source.
- Test prepare/validate before commit, unchanged stock bytes, a supported
  extended fixture, opaque/unsupported body and null vtable rejection,
  injected pre-commit failure, replacement/cleanup exactly once, and the
  relevant clone/drop lifetime using synthetic owned bytes. If some case
  cannot be modeled safely, identify it explicitly. Use actual body bytes
  at the local recording boundary; no second independent policy oracle.
- Verify rejection leaves original owned test bytes in a valid state and
  cannot reach the local recording sink; no retry with unvalidated original.
  Exercise cancellation/duplicate completion only as far as the adapter
  actually owns these transitions, not by claiming to test native poll ABI.
  Distinguish artificial failures from OOM abort, FFI faults and host unwind.
- Deliver a short, source-backed integration decision in the handoff: where a
  future guard belongs, how exact known route vs unrelated vs unknown would
  be classified, how safe rejection/cleanup could work, what needs native
  evidence before enabling. Do not global-block unknown routes in a live
  client. Cover startup/disable/export and incoming/persistence gaps as
  unresolved; do not treat successful local tests as N2 exit.
- Run new ownership tests and existing 18 route_origin tests with locked
  offline GNU dev-fast and the dedicated target-volume-lab. No loader rebuild
  or repeat live trial necessary. Follow root formatting instructions; use
  matching manual style if nightly rustfmt unavailable. Report exact commands,
  actual counts/exit codes, revision and any untested cases.

Keep source changes test-only; no live integration or new native diagnostic.
Update TASK to REVIEW and STATUS only for durable facts, commit focused
changes and push only to the authorized research branch. Stop for review.
N2.5/N2 remain open; N3 blocked.
