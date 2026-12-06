# N2.5 outbound aggregate diagnostic

Approved after e198ce2. Temporary, Windows x64 only, separate from production
VolumeBooster. Existing transport entry, before ordinary verdict; no new
hook, request actions, native writes, storage or WIT permissions.

## Scope

Build with SUNBIRD_VOLUME_OUTBOUND=1 and launch with
SUNBIRD_VOLUME_OUTBOUND_ARM=1. Clear all other SUNBIRD_VOLUME_* flags.
Mutually exclusive with route-origin and old volume test compile opt-ins.
Reuse exact on-disk executable SHA-256, PE/main-module/path validation,
300-second window and atomic four-event budget from route origin.
Only PATCH /users/@me/settings-proto/1 after normal path normalization.
No account identifiers, keys, headers, raw URLs, actual scalar values,
request bodies or parser error contents emitted. No new requests.
Only buffered bytes already exposed by fields(); empty and non-buffered
are indistinguishable and labeled unavailable-or-empty-body. Observe before
the normal verdict; not a guarantee of bytes sent to server.

Bound body to 1 MiB + 4096 bytes before JSON parse, encoded settings to
1 MiB and decoded wire to 768 KiB / 32768 fields. JSON object with exactly
one string settings field; other fields skipped. Standard base64 (padded
or unpadded). Conservative wire subset derived from response shape parser
without changing that probe. Inspect field 16 and map fields 1/2, only
volume field 2 fixed32 interpreted. Keys not interpreted, counts describe
serialized entries, not unique users. Categories: absent, exact raw 100,
exact raw 150, other finite 0..200, outside or invalid. Raw 150 is a wire
category, not assumed equal to UI 150%. Error labels fixed, no partial
counts for rejected messages. Local temporary buffers dropped, not a
secure erasure guarantee. No durable per-target data.

## Build review

Six synthetic tests plus the three existing route-origin tests (nine total). First locked build compiled successfully; 7/8 tests passed before a test-only length helper fix and boundary regression test. Retry at 0b355e4 passed all nine targeted tests (119 filtered out), locked test build 12.94 s and loader/injector build 15.28 s. No warnings reported.
Use existing GNU toolchain and a separate target-route-outbound directory.
Run cargo test --locked --profile dev-fast -p phoenix-runtime-desktop --lib
volume_route_origin:: then build loader/injector --locked if tests pass.
The workspace already contains base64 0.23.1; direct dependency added and
only its existing package name added to desktop's lock dependency list.
Locked compiler and test validation complete. Live capture verified by the subsequent trial below. No rebuild needed for this documentation checkpoint.

## Live trial (completed; historical procedure)

Follow exact-fingerprint, staged-update and isolated PHOENIX_HOME safeguards
in RUNTIME_ROUTE_ORIGIN.md, including creating the directory. Disable other
diagnostics and plugins. One normal stock UI change 100 -> 150 -> 100, quiet
baseline, within 300 seconds after volume-outbound READY. Capture only
volume-outbound lines. Restore normal Sunbird and clear runtime arm.
No above-stock change, replay or body rewrite. Aggregate deltas cannot
prove target identity, serializer location, server acceptance, persistence
or merge; ambiguous results stay ambiguous. Stop after the bounded trial.

## Live result

READY, two successful censuses. User entries 138 -> 137, all present and other-stock. Stream entries unchanged 62 (1 absent, 2 exact raw100, 59 other-stock). No outside/invalid values. No exact raw150. Exact UI endpoints/restore not independently confirmed in log. Consistent with default removal if the planned actions correspond. Supported outbound field path verified at pre-verdict observation point. No target, final-send, persistence or merge verdict. No repeat needed; resume ordinary Sunbird.
