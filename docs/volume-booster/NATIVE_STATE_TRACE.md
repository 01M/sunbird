# N2 — Native state and synchronization trace

Reference: Windows x64 Phoenix 2498, SHA256 30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898. Active plan: IMPLEMENTATION_PLAN.md. All RVAs are reference-build evidence, not production locators.

## State capture, c5bd23e (2026-12-06)

Operator completed scripts/volume-native-state-2498.ps1, both hash checks passed (end marker reached), standalone 619 lines equal console lines 20–638 of 640, Python verified. Four exact function bodies, 2369 bytes / 600 instructions total. No native calls or account access.

| Root | Bytes / instructions | Classification |
|---|---|---|
| c867e10 | 316 / 82 | Named getter value lookup |
| ac96f10 | 566 / 151 | Event/context wrapper, downstream meaning open |
| afb6500 | 689 / 173 | Locked scalar/context record and scheduled work |
| b06f930 | 798 / 194 | Context/target record consumer under client lock |

### Getter
At c867e38 loads 100.0 f32 default (previously verified constant RVA12ae7bb8); checks context+670 and +688, hash seed address +690, hash c9828e0, control pointer +670, mask +678. SIMD control-byte match and key equality 112e4e0. Bucket stride 24; key candidate bucket start, scalar at bucket+16 (c867f1e). Matched f32 returned unchanged in XMM0, missing/empty returns 100. No explicit numeric clamp in this body. This map is distinct by layout from 32-byte receiver entries. The named getter's previous two live stock readings support its semantics, not extended-state retention. Need prove writer/owner and lifetime, not mutate map or infer disk persistence.

### Event wrapper
ac96f10 saves argument registers, obtains context through [RDX] and +6f0, locks, calls b463bb0 at ac970a0 with tag-like word from caller record and two more fields; later b0332a0 at ac970e2 with context, local record and original arguments. No direct file or network conclusion. Do not follow generic lock/refcount helpers.

### Default branch
afb6500 calls acfa9e0, locks returned object+10; increments +18 counter and writes context pointer/len +20/+28, target +30, f32 +38, flag +3c. Releases lock then prepares task-like 0x38-byte capture and calls ad07e30 at afb66f9 (R9=static table RVA170d8e40, stack+28 static RVA170fe638); drops returned object through c2ad620. 0x11e1a300 (300,000,000) and 0x12c (300) appear in timing-shaped branches, consistent with 300 ms if ns/ms; units and scheduled behavior are not independently proved. Likely native delay/coalescing, not proof of persistence, dedup or guaranteed reapply. No need to invent replacement timer.

### User branch
b06f930 loads input f32 and flag, resolves context via b85e380, checks state +8d68 and optional +8da8, manipulates TLS vector, then locks client+12d0 and checks +1368 sentinel. Builds stack record at RBP-10: context pointer/length at +0/+8, target at +10, scalar at +18, flag at +1c. Calls d6f8eb6 at b06fb4d with RCX=client+13a8, stack+28 pointer to record and other arguments. Releases lock, calls 3d50f0 on original client wrapper on normal branch. No proof d6f8eb6 is sync, storage or audio transport; need classify. No direct numerical clamp in record construction.

## Next bounded step
Follow one previously uncaptured setter direct call afb58e3 -> afb3b90 and the two concrete downstream edges ac970e2 -> b0332a0, b06fb4d -> d6f8eb6. Independently search executable literals audio_context_settings and settings-proto, which are protocol hypotheses from prior-art reference, not yet identified in Phoenix. Existing sigscan strings scans at most 16 hits and 32 loads per hit; report capped preview if >400 lines, negative result is not proof of absence (packed literals, generated field code, non-string data). No general cache dump, no account payloads, no HTTP or memory changes. The two anchor searches may be slow on this large executable. If these paths are generic or inconclusive, prioritize narrowly scoped local cache schema/known key presence (closed client, read-only, no values), rather than recursively collecting arbitrary callees. No above-stock native writes before sync boundary proven. N1 gaps still tracked separately. No architecture decision yet.

## State follow-up — 378968c

Operator completed volume-native-state-next-2498.ps1. Both hash guards passed, 322 standalone lines exactly equal console lines 22–343 of 345 (Python verified). Three full functions, 1093 bytes / 265 instructions. Both literal searches exit 0; no output-cap marker. No runtime execution.

- afb3b90 (507/105) calls ac05650 at afb3bd4 with target and static context descriptor; retains EAX/XMM0 returned, locks client+1e00, obtains optional 0xd0-byte record from client+57d8 via b2971e0, builds 0x1f0-byte task capture: target at capture+d8, scalar at capture+1e8, low bit of flag at +1ec; schedules via ad07e30 at afb3cf3 with R9 table170d8da0. Scalar here is returned by ac05650, not directly forwarded from original setter register; exact source and task action open.
- b0332a0 (387/99) is consistent with context/guard release: nonzero R8 delegates to 00b2020, otherwise clears record+20, unlocks and removes matching 24-byte TLS entry. No evidence of storage/sync; stop following generic ownership helpers.
- d6f8eb6 (199/61) conditionally skips when optional target matches record+10, otherwise checks context and copies 32-byte input record into object+20/+30; alternate branch prepares key via f0bd97, resets/initializes via 1a86400, stores key/descriptor and copies same record. No direct scalar clamp or serialization; intermediate state, not proved permanent. Do not equate state record with getter map or server request.
- audio_context_settings literal RVA17b56c19, direct loads 10311b in 102110 and c6eb31b in c6ea310, both +100b. Could be duplicate generated field processing, not yet identified as encoder or decoder.
- settings-proto: 11 literal addresses and 11 shown loads, prefixes 12 bytes earlier in ten and 19 in one. Three repeated offset families +57e (45117fd/7d18a8b/d2d44a0), +129 (a67d679/aaacb76), remaining +470/+787/+f2/+91d/+f1/+50. Do not infer request method, payload or routing from substring alone.

