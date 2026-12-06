# N2.5 incoming event-name census

Approved after 1eda48e. Temporary diagnostic on Windows x64 only.
Uses the existing native DispatchObserver registration and callback wrapper.
No new hook, no WIT changes, no request, event injection or merge changes.

## Scope

Build with SUNBIRD_VOLUME_INCOMING_NAMES=1; launch with
SUNBIRD_VOLUME_INCOMING_NAMES_ARM=1. Clear other SUNBIRD_VOLUME_* flags.
Mutually exclusive with old volume test, route-origin and outbound compile
opt-ins. Separate target directory target-route-incoming. Existing
fingerprint validation checks the reference on-disk executable and main
module, PE architecture and executable ranges. Not mapped-memory attestation.
Initialize only after the existing observer registration hook succeeds.

Window: 300 seconds from READY, at most four matching callbacks total
per process using the existing atomic reservation helper. One fixed
callback_seen heartbeat on first non-null callback within the window,
independent of its name. Only candidate-length name slices are inspected,
and only exact byte matches to USER_SETTINGS_PROTO_UPDATE or
AUDIO_SETTINGS_UPDATE produce fixed-label records. No other names, payloads,
store/effects data, IDs, observer identities, raw addresses or stacks emitted.
The existing observer action and forwarding path are unchanged.
No diagnostic output after the window except the possibility of a callback
that began within it and completes later. Multiple subscribers may see
the same dispatch; callback count is not unique event count.

## Verification

Run the locked GNU dev-fast test filter volume_route_origin:: (11 tests:
nine existing, two new exact-name and length tests). Then build the
isolated loader and injector with the same opt-in. Build verification at 013221b: all 11 targeted tests passed, 119 filtered
out. Locked test build 1m 55s, loader/injector build 15.00s; no warnings
reported. No new dependencies. Live capture completed as recorded below. Retain the tested
0.6.9-based DLL for this trial; no rebuild solely for the upstream 0.7.0
release. The reference executable fingerprint remains required.

## Trial (completed; historical procedure)

Close Phoenix fully, check staged updates and exact executable fingerprint,
create a separate PHOENIX_HOME and disable other experimental plugins,
as in RUNTIME_ROUTE_ORIGIN.md. Arm only incoming names. Observe one short
ordinary-use session, no synthetic requests or settings events. If a
consenting partner is available, a normal stock volume adjustment and
restoration during ordinary use can provide a temporal reference; no
above-stock writes. Keep within the window. Share only lines prefixed
volume-incoming-names. Stop and return to normal Sunbird.

READY proves observer-hook installation and diagnostic fingerprint
validation, not event coverage. callback_seen proves the wrapper was
actually entered, not that any settings reducer ran. A matching name is
positive evidence of observer coverage only, not a pre-merge boundary.
No matching name is inconclusive; do not broaden to full gateway captures.
N2 containment, native merge and storage remain open.

## Live result

READY and callback_seen observed. Four matching callbacks, all labeled USER_SETTINGS_PROTO_UPDATE at 10:03:30. Budget exhausted; no inference from absence of AUDIO_SETTINGS_UPDATE. May be fan-out of one dispatch. No payload or pre-merge evidence, no exact action correlation in the log. Trial complete; resume normal Sunbird. See NATIVE_STATE_TRACE.md for next static discriminator.
