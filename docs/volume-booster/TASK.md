# VB-N26-01 — Offline Rust final-body containment

State: READY for local Codex. Base: be5b2e3 (VB-W01 accepted); pull the
task-publication commit before implementation. One writer, research branch only.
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