## Next: protocol anchors and checkpointed cache metadata

volume-native-sync-anchors-2498.ps1 uses existing sigscan and exact hash guards. Decode from observed function entries, print ±24 lines around exact instruction; 6 representatives of the literal loads, not full route coverage. MISS if exact site outside preview. No more recursion into generic helpers. Optional volume-cache-metadata.py (Python standard library only) examines up to 16 account caches / 128 ordinary tables per cache, only fixed key existence and pattern existence in k/v tables; never selects v or returns discovered arbitrary keys, IDs, file paths or raw schema. Anonymous cache/table ordinals; fixed allowlist of printed table names. Immutable/read-only URI, query_only, skip nonempty WAL and linked paths; PowerShell skips if Discord process present. No claim of comprehensive storage discovery; may miss non-keyed, encoded, other files or uncheckpointed state. Never inspect a live database with immutable assumptions. Python helper tested on synthetic SQLite fixture: detected known literal/pattern, did not disclose synthetic sensitive strings or account ID, identical database bytes, nonempty WAL skip passed. Windows wrapper and real cache still untested. Neither string references nor cache key presence alone prove sync boundary or retention. Keep native writes stock-only pending containment proof.

## Protocol anchor capture — 6226412

Operator supplied volume-native-sync-anchors-2498.txt, 318 physical lines (Python read, no console transcript supplied). Reference SHA matches expected 2498; script reached end marker after its second hash guard. All six exact instruction neighborhoods present, 49 instructions each (294 printed instructions, not six complete function bodies). No MISS. Cache census explicitly SKIPPED because Discord process running. No cache evidence or test of the helper on the operator's database.

- Both audio_context_settings references: functions 102110 and c6ea310 have equal 5354-byte bounds and matching instruction shapes in shown neighborhoods. The branch at +0x100b loads field string length 0x16 (22) and another string at 17b56b76 with length 0x15 (21), calls fd01e44 then fd01ce0 and jumps to common tail. Adjacent branches differ in field pointers and lengths. Shape consistent with generated field-error annotation (e.g. decode error context), not proof of actual volume serialization/merge. Do not confuse length 0x16 with field number 16. The other string's contents and error ABI are not independently verified. Not a candidate patch boundary.
- Four settings-proto references aligned from function entry: a67d679 (+129), 45117fd (+57e), af650e0 (+787), bdaf87f (+f1). First three have similar state preparation and context+6e8; calls respectively 0f21442, 10b69e4, cc0add0 and fourth 0f21442. Output copied as 24-byte string-like structure, followed by task/request-like initialization. Likely formatted route construction; HTTP method, exact complete literal, request body, response processing and link to volume still unknown. These are representative neighborhoods, not complete functions or an exhaustive network route inventory.
- No reason to patch protocol error handling, formatting helper, or generic task machinery. No above-stock mutation authorized.

Next action is ONLY the skipped cache metadata census. Close Discord normally (including tray instance; conservative process guard also detects regular Discord). Run existing volume-cache-metadata.py through the same process guard and store root as the wrapper, tee its anonymous JSON to volume-cache-metadata-2498.json. Keep client closed throughout. No need to rebuild, rerun six static captures or upload raw database. Skip if process remains, Python unavailable or WAL nonempty. The helper is deliberately limited to fixed key/pattern presence in checkpointed k/v tables; a negative result does not rule out other storage. After metadata inspect whether narrow stock-only retention observation is necessary; no further generic static recursion. No runtime changes in this checkpoint.

## Cache census follow-up

Operator confirmed Discord process guard passed. `python` emitted only `Python` (likely Windows alias; not independently verified); `py -3` executed helper successfully. One anonymous cache found, status nonempty_wal_skipped, caches_truncated=false. No table or key evidence yet. Do not delete/checkpoint original WAL or start Phoenix to clear it. Added explicit `--wal-copy` option: closed-client requirement, copies database and nonempty WAL to OS temp, no original SQLite connection, no SHM copy, reads copy with mode=ro (not immutable), explicit connection close then temp cleanup; checks source metadata before/after copy and after query, discards results if changed. Metadata checks are not a transactional live snapshot; keep all Discord processes stopped. Original default immutable skip unchanged. Temporary copy contains private data locally; never upload it, and abnormal process termination may leave temp directory. Only anonymous existing metadata report is intended for sharing. No runtime changes, new option not executed yet. Next run only metadata helper via py -3 with --wal-copy and same closed-client guard.
