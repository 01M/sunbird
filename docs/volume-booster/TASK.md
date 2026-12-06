# VB-N26-02 — Offline transport ownership feasibility

State: REVIEW. Implementation base: 46b617d (fast-forward from 1ada4d1).
One writer, research branch.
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

## Implementation handoff

**Decision (INFERRED).** The existing Rust-owned representation is a feasible
candidate for a later integration review. At the converging finalization point,
resolve the effective action and body first, then validate and prepare a complete
replacement before changing the request. Install the prepared owner while the
slot stays valid and retire the old owner once. Place this guard before watch
registration and original send, including on observation failure and deferred
wrap refusal. A rejection must take an explicit cleanup branch with no retry on
the original body. Prefer a proven native disposal path. If cleanup requires
calling the host transport, establish that the specific rejection path cannot
send and that request fields and the resulting future are disposed exactly once.
The existing unwind-and-send path cannot serve as that guarantee.

Scope any future guard to independently confirmed settings exports. Recognize
the exact PATCH `/users/@me/settings-proto/1` on a verified Discord API
authority and route form. Preserve ordinary behavior for proven unrelated
traffic. Treat ambiguous forms inside a verified export scope as unsupported
and leave enablement blocked until their handling is proven. Unknown traffic
outside that scope must not be globally blocked. The adapter starts after
classification. It does not derive route scope or prove coverage of alternate
exports. Startup, disable and rollback ordering, all exports carrying extended
state, incoming merge/echo, persistence across restart and account transitions
remain open. N2.5/N2 remain open and N3 stays blocked.

**Source review (SOURCE).**

- [RawBody and HostRequest](../../crates/runtime-desktop/src/discord.rs#L212)
  use the located layout. The [locator](../../crates/sigs/src/locate/http.rs#L541)
  requires a single body dispatch offset, aligned non-overlapping fields and
  field bounds within the inferred request size. This does not establish
  ownership or drop semantics of every tag or host vtable. The
  [stand-in](../../crates/stand-in/src/lib.rs) supplies a fake gateway registry
  and event dispatch, with no desktop HTTP request, body or future ABI.
- [send_detour and finish](../../crates/runtime-desktop/src/discord.rs#L692)
  converge at finish for immediate decisions and observation failure (Pass).
  [with_sent](../../crates/runtime-desktop/src/discord.rs#L1416) retains the
  prior onSend replacement on Pass, also used on wrap refusal. Explicit Drop
  or Replace takes precedence. Tag 1 with a non-null vtable drops the old
  Bytes before building the replacement. Tag 0 sets the tag first. Other tags
  and a null Bytes vtable can leave the old body in place. A caught finish
  unwind still calls original send. These are source observations.
- [deferred wrap, ready and drop](../../crates/runtime-desktop/src/discord.rs#L876)
  move the request into the wrapper on success, wait for a verdict, finish
  once and retain the inner future for later polls. Cancellation before a
  verdict calls finish(Drop), then drops and, when supported, deallocates the
  resulting future. Drop skips watch setup but still calls original send
  after [fail_message](../../crates/runtime-desktop/src/discord.rs#L1332)
  rewrites a matching message URL to a failure path and conditionally drops
  the old Bytes, or finish clears the URL length. That cleanup intent does
  not establish zero network I/O. For ordinary sends, watch setup uses the
  post-action request when response polling is hooked, and response tracking
  attaches to the returned non-null future. A containment rejection must not
  register the rejected body as a normal send.

**Offline evidence (TESTED).** The
[adapter](../../crates/runtime-desktop/src/volume_transport_ownership.rs)
uses synthetic RawBody slots and the real Rust-owned RawBytes constructor,
clone and drop callbacks. The existing final-body policy validates the bytes
and supplies the replacement from the checked-in fixture. The local recording
slot takes the actual body owner. Weak references verify allocation identity
and strong counts across stock transfer, preparation, replacement, cleanup
and clone lifetime. Absent and unsupported tags, null vtable, malformed
candidate and injected pre-commit refusal leave the recording slot empty.
With an owned original, rejection preserves its bytes and allocation for
cleanup. The prepared owner is released on refusal. Completion consumes the
local owner, so completing it twice is excluded by the local API. Cancellation
is represented by dropping an uncompleted local owner. No native poll ABI,
real host vtable, host allocator, unwind/OOM/FFI fault, original send, network
I/O, loader or client execution was exercised.

Windows x86-64, stock environment (no SUNBIRD_VOLUME flags), existing
`target-volume-lab`, its wintools and `C:\msys64\mingw64\bin` on PATH.
Implementation dirty at `46b617d79bcc839299855e412fe4196291834b86`.
rustc 1.100.1 (20ddd0171), Cargo 1.100.1 (3acc79c0c).

```powershell
cargo +stable-x86_64-pc-windows-gnu test --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-volume-lab -p phoenix-runtime-desktop --lib volume_transport_ownership::
cargo +stable-x86_64-pc-windows-gnu test --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-volume-lab -p phoenix-runtime-desktop --lib volume_route_origin::
```

- Ownership suite exit 0. Six passed, 137 filtered out.
- Route-origin suite exit 0. Eighteen passed, 125 filtered out.
- Clippy with the same toolchain, lock/offline/profile/target flags and
  `-p phoenix-runtime-desktop --tests` exited 0 with baseline warnings.
  Adding `-- -D warnings` exited 101 in unchanged
  [volume_boost.rs](../../crates/sigs/src/locate/volume_boost.rs#L308)
  (doc paragraph length and useless conversion).
- Matched the surrounding three-space style manually. Installed nightly
  `nightly-2026-11-20-x86_64-pc-windows-msvc` has no rustfmt component.
