# VB-N26-01 — Offline Rust final-body containment

State: REVIEW. Implementation base: 7b3562c (fast-forward from be5b2e3).
One writer, research branch only.
Read AGENTS.md (root and research), STATUS.md and N2/N3 in IMPLEMENTATION_PLAN.md.
Previous task and review evidence: [VB-W01 handoff](https://github.com/01M/sunbird/blob/be5b2e3f7304434726e4a2d28d1ea1441537aeb4/docs/volume-booster/TASK.md).

## Outcome and decision

Demonstrate that a bounded, owned final-body decision can preserve stock
behavior and contain extended volume on a supported synthetic settings
envelope, even when preceding request actions fail. The output must actually
reach an in-memory local sink or be rejected. This is a feasibility test of
a candidate boundary, not a production rewriter. If the supported subset
cannot preserve unrelated data or reliably reject ambiguity, stop and report
why; do not broaden the live interception surface.

## Scope

Read the existing outbound census (volume_outbound_shape.rs), the checked-in
synthetic vectors.json and check-vectors.mjs under diagnostics/volume-sync/
fixtures, and the actual send_detour, finish, with_sent, deferred::wrap/poll
and drop paths in runtime-desktop/src/discord.rs. Note where existing actions
fall back to Pass and where final body replacement may fail. Use source
references in the handoff; do not assume the model reproduces native ABI.

Implement a small Windows test-only Rust module (cfg(test) and target guard),
or an equivalently isolated offline harness using existing dependencies.
Prefer a narrow test module in runtime-desktop with no new Cargo dependencies
or workspaces. Reuse bounded reader logic only if it preserves existing
diagnostic behavior; no production request hook changes. No real request
input, network or socket, injection, client launch, account data, storage
or native map writes. The local sink is an in-memory recording test double,
not an HTTP server. No expanded gain or incoming merge implementation.

## Required behavior

- Explicit mode and route classification. Stock/disarmed and explicitly
  unrelated synthetic requests retain normal modeled action semantics.
  Armed exact PATCH settings-proto/1 candidates validate the final body
  after all modeled replacements; unknown or unsupported candidate bodies
  cannot reach the sink unchecked. Do not equate exact-route coverage with
  coverage of all possible native export routes.
- Preserve the original body byte-for-byte on the supported unchanged path.
  For finite nonnegative fixed32 volume above the provisional wire cap 200,
  modify only the corresponding four bytes in a separate decoded protobuf
  copy, then encode the settings field. Preserve all unrelated protobuf bytes,
  including unknown fields and separate user/stream context. Preserve other
  JSON values; explicitly document and test any JSON representation changes
  (do not claim byte-exact JSON round-trip if using reserialization).
- Bound encoded/decoded size, field count and checked lengths; reject malformed
  or ambiguous data, duplicate settings/field/map keys (per context), invalid
  volumes, unsupported wire/body forms. Validate the entire supported subset
  before returning a modified copy. Treat absence of fields as absence, not
  fabricated defaults. Never partially apply on rejection.
- Model immediate/deferred Pass/Drop/Replace and prior replacement precedence
  based on source. Include observation failure, deferred wrapping failure,
  dropped/cancelled request and modeled final replacement failure. Verify
  armed candidate failure cannot send original unvalidated or uncapped bytes.
  Distinguish an injected test failure from real host allocation failure,
  panic abort, FFI fault or other unmodeled behavior. No production guarantee.
- Compare actual Rust outputs to all seven positive and six rejected existing
  outgoing golden groups. Add targeted envelope, bounded parser and sink
  cases covering stock, extended voice/stream, malformed/unknown, duplicate
  key, padded/unpadded Base64, idempotence, unchanged original and unrelated
  data, ordinary/drop/replacement/deferred/failure behavior. Do not weaken
  goldens to match implementation. Document any intentionally unsupported
  valid protobuf/JSON shapes and why. Incoming 16-case oracle stays unchanged.

## Acceptance and handoff

Run the new Rust suite and the existing 11 route_origin tests on the same
source with locked offline GNU dev-fast and the dedicated target-volume-lab.
Run the existing Node fixture checker if Node is available. Reuse the stock
target explicitly; don't rebuild historical diagnostics or the loader unless
necessary. Add a narrow test selector to volume-lab only if it helps repeat
this task without expanding commands; otherwise use explicit Cargo filter
and record it. Review root instructions for formatting (nightly rustfmt only
on touched files or match surrounding style); no repository-wide formatting.

Report actual commands, exit codes, test counts, revision/dirty-tree marker,
toolchain, coverage and unresolved cases; distinguish source review and model
tests from native execution. No CI changes required yet. Review diff, keep
fixtures synthetic, no artifacts/private logs. Update TASK.md to REVIEW and
STATUS.md only for newly supported facts. Commit and push to the authorized
research branch, then stop. N2 and N3 remain open; no new native experiment.

## Implementation handoff

TESTED (synthetic): [volume_final_body.rs](../../crates/runtime-desktop/src/volume_final_body.rs)
is Windows x64 test-only and reuses the outbound census's bounded wire reader.
An owned final body reaches the recording sink after the armed exact-route
decision. The model preserves stock/disarmed and explicitly unrelated action
semantics. Armed unknown routes, absent/opaque candidate bodies, invalid
candidates and failed final replacement reach no sink. The model uses an
exact supplied path and rejects query and other route variants.

The subset accepts a JSON object with unique top-level keys and a literal,
unescaped standard Base64 settings string, with or without padding. Limits
are 1 MiB + 4096 bytes for the body, 1 MiB for the encoded field, 768 KiB for
decoded protobuf and 32,768 protobuf fields across all traversed levels.
The unchanged path keeps the original body byte-for-byte. The changed path
caps finite nonnegative fixed32 volumes over 200 by editing four bytes per
volume in a decoded copy after validation. It splices only the Base64 string
contents, retaining padding style and all surrounding JSON bytes (including
whitespace, key order and number spellings). Unrelated nested JSON is opaque
after Serde parsing. Unknown protobuf fields on supported wire types are
opaque and preserved, including repeated unknown fields. User and stream
keys are independent. Audio and volume may be absent. Escaped settings
values, noncanonical Base64, other alphabets, JSON values outside Serde's
supported range, protobuf groups and map entries using implicit key/value
defaults are outside the subset.

SOURCE review:

- [send_detour and finish](../../crates/runtime-desktop/src/discord.rs#L688):
  failed observation falls back to Pass. Wrapper refusal falls back to Pass
  with the prior replacement available. Unsupported host body tags or a null
  Bytes vtable can leave original bytes in place. Tag 0 can take a replacement.
  The host send still runs after a caught finish unwind. Drop substitutes a
  local failure path or clears the URL before calling host send.
- [observe and with_sent](../../crates/runtime-desktop/src/discord.rs#L1381):
  request observers see the prior onSend body, if present. Pass retains that
  replacement and an explicit Replace or Drop takes precedence.
- [deferred wrap, poll and drop](../../crates/runtime-desktop/src/discord.rs#L872):
  polling waits for a verdict, then finishes once and retains the host future.
  Drop before verdict calls finish(Drop) for host cleanup. The model covers
  terminal outcomes, including cancellation, and omits the native poll ABI,
  allocation, wakeups and cleanup.

TESTED on Windows x86-64 at 7b3562c90689a27ec100527808752ea5a20b29ff
with implementation dirty, stock environment (no SUNBIRD_VOLUME flags).
Both Rust suites used the same locked offline GNU dev-fast build,
rustc 1.100.1 (20ddd0171), Cargo 1.100.1 (3acc79c0c), existing
target-volume-lab/wintools and the GNU compiler directory on PATH.

```powershell
cargo +stable-x86_64-pc-windows-gnu test --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-volume-lab -p phoenix-runtime-desktop --lib volume_route_origin::
node diagnostics/volume-sync/fixtures/check-vectors.mjs
```

- Rust exit 0. 18 passed (7 new, 11 existing), 119 filtered out. Compared
  exact output on all 7 positive golden groups in both Base64 forms and all
  6 rejected groups. Also tested idempotence, unrelated byte preservation,
  malformed or ambiguous bodies, parser bounds, mode/route, immediate and
  deferred decisions, prior precedence and prior/final replacement failure.
- Node v26.12.1 exit 0. 29 passed (7 outgoing positive, 6 outgoing rejected
  and 16 incoming). Checked-in fixtures and the incoming oracle are unchanged.
- Matched local three-space style manually. Nightly rustfmt invocation exited
  1 because the installed nightly lacks the component.

UNVERIFIED: native routing/export coverage, native body ownership/replacement,
and production containment. The injected failure applies only to the local
model. Host allocation failure, panic abort, FFI faults and partial mutation
are outside its coverage. No client/loader run, injection, real bodies,
account access, sockets or native writes. N2.5 and N2 remain open and N3
remains blocked. Acceptance and independent review remain at REVIEW.
