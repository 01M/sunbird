# Test results

> **Chronological evidence log.** Entries are recorded against their original source/build and may contain superseded next-step suggestions. The [active plan](IMPLEMENTATION_PLAN.md) controls execution. Latest results: [N2 synchronization diagnostics](#n2-synchronization-diagnostics-2026-12-06). Test-only suites overlap; do not sum them into a product readiness score.

Windows x64; Sunbird 0.6.7 experimental code checkpoint fd9a439. The currently inspected Phoenix executable is version 0.1.0.2383, fingerprinted after the v4 test; see [BUILD_FINGERPRINT.md](BUILD_FINGERPRINT.md). Local GNU Rust check/build and diagnostic activation succeeded; not independently reproduced on another system.

## UI and diagnostics

- 250% initial UI extension and reopening a boosted menu observed; subsequently extended to 400% for user and stream.
- Disabling returned stock-range behavior in earlier testing.
- Diagnostic v2 compiled (cargo check 6.44 s) but both forward and stream locator installation failed.
- v3 forward/stream locators installed after correcting signatures; forward result at 400% measured as 794.3282.
- User-only hook experiment: 0x31ca716: 0 hits; 0x6d98d25: 0 -> 27 -> 57; 0x6d9d253: 0 hits. Does not characterize stream traffic.
- v4: forward, stream operation and user operation trace all true. Inverse also records.

## Measured v4 pairs

| Type | Slider | Forward result | Operation argument |
| --- | ---: | ---: | ---: |
| Stream | 78 | 49.8729 | 49.8729 |
| Stream | 80 | 53.5367 | 53.5367 |
| Stream | 83 | 59.3497 | 59.3497 |
| Stream | 85 | 63.4414 | 63.4414 |
| Stream | 87 | 67.7102 | 67.7102 |
| Stream | 89 | 72.1592 | 72.1592 |
| Stream | 270 | 323.5937 | 323.5937 |
| User | 149 | 140.2814 | 140.2814 |
| User | 198 | 196.7886 | 196.7886 |
| User | 199 | 198.1527 | 198.1527 |
| User | 202 | 202.3019 | 202.3019 |
| User | 289 | 368.9776 | 368.9776 |
| User | 291 | 374.1106 | 374.1106 |
| User | 398 | 783.4296 | 783.4296 |
| User | 400 | 794.3282 | 794.3282 |

All paired values in this trace match to the printed precision. Inverse observations: 18.0000 -> 54.2033 and 100.0000 -> 100.0000. These are not evidence of boosted-value persistence. See [complete numeric journal](TRACE_V4.md).

## Subjective audio tests

Music bot, live voice participants and stream audio were tested. Increasing toward 200 sometimes produced a change that diminished during louder/bass-heavy music. Above 200 (including 400) no clear audible improvement was reported. No calibrated RMS, PCM or repeatable-source measurement was performed.

Hypotheses: downstream clamp, dynamic limiter/compression, or different gain path. The upstream state-update clamp has since been confirmed numerically; compression and additional engine constraints remain unverified.

## Conclusion

The UI ceiling and forward math are not the only obstacles. Elevated values reach operation constructors intact. Engine receipt, actual gain, per-object isolation, sync and restart persistence are unresolved.

## Subsequent static finding

After v4, disassembly identified a 200.0f32 clamp in both downstream setters (0x5b79dc0 and 0x5b7b5a0). On the inspected branches 794.3282 is predicted to become 200. This is a strong explanation of the subjective plateau and is corroborated by the subsequent dynamic user-path test. See [TRANSPORT.md](TRANSPORT.md). The v4 trace remains unchanged.

## Dynamic state-update route validation

The initial three observation hooks installed and were removed successfully, but the filtered event snapshot was empty; hit counters were not collected before removal. No negative conclusion about execution follows. A second experiment installed control callback 0xdb33cb0 (ID 0) and native map update 0x6067f70 (ID 1). Both advanced from 0 to 6 hits while adjusting user volume. The unfiltered 256-entry event snapshot contained 218 gateway, 26 HTTP and 12 native events. All six map events came from caller 0x59cc243 (expected user callback); all six slider events from 0x719426b. This dynamically corroborates the user update route. Values are not yet extracted; equal counts alone do not prove one-to-one pairing or the clamp magnitude. Ring eviction is a plausible explanation for the first empty result, not a confirmed cause. The captured snapshot can be decoded without running the experiment again. No change to runtime code or gain.

## Numeric clamp confirmation

Chronological local snapshot, with duplicates retained:

```text
Slider           | 156.0000
Slider           | 156.0000
Map mutation     | 147.2312
Map mutation     | 147.2312
Slider           | 156.0000
Map mutation     | 147.2312
Slider           | 400.0000
Slider           | 400.0000
Map mutation     | 200.0000
Map mutation     | 200.0000
Slider           | 400.0000
Map mutation     | 200.0000
```

All three mutation values in each group agree. The earlier v4 forward value at UI 400 was 794.3282 (separate run). User clamp before native map update is dynamically corroborated. Stream clamp is still static evidence; final audio command, actual PCM gain, boosted state retention and sync behavior are unverified.

## v5 locator preflight (running v4 binary)

Source commit fbee70c adds the optional command probe. Developer reported unique raw pattern hits: AUDIO_TAG 0x59cbfb1, AUDIO_HANDOFF 0x5a39b6f, AUDIO_COPY 0xaf8a6a6. AUDIO_RETURN global scan returned 64 hits (the console result cap); this is a generic epilogue and is checked only inside the resolved handoff target by the Rust locator. Its local bytes and the constructor add-rdx instruction still require direct preflight. Constructor anchor+0x35 and handoff anchor+11 correspond to the expected call sites 0x59cbfe6 and 0x5a39b7a. No full locator run, v5 compile or runtime test has occurred yet.

## v5 startup checkpoint

Developer reported successful console activation after the isolated v5 build/launch:

```text
enabled: max 400; reopen menu
forward trace: true
stream operation trace: true
user operation trace: true
audio command probe: true (idle)
```

This confirms the new locator and call-site hook installed in the running client, alongside the three existing diagnostic hooks. The user has not yet supplied a v5 command trace, modified-command observation or audio measurement. The installed probe is idle, not armed. Next test is ordinary pass-through commands for one controlled target at approximately UI 100/150/200/400, followed by inspection of the numeric journal. Expected internal values 100/141.2538/199.5262/200 after stock clamp are predictions, not measurements. No additional code changes.

## v5 pass-through command validation

Developer supplied 184 sequential numeric journal events (#0001–#0184), with probe idle. All shown audio command input/output pairs are identical. Selected groups:

| UI | User operation | Audio command |
| ---: | ---: | ---: |
| 101 | 100.6932 | 100.6932 |
| 100 | 100.0000 | 100.0000 |
| 175 | 167.8804 | 167.8804 |
| 198 | 196.7886 | 196.7886 |
| 199 | 198.1527 | 198.1527 |
| 201 | 200.9093 | 200.0000 |
| 202 | 202.3019 | 200.0000 |
| 228 | 242.1029 | 200.0000 |
| 382 | 701.4553 | 200.0000 |
| 400 | 794.3282 | 200.0000 |
| 186 | 181.1340 | 181.1340 |

Representative exact trace excerpts: #0014–#0022 show three 175 operations/commands; #0023–#0031 show three 228 operations/commands capped at 200; #0068–#0073 show two 400 operations/commands capped at 200; #0137–#0142 show 201 capped at 200 followed by 199 unchanged. Last observed setting 186 -> 181.1340 (#0182–#0184). Repeated commands are a material confounder for a one-shot probe: a later stock command may replace the modified command. The idle probe validates command handoff numerically, not the final engine, acoustic gain, or exclusive local destination. No arm/boost result yet. No runtime source change.

## v5 one-shot command mutation

Developer armed the probe and selected UI 400. Exact new events:

```text
#0185 forward: 400.0000 -> 794.3282
#0186 user operation: 794.3282
#0187 forward: 400.0000 -> 794.3282
#0188 user operation: 794.3282
#0189 audio probe: 200.0000 -> 400.0000
#0190 audio command: 200.0000 -> 200.0000
#0191 forward: 400.0000 -> 794.3282
#0192 user operation: 794.3282
#0193 audio command: 200.0000 -> 200.0000
```

Probe cancellation reported success (does not undo a submitted command). The hook modified one command at the handoff; two subsequent stock commands followed. They may supersede the modified command downstream; actual receiver application and timing are not measured. No listening outcome, final engine acceptance, or manual stock restoration was reported in this message. This confirms the duplicate-command confounder, not audible amplification.

## v6 bounded burst — runtime result

Developer reported successful v6 activation with all four diagnostic flags true. Exact numeric journal:

```text
audio command probe: true (done; modified 3; burst timeout)
#0001 inverse: 131.8257 -> 140.0000
#0002 forward: 400.0000 -> 794.3282
#0003 user operation: 794.3282
#0004 forward: 400.0000 -> 794.3282
#0005 user operation: 794.3282
#0006 audio probe: 200.0000 -> 400.0000
#0007 audio probe: 200.0000 -> 400.0000
#0008 forward: 400.0000 -> 794.3282
#0009 user operation: 794.3282
#0010 audio probe: 200.0000 -> 400.0000
```

All three observed duplicate commands were modified at the handoff; no later stock command is present in the supplied journal. The burst terminated with the expected timeout and count. This confirms v6 runtime behavior and successful build/installation, but not final engine receipt, durable gain or actual acoustic amplification. No subjective listening outcome or manual stock restoration was reported. The expiry does not send a restoration command. Next establish actual output change using the same source, comparing with stock 200 internal units, then explicitly restore the previous volume. No new code change or claim of unit-test execution.

## v6 subjective listening outcome

Developer reports no increase in audible volume above UI 200, despite the previously observed v6 three-command burst substituting internal 200 -> 400 with no later stock command in the supplied journal. This is a negative subjective result, not a calibrated measurement. It does not prove a second clamp: the command receiver, possible state reread, later commands and actual audio processing remain unresolved. Do not treat command mutation as effective amplification. No new code change.

## Bundled receiver capture — build 2383

The developer successfully ran the first capture script. Hit counters (initial/idle/final): publication 0/0/4, raw dequeue 0/14/134, async receive 0/7/69. Baseline and interaction durations differ; these counts do not measure interaction-specific receive frequency. All three hooks removed successfully. Distinct producer observations include tag 0x27 with f32 142.23288 from expected caller 0xaf8ab2b, and tag 0x33 with no decoded volume. This confirms tag 0x27 and float at record+4 at queue publication for a stock setting; no boosted publication or receiver output measured. Both expected async reader callers observed (0xdd82e2c and 0xdd82e5e). Every captured async receive caller was 0xe495fee, function 0xe495fad..0xe496026. Tail tests output tag against 0xfe, updates async state byte, returns pointer; no gain processing shown. The 32-event limit and ring eviction constrain observations; duplicate snapshots are deduplicated and not causal pairings.

Independent anchors: SetUserVolume string 0x171f32d3 -> function 0x1061d400 at 0x1061e0c8. voice_engine references in 0x6d89548, 0x6dce8ce, 0x8a5b99a, 0xdc564a2. Other six queried terms returned no hits. Filtered module names AUDIOSES.DLL, Discord.exe, Windows.Media.dll. This does not exclude other module names or establish engine location. None of these string references yet classified as gain handlers.

## Engine-context capture — build 2383

Both hooks installed and removed. Initial/idle/final counters: publication 0/0/22; wrapper 0/11/112. The observed receiver wrapper caller is 0xe4964b6 in 0xe496233..0xe49665c, which has a single reported direct reference at 0xf04c1e1 from 0xf04bce7. The published tag-0x27 values include 100, 136.45831, 140.28137, 147.23125, 155.59656, 162.18102 and others; no boosted values. Important capture flaw: publication idle observations exist despite the live idle counter being zero, including exact prior-run value 142.23288. The event ring may retain previous hook IDs; snapshots were not isolated from old events. Do not infer phase-specific event order/count or claim those observations are all new. Live hook counters and static refs remain useful; 0xe4964b6 is a candidate dynamically observed caller, independently corroborated by static refs. No receiver-side float trace. All nine anchor contexts decoded completely within bounds. SetUserVolume appears adjacent to enum variant names and descriptor construction, likely formatting/serialization rather than gain application. voice_engine references are startup, failure, logging and OOP-media assignment-related contexts, not direct gain math. OOP media strings motivate process inventory, not proof that the engine is out-of-process. No new runtime changes.

## Static dispatch and process capture

Successful full root decode (2861 instructions), outer receive wrapper and parent context. Live inventory contains Discord.exe, Discord Phoenix Crash Handler.exe, and two DiscordSystemHelper.exe processes (module enumeration unavailable/empty for helpers). The installation inventory includes discord_media.exe, but no such process was reported active in this snapshot. Voice connection state at inventory time was not independently verified. OOP media support is present in installation/strings; actual activation is unresolved. Continue analysis in current Discord.exe while checking process identity if later evidence changes. No runtime hook, command or gain change, no receiver-side numeric observation.

## Tag-directed capture: second clamp located

Exact outer table index 5 -> 0xf04c638, nested index 39 -> 0xf04dc1b. Outer path copies the inner tag/payload into the native state and dispatches at 0xf04c7ea. For 0x27, (tag-12)=27 exceeds 15 and the branch at 0xf04c678 jumps to 0xf04c68c, reaching the inner table. The inner case reads flag from +0x379 and f32 from +0x37c, places them in stack slots +0x20/+0x28 and calls 0x8b15f3f at 0xf04dc77. Callee loads sixth float, checks absolute bits against 0x7f7fffff, falls back to known f32 100 for nonfinite values, otherwise max with zero and min with shared f32 200 at 0x130200f4. The post-clamp value is used at 0x8b15fd6/0x8b15fd9 and at 0x8b16011/0x8b16024. This is a second static clamp in the receiver of the tagged command; strong explanation of v6 negative output, not proof it is the final limiter. No boosted receiver numeric or audio result yet.

## v7 runtime result — negative listening outcome

Developer reports successful build/start, receiver cap 400: true, all prior trace flags true. Trace #0194–0199: UI 200 -> 199.5262, pass-through; #0200–0208: UI 400 -> 794.3282, three upstream audio probe substitutions 200 -> 400 (#0204, #0205, #0208), burst timeout, no subsequent stock command in supplied journal. No audible increase reported. This establishes patch installation status and upstream mutation, not actual numeric receipt, post-clamp value, target correlation, audio application or PCM change. No further cap increase justified. Previous comparison used approximate stock UI 200 (internal 199.5262), not exactly internal 200. User instructed to restore previous stock value manually.

## v8 zero control — positive causal result

Developer reports successful v8 build/start and all seven diagnostic flags true, including receiver cap 400, receiver input trace and receiver post-clamp trace. With arm-zero active and UI set to 400, the selected audible source became silent, as with the ordinary slider at zero. Probe finished with five modifications and burst timeout. Trace #0607–0631 shows UI 400 -> 794.3282, five upstream substitutions 200 -> 0 (#0611, 0612, 0619, 0624, 0629), five receiver input 0 events (#0613, 0615, 0620, 0625, 0630), and five receiver post clamp 0 events (#0614, 0616, 0621, 0626, 0631). No later nonzero command in supplied excerpt. This is positive subjective causal evidence that the scoped tagged command path controls audible local playback, not merely UI state. Events lack target IDs/correlation tokens; counts agree in this controlled test but are not general per-target proof. No calibrated PCM measurement. Manual restoration not yet reported. Next use existing v8, cancel, restore stock audible volume (e.g. 100), clear inactive trace, arm normal 400 replacement, click UI 400 once, report receiver input/post values and listening result versus normal 200; cancel and restore. No new runtime changes required.

## v8 normal 400 control — negative listening result, positive numeric delivery

Developer reports no audible increase over normal UI 200. All diagnostic flags true. Trace #0937–0951: UI 400 -> 794.3282, three upstream substitutions 200 -> 400 (#0941, 0942, 0949), three receiver input 400 (#0943, 0945, 0950), three receiver post clamp 400 (#0944, 0946, 0951). Probe ended with count 3, burst timeout. No later stock command in supplied excerpt. Together with successful zero control, this establishes audible control by the route and numeric delivery beyond the second clamp in the tested interval. It does not establish final PCM gain, identity correspondence in general, absence of later overwrite, or existence of a third clamp. Stock restoration not reported. Native upstream map still holds stock-limited values by design. Investigate both downstream consumers, including state reread and subsequent limiter/saturation hypotheses. No higher cap change.

## Downstream capture revision — partial success

Both roots decoded completely (84 + 20 instructions), no reported issues, but calls/edges/pending empty despite visible CALL instructions. This is a capture failure, not evidence that the functions have no callees. Likely scalar JSON decoding coerced the hex base to a numeric value before re-parsing; exact cause unverified. Use object-wrapped base/read values and validate a known call target before extracting RVAs. Root 0xaf8d06b copies input XMM3 to XMM6 and inserts/updates f32 without clamp in 32-byte hash bucket, key-like 24 bytes plus flag at +24 and f32 at +28. Existing value loaded into XMM7 and returned in XMM0 alongside EAX flag; scoped receiver caller consumes EAX only. First root refs empty while v8 call site is hooked, not proof of no callers. Root 0x8b2bb90 constructs record with tag 0x3e, key-like payload from helper 0xabd4, field +8 set 0x8000000000000012, f32 at +0x28 = input fifth arg if flag zero, else zero. Caller refs 0x8b147bd and 0x8b16024. Static evidence only for constructor; conditional execution and downstream value not observed. No additional gain cap found.

## Task capture — validated static path

Base 0x7ff6fa450000, known call validation passed. Table 0x16eb90f4 index 2 raw 92 7f 19 f8 -> 0xf051086. Four functions fully decoded (dispatcher 800 instructions, alternate constructor caller 601, handoff 103, cleanup 21); predicate 12 instructions without unwind bounds, explicit RET reached. No reported issues. Dispatcher copies 96-byte inner record from RBP-0x58 (task payload after outer 8-byte tag) and calls 0xaf9643d at 0xf05109e. No float arithmetic on this branch. Predicate 0x8b161fa checks state byte +0x1320; for values 3..6, or value 0 with byte +0x130b equal 1, tail-calls 0xaf8330b on context+0xc28, else returns false. Meaning not established. Alternate caller 0x8b141b6 reads receiver map at context+0x10a8 via 0x8afe59d, checks pointer, reads flag +0 and f32 +4, calls constructor 0x8b2bb90 at 0x8b147bd and appends record. This corroborates reuse of receiver-side map, not initial UI map. No runtime observation of replay.

## Apply dispatcher capture

All three functions completely decoded, no issues. Dispatcher 0x8b2b2f4 reads u64 tag from R8, clears bit 63 for negative discriminator, otherwise selects index 3. Table 0x162a55f4 index 18 (0x12) -> 0x8b2b8a8. Loads RDX=[R15+0x10], R8=[R15+0x18], XMM3=f32[R15+0x20], RAX=[RDI+0xc0] (RDI is second entry argument), RCX=first entry argument, calls through CFG dispatch pointer at 0x8b2b8c0. No float arithmetic on this case. Neighbor index 19 uses same argument layout with slot +0xe8; do not conflate. Predicate helper 0xaf8330b is a hash lookup returning bool (context+0xc28 map membership candidate); 0x8afe59d is hash lookup of 32-byte records returning pointer to final 8-byte flag/float fields or null, no numeric math. No third clamp, actual method address, runtime subtype receipt or gain proven.

## Concrete method capture — runtime route confirmed

Initial/idle/final hit counters constructor 0/0/3, handoff 0/2/30, apply dispatcher 0/2/30. Three distinct interaction observations of subtype 0x8000000000000012 at handoff and dispatcher; all three dispatcher observations use table 0x16cbcdc0, slot 0x16cbce80 -> 0xe2c7470. Expected callers 0x8b16029, 0xf0510a3, 0xaf96489 observed. All hooks removed, no reported issues. Slot resolution after entry event, not atomic. No actual float observed at this stage. Concrete method 0xe2c7470..0xe2c74a5 copies XMM3 to XMM0, saves two key-like args, computes context from [RCX+0x70]+0x10, calls 0xb51e02b at 0xe2c7488, moves returned XMM0 into XMM3 and tail-jumps 0x86b2a10 at 0xe2c74a0. Strong candidate scalar conversion followed by setter; exact formula and further limits unknown. No gain result or third clamp established.

## Gain capture — third clamp and linear conversion

Three functions captured, no issues or pending functions. Leaf 0xb51e02b has no unwind bounds but all 12 instructions and both RETs captured (53 bytes). For nonfinite input (absolute bits >0x7f7fffff), returns f32 1.0 from 0x13017a50; otherwise max with zero, min with 200.0 from 0x130200f4, divide by 100.0 from 0x13017a54. Thus input 200 and 400 both return 2.0. Concrete method calls at 0xe2c7488; other references 0xe2b2ea1 and 0xe2c6c12 remain untouched. Static result explains v8 paired controls, but no runtime gain result or final PCM proof yet. Tail setter 0x86b2a10 preserves incoming XMM3 in XMM6 and writes f32 at record+0x28 (stack+0x50); outer tag 0x8000000000000002, inner tag 0x0b, calls 0x86a6f90 at 0x86b2acf. The latter copies 0x1a8 bytes into queue path via 0xb596370 when state permits; no gain math in shown body. No fourth clamp established. A repeat method capture also independently resolved six subtype observations to the same concrete method; all temporary hooks removed.

## v9 runtime — scoped conversion override confirmed

Developer reports all diagnostic flags true, including gain conversion trace. Trace #0002–0022: three upstream 200 -> 400 substitutions (#0006, #0007, #0018), three receiver input/post-clamp 400 values, three original gain results 400 -> 2.0 (#0010, #0014, #0021), and three replacement results 400 -> 4.0 (#0011, #0015, #0022). Probe still in burst, modified 3/16 at snapshot. Successful build and runtime locator/hook operation on tested Windows client. No audible outcome reported yet; no measurement of downstream gain, PCM or later overwrite. Do not mark audible amplification, persistence or stream support complete. Next obtain comparison to ordinary UI 200, cancel probe and manually restore stock volume.

## v9 listening outcome — negative

Developer reports no audible difference despite three verified 400 -> 4.0 conversion overrides. This is negative subjective evidence only. No calibrated audio level measurement, no downstream numeric observation, and no proof of a fourth clamp. Investigate command construction and consumption; use downstream attenuation control to distinguish range/saturation from nonapplication or overwrite.

## v10 attenuation control — positive listening result

All v10 flags true including gain command trace. First attempt expired without modifications; second completed three modifications, burst timeout. Trace #0554–0577 shows upstream 200 -> 350 (#0558, #0559, #0572), receiver input and post-clamp 350 three times, stock gain 2.0, overridden 0.5 and constructed gain command 0.5 three times (#0564, #0569, #0577). Developer reports audible decrease. Successful Windows build and locator. Supports causal effect of scoped linear-gain route on playback; does not establish exact attenuation in dB, final PCM gain, absence of overwrite or universal target isolation. Previous v9 4.0 override did not audibly increase volume. Next repeat normal arm using v10 to confirm constructed command 4.0, preferably compare on a stable quiet source; manually restore. No new patch. Investigate actual engine command after setter handoff and independent naming anchors; do not assume fourth clamp before evidence.

## v10 boost command and engine capture

All flags true, three bounded 200 -> 400 substitutions, three receiver input/post-clamp 400 values, three stock 2.0 -> sent 4.0 conversions, three constructed command 4.0 values (#0996, #1001, #1009). No audible outcome supplied for this specific run; v9 prior listening result remains negative. Engine report: six functions, no issues/pending, 16 independent anchor queries. 0xb596370 copies 0x1a8 bytes, appends metadata, submits 0x1b8-byte record through 0xfb7df20 at 0xb59645e and wakes via 0x8e508ad. No gain math in this body. 0xb595f30 dispatches by outer discriminant to name pointers/lengths; 0xb598a70 handles nested names (subtract 4, separate pointer/length arrays). Need decode exact case. Root traversal missed queue producer due to duplicate early memcpy calls consuming selection limit; fixed next capture by explicitly rooting producer and selecting unique eligible targets. String anchors SetUserVolume and set_user_volume found in likely generated routines; output_gain two anchors, roles unverified. No fourth clamp established.

## Engine route capture — named participant command

Validated outer name table index 2 -> 0xb596119, inner index 7 -> `SetParticipantGain` (18 bytes at 0x1683f068). Exact string lookup found one code load at 0xb597824 in 0xb597710 (classification not yet verified). Five captured functions, no issues. Producer 0xfb7df20 complete: 32 records per block, stride/copy 0x1b8, base sequence +0x3700, next block +0x3708, readiness word +0x3710, block size 0x3720. Copies 440 bytes then atomic ready-bit OR. Other direct callees are allocation/identity/no-op/panic candidates; no float math here. Next search complementary receiver by geometry, not producer callees. No listening outcome for last v10 4x run supplied; no fourth clamp or final PCM proof.

## Engine receiver scan — candidate discovery, selection limitation

Report: 118 candidate functions, 16 selected plus name-reference parent, 17 decoded bodies, no reported issues. Broad stride and copy scans hit 64-result cap. Rare geometry scans identify 0xfb805c0 (base +0x3700, ready +0x3710, next +0x3708; score 7), 0xfb95550 (ready/next), 0xfb7e190 (base/next), 0xfb80700, 0xfb98740, 0xfb7b190 (next). All six were omitted by the mandatory stride/copy selection condition despite stronger queue geometry evidence. Fix selector and explicitly decode these six with caller references. None proven actual consumer yet. 0xb597710 body does not directly reference decoded name at 0x1683f068: load 0xb597824 points to 0x1683f009 instead. Prior string reference association not reliable; do not treat as SetParticipantGain handler. No fourth clamp or new runtime result.

## Engine dequeue capture

16 bodies, 15 complete, one truncated at 2200 instructions (0x869a950), no reported issues. All six roots complete. 0xfb805c0 recycles blocks after checking bit 32 and sequence. 0xfb95550 async reader checks readiness bit, indexes stride 0x1b8, handles -1/-2 sentinels, copies 0x1b0 payload plus tag and returns full 0x1b8 record through output pointer. Single direct ref 0xfb9745e in 0xfb972f0. 0xfb80700 nonblocking reader copies the same payload and returns tagged sentinel if unavailable; refs 0xfb959c8 and 0xfb95aed in 0xfb95980. 0xfb7e190 publishes closure bit 33, other roots drain records through 0xfb565f0. These are structural observations, not runtime proof of the active reader. Parent selection in previous script prioritized close helper due to geometry score and exhausted ten-parent budget before actual readers' parents. Next explicitly root 0xfb972f0 and 0xfb95980. No fourth clamp found; no last v10 listening outcome supplied.

## Engine consumer capture — actual dispatch candidates

12 bodies complete, no issues, four pending ancestry entries at traversal cap (not required for next step). Async reader wrapper 0xfb972f0 returns full 0x1b8 record to 0xfb79490 via 0xfb79f17. In 0xfb79490, call 0xfb7975e hands record to 0xb5c2f40. That function calls 0xb5c4380 at 0xb5c2fdb for initial non-sentinel command and 0xb5c308e for subsequent dequeued commands; RDX points to copied 0x1b8 record in each case. Nonblocking wrapper 0xfb95980 also used here. Shutdown/drain route 0xb5bf030 copies 0x1a8 bytes then calls 0xb5accf0 at 0xb5bf0ed/0xb5bf17d. 0xb5c2f40 also calls 0xb5accf0 for a sentinel at 0xb5c30f2. Neither dispatch body was captured yet. No runtime proof of specific branch execution or fourth clamp. Prior negative v9 listening and positive v10 attenuation remain the only reported listening outcomes.

## Engine dispatch capture — connection-specific nested handoff

Both roots complete, 63 + 10360 instructions, three candidate jump tables, no issues or pending functions. 0xb5c4380 records timing/metadata and copies 0x1a8 command before calling 0xb5accf0 at 0xb5c4470. Thus the usual and drain paths converge in 0xb5accf0. Active processing path starts at 0xb5ad325; high-bit tag stripped at 0xb5ad32c..0xb5ad345; table 0x168471d8 index 2 resolves to 0xb5aff6f. It reads connection key-like field +0x138, copies nested 0x120 bytes from command+8, searches context vector at +0xf40/+0xf48 (stride 0x73e0, comparison at +0x7308), branches to 0xb5b6535 on match. Then copies nested record again and calls 0xfae7210 at 0xb5b65e6 with RCX output, RDX connection object, R8 nested record, R9 engine context and stack metadata. Separate table 0x168473d4 index 2 leads to cleanup branch 0xb5ad717, not normal processing. No scalar float instructions matched in this dispatcher; no fourth clamp or final gain proof. Next inspect 0xfae7210, where nested SetParticipantGain tag 0x0b is expected to be processed. Index normalization must be verified independently of naming table.

## Participant dispatcher — fourth clamp confirmed statically

Three complete functions (3918, 93, 86 instructions), no issues or pending. Dispatcher 0xfae7210 reads nested u64 tag, subtracts 4 (for tag >=4), table 0x1705c378 index 7 -> 0xfae818c for SetParticipantGain (tag 0x0b). Reads f32 nested+0x20 at 0xfae81b6, performs key lookup, matched branch 0xfae825c -> 0xfae985c. At 0xfae985f zero, maxss, movss limit at 0xfae9867 from 0x13020074 (raw 00000040, f32 2.0), minss at 0xfae986f, stores at [rsi-0x1bc], then if associated object available calls 0xfc827b0 at 0xfae98a3 with RCX=[lookup]+0x40, XMM1=clamped gain. Other branch from different case 0xfae789d -> 0xfae9831 handles a separate scalar at [rsi-0x14] with finite guard, do not conflate. v11 changes only cap instruction displacement to immutable 4.0 literal, verifies original table, branch edge, store and call. No new typed post-clamp trace because downstream ABI not inspected. Existing gain command trace remains. Static evidence explains v10 attenuation and v9 boost result; v11 Windows build and listening pending.

## v11 runtime and listening — negative

All flags true including participant cap 4x, so v11 built and locator/patch reported success. First attempt expired before adjustment (modified 0, stock 2.0 commands); not a valid boost trial. Second attempt modified 3, burst timeout, trace #4357–4380: three 200 -> 400 probes, three receiver input/post-clamp 400 values, three stock 2 -> sent 4 conversions and command 4.0 (#4367, #4372, #4380). Developer explicitly reports no audible increase. No observation of actual fourth post-clamp scalar or execution of downstream method; cap flag only verifies patch bytes. Probe expiration does not itself send restoration, but subsequent ordinary commands or state reinitialization may overwrite. No proof of a fifth clamp. Need read live cap operand, analyze 0xfc827b0 ABI and scalar dataflow; optionally verify fourth post-clamp call in subsequent build. No increased gain.

## Audio-path capture — scalar leaf and alternate caller

Live v11 MOVSS at 0xfae9867 references 0x13020060, raw 00008040 = 4.0f32. 0xfc827b0 leaf: xorps xmm0,xmm0; maxss xmm1,xmm0; movss [rcx+0x2a0],xmm1; mulss xmm1,[rcx+0x2a4]; movss [rcx+0x298],xmm1; ret. No upper cap here. Leaf has no unwind bounds but first RET confirms full 32-byte body. Two direct calls in same dispatcher: update 0xfae98a3 and second 0xfaeaf30, latter independently clamps to 2.0 before call. Potential replay/overwrite, not verified dynamically. 26 string queries, 133 ranked candidates, 12 bodies, no issues; many terms empty, resample/decoder.rs hit result cap, one opus candidate truncated. No proof of participant PCM in independent anchor results. Prioritize direct scalar leaf before broader DSP scans. v12 isolated build mode installs only two scoped call hooks; no earlier cap patches or UI hooks. Only first selected near-stock-max update context can be substituted within bounded burst; second call observed unmodified. No memory snapshots or audio read; no actual sample gain proof. Source-only, not compiled or Windows-tested.

## v12 runtime and listening — inconclusive, timer confound

Both minimal hooks reported ready; stock UI 200 and no cap patches. First run #0056–0064: two 1.9953 -> 4.0 substitutions, developer heard increase but could not distinguish from ordinary 200. Later run #0115–0133: first three updates 1.9953 -> 4.0; next 1.9815 and all further 199/200 updates passed through unchanged. Developer reports first transition noticeably louder, later ones indistinguishable. This supports possible actual boost, not a calibrated or repeated confirmation. Latest run #0134–0142 expired with modified 0, all stock values; not a valid negative boost trial. No selected replay events in supplied snippets. v13 removes time and count limits only from minimal mode, preserving selected-context filter and stock range below threshold. No new native hooks or cap patches. New pure state tests authored, execution not yet verified.

## v13 successful subjective A/B — first audible above-stock boost

On Windows build 2383, minimal v13 reports both update and replay hooks ready, stock UI 200, no cap patches. Developer explicitly reports B louder than A (`При команде B громкость стала громче, сработало`). Journal #0001–0037 contains ordinary stock pass-through updates (including 1.9953 at #0028–0032), 1.9815 pass-through at #0033–0034, and exactly three 1.9953 -> 4.0000 substitutions at #0035–0037 with boost mode, target selected, modified 3, no timeout. Two replay-other events (#0008/#0011) at 1.0 preceded the boost; no selected replay in supplied excerpt. This is the first explicit positive subjective A/B outcome above stock maximum, using only two scoped call hooks and no earlier cap patches. Expected linear difference 20 log10(4/1.9953) = approximately 6.04 dB; not measured. No reverse B->A listening result, calibrated PCM/loopback measurement, independent target verification, reconnect, stream parity, or production lifetime/sync evidence yet. Build/installation observed successful; unit-test execution not reported. Preserve source checkpoint 4a1166a and DLL. Restore stock manually after cancel. Do not equate this with a finished plugin.

## Sunbird 0.6.9 regression: v13 A/B/A passes (2026-12-05)

Developer reports updated client launched and Ctrl+Shift+X opened DevTools. Both minimal hooks report ready, stock UI 200, no cap patches. Journal #0001–0093: initial stock 1.9953 pass-through (#0073–0075), two substitutions 1.9953 -> 4.0 (#0083–0084), then ordinary intermediate values and final 1.9953 pass-through (#0092–0093). Explicit listening report: A default 200, B much louder, A default again. Subjective A/B/A regression passes on reported merged build; restore demonstrated through ordinary slider update, not automatic unload. Final mode stock; modified 0 is reset on mode switch, not loss of prior boost evidence. No selected replay in this journal. Source checkpoint afd4edc (merge 7415db6). Exact post-merge executable fingerprint and targeted Rust unit-test execution not yet reported; objective RMS, independent identities, stream parity and lifecycle still pending. No new runtime changes.

## Gate 0 closed — verified fingerprint and unit tests

Developer reports exact Discord.exe SHA-256 2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945, matching build 2383 baseline. Windows GNU cargo test -p phoenix-runtime-desktop --lib minimal_tests --profile dev-fast: 3 passed, 0 failed, 36 filtered. All three named tests passed (invalid_and_null_inputs_pass_through, mode_switch_and_reselection, persistent_selected_context_and_stock_values). Combined with successful merged 0.6.9 A/B/A, gate 0 passed. No objective RMS claim or product identity proof.

## Identity capture v1 — inconclusive

Four phases A1/B1/A2/B2 completed with no errors, all twelve temporary hooks removed. Native-map/gain-constructor hit counts 3/3, 6/6, 29/29, 3/3; participant-dispatch total hits 18,21,47,12 (all tags, not volume counts). All exported map keys K004, constructor word2 and dispatcher firstKeyWord K002, connection K001. Constructor word1 changes in each recorded event. Developer reports confusing instructions and imprecise volume adjustments. No distinct target established; identical key words may be shared metadata, incomplete key representation or same target. Exact volume is irrelevant for identity. v2 simplifies prompts and aliases already-captured pointer peeks for map key and constructor words; no extra native reads or hooks. Cannot prove user identity from equal machine words alone. Windows execution pending.

## Identity capture v2 — two distinct targets correlated upstream

Report volume-identity-capture-v2.json, build 2383 stock mode. Four phases A1/B1/A2/B2, map and constructor hit counts 23/23, 23/23, 14/14, 17/17; exported map counts 23/23/13/17 (76 total), constructor 23/23/14/17 (77 total). All 12 hooks removed, no error or reported cap. Native-map key A1/A2 K006, B1/B2 K032. Constructor RDX (word1) address varies, but entry-time first two 64-bit words A1/A2 K004/K005 vs B1/B2 K030/K031. R8 (word2) K002 throughout, no readable peek; map key no readable peek. Connection K001, nested first key word K002 across four exported dispatcher observations (one per phase); total all-tag dispatcher hits 42/32/23/29. Deduplication and 16-byte peek obscure remaining key fields; do not conclude the full key is identical. Strong within-session phase-level correlation at map and constructor, not decoded snowflake, not per-command correlation or reconnect/leaf proof. Next focused static key layout capture; no repeat A/B until layout understood.

## Identity layout report — string-like owned buffer

Build 2383, 7 complete functions, 1 incomplete thunk (+0x677e629 -> +0xe4f72; only jump is evidence), all 5 requested windows, no issues. Constructor +0x86b2a10 saves RDX as source pointer and R8 as count, calls +0x6d28060 with count, alignment 1, element size 1, copies count bytes to allocated destination, writes nested tag 0xb and three words (allocator returned count, destination pointer, original count) at nested+8/+0x10/+0x18. Gain nested+0x20. Hash +0x7040c50 reads key struct +8 pointer and +0x10 count, hashes that byte span and a 0xff terminator; first word not consumed by hash. Strong evidence for owned byte/string representation {capacity, ptr, len}, not yet proof decimal user ID. Participant matched branch uses 32-bit handle at [rsi-0x148], +0xfbfb830 hashes that handle in separate map and returns optional value; original final gain call uses [returned]+0x40. Live call targets in report are v13 call-hook stubs, not original static leaf. Native-map RDX stored as 8-byte key, not a dereferenced pointer. Next full-key diagnostic checks whether decimal parsing equals native-map word and whether constructor/participant hash byte aliases match. No final leaf correlation yet.

## Full-key capture v1 — numeric/string equivalence confirmed, hash budget defect

Windows compilation succeeded after a449a25 closure fix; runtime report build 2383 stock, A1/B1/A2/B2. 28 native map and 28 constructor events (3/3/3/19 each), all constructor keys decimal length 18 and parsed u64 aliases match map aliases in every phase. A and B have distinct byte and numeric aliases, stable in repeat phases. Strong evidence for decimal snowflake-like identity; actual User IDs not independently compared. No participant-hash event: total hash-entry hits 25848/21709/21615/19143 = 88315, all capped. Cause in source: budget consumed before caller filter. All 12 hooks removed, no phase errors. No claim final target correlation, reconnect, or unit tests executed. Revision 2 avoids generic hash entry altogether, observes exact dispatcher nested tag 0xb, lookup from the matched branch and existing minimal leaf call inputs. Filter before budget; separate total and matched counters. All aliases process-local; no raw identity or pointer exports. Gain behavior unchanged. Windows compile/run pending.

## cf53563 merge compilation fix

Windows GNU build at 3d6481d failed with eight E0599 errors: upstream removed LazyIndex::image(). In prepare(), the same image reference was already passed directly to volume_boost::install and used to construct LazyIndex; all experimental locators take &Image, not &Index. Removed redundant LazyIndex parameter from experiment install and use the existing image directly for all eight calls. No changes to hook sites, gain math, identity trace, or upstream locator/cache code. New build and runtime regression pending.

## Full-key capture v2 — distinct participant-to-leaf correlation

Build 2383, stock mode, revision 2, Windows build at 5015c93 succeeded (Cargo reported Finished; no clean rebuild claimed). Report: 395 events, 79 per stage (A1/B1/A2/B2 = 3/16/32/28). All 79 captured dispatcher/lookup/gain-update triples are consecutive sequence numbers on the same thread, with exactly equal dispatcher and leaf gain values. Map values divided by 100 match the leaf sequence to within 1.1e-7. Each phase has a single consistent numeric alias across map, constructor and dispatcher; both string and numeric aliases repeat for A and B independently. Distinct handle/object aliases for A (35 triples) and B (44 triples) persist across repeated phases; same connection alias throughout. No observed cross-target mix-up. All 16 temporary observers removed; no phase errors. A2 reached the 32-event limit (42 actual map/constructor and leaf hits), so no claim about omitted events. User supplied actual IDs separately, but randomized aliases cannot establish direct numeric equality offline; do not commit IDs or report. Observational correlation is strong, not causal proof. No gain changes, reconnect or v13 audible regression test in this run. Next: local exact u64/string comparison against independently supplied IDs, returning only match labels/booleans; then selective A/B gain and lifecycle tests. Never persist process-local aliases as identities.

## Exact identity v3 — A1 false negative from global event interleaving

Windows targeted identity tests at 8a4b723 passed 4/4. Live revision 3 stock A1: 60 events, 12 per stage, exact expected A match 36/36 across map/constructor/dispatcher; no cap or phase error, all four observers removed, expectation cleared. Original validator reported 11/12 triples. Offline analysis of the entire report shows dispatch seq 4, lookup 5, gain-update 7 share a thread and equal gain 1.1324004; constructor seq 6 is on a different thread. All 12 triples match in per-thread event order. One handle and object alias throughout A1. Validator revision 2 groups by thread, requires ordered non-overlapping triples and rejects intervening unexpected same-thread stages, duplicate sequence numbers, unmatched events, missing gain/aliases, incorrect expected ID, or incomplete capture/cleanup. Native revision remains 3; no DLL changes. A/B repeat and reconnect still pending. No causal binding or gain change claimed. Original report and raw IDs not committed.

## Exact identity v3, validator 2 — both IDs confirmed; A2 capped

Windows stock capture at c36f15b: 305 events, A1 11 and B1 18 complete triples, A2 32 captured triples. All 183 recorded identity events match exact expected ID; all 61 observed dispatch/lookup/leaf triples match in per-thread order. A1/B1 passed; A2 capped (40 map and constructor hits, 40 leaf hits, only 32 recorded per stage). Same connection throughout; distinct A/B handle and object aliases; A2 repeats A1 aliases. All 12 observers removed and all three expectations cleared; no phase errors. Map values and gain sequences align in A1/B1; A2 has four ordered value mismatches due to concurrent upstream updates/coalescing or capture truncation, not resolved by the current observational evidence; no claim of one-to-one global map ordering. Do not waive capped data. Validator 3 offers retry of the same phase only if cap is the sole failed criterion, preserving failed attempts, and explicit -StartPhase A2 for a separate continuation report. No native changes. Keep the same process and voice connection through B2, reconnect at A3 as instructed; compare prior and continuation reports offline. Windows script validation pending. Raw IDs and captures not committed.

## Exact identity v3, validator 3 — six-phase stock identity gate passed

Continuation at 57f64ab: A2/B2/A3/B3 each 15 events, three complete triples and nine exact ID matches, all passed on first attempt. All 16 temporary observers removed, all four expectations cleared, no cap or phase errors. Combined with accepted A1/B1 at c36f15b (11/18 triples), six accepted phases have 205 events, 123/123 exact ID matches and 41/41 same-thread non-overlapping dispatch/lookup/update triples, 24/24 temporary observers removed. Capped earlier A2 remains excluded, not retroactively passed. The two reports share process-random aliases and increasing event sequences (accepted A1/B1 61–205, continuation 366–425), consistent with the same process. A2/B2 retain respective numeric/string key, handle and object aliases from A1/B1. After operator-directed reconnect before A3, numeric/string keys remain identical but both users' media-handle and audio-object aliases change; connection alias and dispatch thread alias remain unchanged. Therefore connection pointer equality alone cannot establish session generation. New continuation map values / 100 match dispatcher values in all 12 recorded ordered pairs; dispatcher and leaf values are exactly equal. Earlier capped A2 ordering ambiguity remains recorded; no claim of causal map-to-leaf association from ordering. B3 includes constructor on a different thread between dispatch and lookup, correctly accepted by per-thread correlation. Reconnect was instructed, not independently instrumented; changed handle/object aliases support replacement of native targets. Windows script validator 3 successfully exercised continuation, not the capped-retry branch. Gate 1 stock semantic identity evidence accepted for build 2383 voice updates. No stream identity, replay, mute, reapplication, account boundary, automatic restoration, safe active gain binding or new audible test proven by this capture. Do not retain native addresses or rely on trace adjacency to authorize gain. Raw IDs and captures not committed.

## v14.2 — scoped stock-only shadow, six-phase runtime pass

Report scopeRevision=1, build=2383, mode=shadow-stock, supplied after 4a26724. All six phases A1/B1/A2/B2/A3/B3 passed with three dispatch/lookup/update/matched frames each (18/18 total, nine per user). All counters for other labels, rejected, wrong_lookup, wrong_update, wrong_return, nested, invalid, unbound, replay and expired are zero/false. Independently checked every phase and counter in the supplied JSON. The verified live wrapper path resolves the current lookup return slot plus 0x40 to the setter's object, compares input gain bits, and checks returned result slot. No pointer registry or trace ordering used for this match. The test indicates the installed scoped hooks ran successfully on the tested normal paths, including the operator-directed reconnect phases. No separately supplied unit-test output, clean build log, duration/stress evidence, SEH/foreign unwind, replay events, simultaneous-target stress, mute or active substitution evidence; replay=0 means not exercised. Report contains aggregate counters only, not a raw trace or independently detected reconnect. Stock gain unchanged by design. Keep shadow DLL as known runtime baseline. Do not equate this narrow live pass with complete ABI, lifecycle or production validation.

## v14.2 active v1 — selective A gain and manual restoration evidence (partial)

Initial active report efd55e95: stock 68/68 frames, boostA 49/49 frames, 12 modifications (last input 1.9952623, output 3.9905245), two exact zero and 35 low stock values unchanged. No B events in boostA, so phase failed, isolation not established in that run. Operator heard a clear increase from 199% to 200% for A. Restore report 0d978dee had zero frames and did not clear pending. Subsequent restore report 63346db3: 78/78 complete A frames, 0 modifications, final stock 1.9952623 -> 1.9952623, pending cleared; no errors. Latest report c34fa683 at f1fd504: baseline 12/12 frames (6 each, both end at stock maximum); boostA 49/49 frames (A 19, B 30), A four modified and 15 low stock, B zero modified, two stock maxima and 28 low stock, final A 1.9952623 -> 3.9905245, B 1.9952623 -> 1.9952623. All error, replay, overlap and unknown-label counters zero. Independently recomputed all phase predicates on latest JSON: missing A exact-zero observation is the sole failure; pending_restore=true. This demonstrates selective A setter arguments under both-target traffic, not a fully passed boostA phase or quantified PCM/audio isolation. Earlier exact-zero evidence retained separately; cause of missing zero event unknown. Require restoration of A again, then independent B-only run with fresh baseline and unchanged strict zero/low/non-target/max/restore checks. No change to native code, no waiver of failed phase, no automatic restore. Target-only run is explicit continuation, not a merged full five-phase pass. Raw IDs and captures not committed.

## v14.2 active v1 — reverse isolation and restoration verified

Continuation reports 6ec9e74e (restoreA) and f0b14487 (target B) on 6f56c76, native active revision 1. Independently parsed both full JSON reports and recomputed phase predicates, including equality of dispatch/lookup/update/matched, per-label partition of matched frames into modified/max_stock/zero_stock/low_stock, all error counters, final gain and pending restore. All four phases pass: restoreA 9/9 (three max, six low, no modifications); stock 29/29 (A 19, B 10, both finish 1.9952623 unchanged); boostB 137/137 (A 43 stock including three max and 40 low; B 94 including six modifications, two exact zero and 86 low stock; final A 1.9952623 -> 1.9952623, B 1.9952623 -> 3.9905245); restoreB 16/16 (three max, 13 low, no modifications, final 1.9952623 unchanged). Total 191/191, all error/overlap/unknown/replay counters zero, no pending restoration at end. Combined with earlier A reports, bidirectional selective setter gain, zero/low preservation and manually triggered stock restoration are supported across separate runs. The earlier Boost A phases remain formally failed for missing controls in individual runs; no retroactive pass and no claim of a single continuous five-phase pass. Audible boost A reported previously; audible boost B and absence of audible cross-target change not explicitly confirmed. No PCM measurement, automatic reapplication/restoration, active reconnect, replay, independent mute pathway, SEH or production reliability claim. Unit-test execution logs not supplied. Preserve active v1 baseline and do not weaken validators. Raw captures and IDs not committed.

## v14.3 lifecycle v1 — stock mute/unmute and reconnect census

Report 4e0f7470, build 2383, lifecycle revision 1, all seven operator-directed phases recorded. Parsed full JSON: 22/22 matched explicit update frames (A only: Set50 17, Mute 1, Unmute 1, Set200 3). Set50 last 0.14358729 -> same; local mute 0 -> 0; local unmute restores 0.14358729 unchanged without slider movement; Set200 1.9952623 unchanged. No substitutions, invalid, unbound, replay calls, overlap, expiry, blocked or pending restore in any phase. Join records tag 9 A=2/B=2 and tag 11 A=2, all exact ID-decoded dispatches but all six rejected by the strict chain predicate because lookup=update=0, not because of observed object/ID mismatches. Other error counters zero. Idle includes five tag 29 dispatches; tag 29 also present in every action window. Leave includes four out-of-census tags; Join has additional tags 4/5/6/7/8/12/27/28/29 and one out-of-census tag. Do not equate any tag with lifecycle generation solely from this census. The tag 9 leaf has not been exercised. No independent detection of reconnect or proof of effective initialized gain; no active mute/unmute test or native reapply yet. Successful runtime guard and capture imply a usable Windows build, but unit-test output not supplied. User recalls audible B change tentatively; no controlled PCM or audible non-target confirmation. Do not repeat previous multi-action listening protocol.

## v14.3 initialization helpers — static capture b90ff837

Build 2383, five validated call targets, five complete bodies, 549 decoded instructions (84/35/53/305/72 respectively), zero capture issues. Independently parsed JSON. 0xa99ae90 hashes key via 0x7040c50 and compares candidate via 0x677e629, returns keyed entry or zero; its bucket stride is 0x208 and return adjustment -0x1f0. Also called at +0xfadb63b and +0xfadc214 in +0xfada080. 0xfaf30b0 copies f32 [RDI+0x34] to [RSI+0x34], plus byte +0x38, dword +0x30 and other fields through helpers. No gain arithmetic. 0xfac0cf0 assembles related records through helper calls; 0xfae6900 compares 32-bit lists and scalar, hashes key, dispatches candidate list-change operations at +0xfae6b96/+0xfae6c1b/+0xfae6c82; 0xce10310 loops over 32-bit values and compacts entries according to predicate +0xfaf1c60. Exact semantics of these lists/flags are unproven. No direct known leaf gain call in any of the five bodies; transitive calls not ruled out. No runtime observations in this capture.

## v14.3 consumer capture e3f9c317 — map geometry, packet path

Full JSON parsed: five validated call targets, five complete bodies, 3814 instructions (178/154/94/292/3096), zero issues. 0xa9aac80 matches prior map geometry: hash/equality, existing value copy/replace size 0x1f0, new bucket copy 0x208 (24-byte key + 496-byte value), sentinel on insertion. Archive 029 confirms tag 9 copies helper record including gain from rbp+20 to rbp+380 before map insertion; tag 11 store at bucket -0x1bc corresponds to value +0x34, associated guard at -0x140 -> +0xb0, handle -0x148 -> +0xa8. Static layout consistency, not live field verification. 0xfaf1c60 searches integer key and lists, returns boolean. 0x10247b77 and 0x10246597 act on handle-keyed state, latter builds a large record and calls +0x1034bb94 at +0x10246ac4; exact media object type unproven (its R14+298/+2a0 reads are not evidence of same gain structure). 0xfada080 handles packet-like lengths, network-byte-order fields (bswap/rol), sequence state at participant +0x1e0/+0x1e2/+0x1e4, counters and timestamp conversions. No direct calls to verified 0xfc827b0 or 0xfbfb830 in any of five bodies; transitive paths not excluded. Stop broad traversal of this packet path. Archive 030 leaf refs only list the two known setter calls; may be inline writes or different initialization. Archive 029 lookup refs list 17 sites including independent callers. No runtime evidence or mutation.

## v14.3 gain-field census 1cef2dc8 — factor path and bounded negative result

Parsed complete JSON in Python: build 2383, 9 scans, 203 hits, 192 field-shaped decodes, 157 grouped candidates, 15 captured bodies (10 complete, 5 capped at 1100), 10674 decoded instructions, zero issues. Immediate gain/product scans each hit cap 64; six SSE scans and factor immediate scan below cap. Known setter positive control exact. The 12 ranked store candidates all use RBP-relative stores in stack-framed functions; numeric offset matches are not object identity evidence. In +0x348347f the three offset matches concern a stack aggregate, including factor 1.0; a later 0x108-byte copy from rbp+0x1f0 changes relative geometry. Do not equate this with the known audio object. Six unbounded leaf sites around +0xfc82618/+0xfc82628/+0xfc82639/+0xfc82649 and known +0xfc827b7/+0xfc827c7 were not among the 12 ranked bodies; no claim of exhaustive scan or complete initialization. Independent lookup callers all validated: +0xfaf3390 collects data/getters; +0xfae1c20 traverses map and invokes getters/other helpers; +0xfaafab0 checks participant+0xb0, looks up handle +0xa8, uses returned pointer +0x40, then calls +0xfc82600 at +0xfaafc05 with XMM1 loaded from participant+0x1dc. Nearby stores to object+0x2a4 and +0x298 suggest a separate factor mechanism, but its semantics and full body not established; do not overwrite it. No alternate direct call to known gain leaf identified in these captures. No new runtime evidence. Previous working explicit tag11 scope remains unchanged. Stop broad field/packet searches; reapply through existing command path is now priority.

## v14.3 Same200 a9427b35 — no explicit gain update

Complete JSON parsed: one operator-completed stock-only Same200 phase on build 2383, lifecycle revision 1. User reported first attempt misclick and second correct attempt; supplied report has only one phase, and separate script runs use new GUID report filenames and fresh native run state. Accept operator report of correct second attempt; first capture not supplied and not combined. All A/B/other direct and replay labels zero, tag9/tag11 zero, nine background tag29, all other tags zero, no invalid/unbound/replay/overlap/expiry/blocked/pending restore. No observed reapply through known dispatcher paths in this action window. Not independent proof of UI event delivery, deduplication layer, or impossibility of a separate reapply API. No native mutation or acoustic claim.

## v14.3 producer capture 8a6d238b — same-max update observed

Build 2383, count-only capture revision 2. First script preflight failed before hook installation because a recorded return address was mistaken for a CALL; 6c480d2 validates the known outgoing conversion call instead. Latest full JSON parsed: four exact checks passed, all four observers removed, no issues. Idle slider/map/receiver/task and matched A=0; Same200 each count=2, A 2/2 matched, both max_stock, last gain 1.9952623 unchanged; Set50 each=14, A 14/14 low_stock, last 0.14358729 unchanged; Restore200 each=3, A 3/3 max_stock, last 1.9952623 unchanged. B/other/replay/error counters zero in all phases. Total 19/19 matched. Counter deltas verified, but entry counts are not independently keyed or causal. This contrasts with earlier a9427b35 zero-event Same200; the UI action can reach the known stock setter at displayed 200%, but pre-click stored bits and actual UI event delivery are unmeasured, so no universal no-op suppression or guaranteed same-value reapply. No automatic reapply or native call scheduling proven. Do not repeat this test solely to reconcile earlier negative. No raw IDs committed.

## v14.3 active mute build checkpoint — 13c04a0

Operator supplied Windows GNU cargo output for dev-fast: 13/13 volume_scope_tests passed, 0 failed, 42 filtered out; phoenix-loader built successfully. No runtime mute/unmute phase executed: script stopped at executable SHA guard after injection launch, and the subsequent file metadata/hash verified build 2498 instead of 2383. Do not claim active mute passed, or assume scope hooks installed on the new binary. Preserve both the last 2383 runtime evidence and the successful source build. No 2498 static or runtime capture yet.

## Build 2498 offline census — 1737b4a

Operator built and ran sigscan volume-check revision 1; full 96-line report parsed. UI inverse 0x667e485, inverse math 0xbb70180, slider 0x6487e23, forward 0x6509bea, audio handoff 0xaeaebda, conversion 0xcfb8268 located. User/stream operation matched zero, gain command rejected, participant update locator matched zero. Exact 32-byte gain leaf unique at 0xfc47640, two code refs (0xcda71e9/0xcda8e06), no pointer refs reported, both in dispatcher 0xcda4590..0xcdac9d3 (33859 bytes). Old cap and update lookup/send raw anchors each unique; old replay and caller anchors zero. Update block at 0xcda71a5 preserves gain store [RSI-0x1bc], guard [RSI-0x140], handle [RSI-0x148], call 0xcda71d4 -> 0xfc9faf0, result slot dereference +0x40 then same gain leaf. New return-slot access [RBP+0x820]. Cap literal candidate RVA 0x12ae7ea0 not read by first report. Replay semantics and tag table, key layout, argument ABI, caller and unwind still unvalidated. No active or shadow runtime evidence on 2498; retain all 2383 gates.

## Build 2498 full scope capture — 3272ca4

Operator built sigscan in 1.90s, exact leaf and three call edges validated. Full report parsed locally (6705 lines, 6457 dispatcher instructions, 86 lookup instructions, no MISS, one direct dispatcher reference). Stock cap literal RVA 0x12ae7ea0 = f32 2.0 bits 40000000. Dispatcher entry 0xcda4590..0xcdac9d3, table 0x17c2d7f8, tag minus four, table values not captured in revision 1. Candidate tag11 branch 0xcda566a copies record +8/+0x10/+0x18 and loads f32 +0x20; equality JNE 0xcda573a -> 0xcda71a2; update lookup 0xcda71d4 -> 0xfc9faf0, leaf 0xcda71e9 -> 0xfc47640. Second lookup 0xcda8dda same target, gain clamped from [RBP+0x1f4], leaf at 0xcda8e06, subsequent byte flag +0xfc47660; tag9 reachability remains unproved. Lookup 0xfc9faf0..0xfc9fc35 takes EDX (store [RSP+0x2c]), returns null or slot via +0xc8. Sole direct caller 0xcd3f6f2 in 0xcd34a50..0xcd442bf sets RCX out, RDX connection, R8 nested record, R9 context, stack +0x20/+0x28 pointers and +0x30 u32. Callee eight pushes, 0x938 stack frame, RBP=RSP+0x80; reads [RBP+0x920/+0x928/+0x930] consistent with incoming args 5/6/7. **Changed return evidence:** update writes dword 2 to saved output pointer at 0xcda71ef..71f6, invokes cleanup at 0xcda7203 and 0xcda7f9d, then jumps to shared epilogue 0xcdabdb0 without reloading RAX. Caller reads [RBP+0xea70] at 0xcd3f70c, not RAX. Do not retain 2383 RAX==out success predicate as 2498 ABI invariant. Candidate revised verification should read the validated live output tag after original completes; not implemented. Conversion tail 0xd0f2140..0xd0f222a builds outer tag 0x8000000000000002, inner tag 0xb at stack+0x30, key +0x38/+0x40/+0x48, gain +0x50, call 0xd0f21ff -> 0x5d97f0. Existing command handoff locator rejects; no safe independent invocation established. No runtime tests on 2498.

## Build 2498 structural scope locator — 459a533

Operator built sigscan successfully (17.91s). Full 80-line report inspected; 12/12 printed addresses match prior offline capture, all 21 dispatch table indices captured, index 7 = 0xcda566a (tag11), index 5 = 0xcda5e5a (tag9). Raw reference blocks confirm direct rel32 CALLs at 0xcda71d4/0xcda71e9 and 0xcda8dda/0xcda8e06 target common lookup 0xfc9faf0 and leaf 0xfc47640, caller 0xcd3f6f2 targets dispatcher 0xcda4590. Raw bytes also confirm output dword 2 store and caller read of output slot. Locator passes offline; tag9 replay reachability and runtime behavior remain unverified. No new runtime evidence yet.

## Build 2498 stock-only scope runtime — 70eafa19

Full JSON independently parsed: build 2498, scope and shadow revisions 1, output-tag-2, six phases passed. A1/B1/A2/B2/A3/B3 matched 6/9/3/3/12/12; A total 21, B total 24, all 45 dispatch=lookup=update=matched. Six max_stock, 39 low_stock, zero zero_stock, modified, rejected, wrong_lookup/update/return, nested, invalid, unbound, replay, replay_unbound, overlap; expired/blocked/pending false, other label empty. Last gain at 50% 0.14358729, at 200% 1.9952623, unchanged input/output. A differs from historical 2383 operator selection; no raw identifiers recorded. Post-operator-reconnect explicit manual updates 24/24 matched; reconnect itself not in an armed phase and no pointer identity snapshots. Tag census disabled in this mode; zero tag counters do not imply absence of background commands. New dispatcher wrapper/output-tag policy validated for observed ordinary explicit updates, not replay/foreign unwind or automatic reapply. Source build and runtime evidently executed; 14-test console log not supplied, do not claim unit-test result. Gate stock-only voice identity on 2498 passed.

## Build 2498 bounded active runtime — facf970e

Full JSON independently parsed and checked: build 2498, active revisions 1, output-tag-2, target Both, all five phases passed. Stock A10/B15 (three stock maxima each); boostA A42/B10, A six modifications, two exact zero and 34 low, B three stock maxima and seven low, final A 1.9952623 -> 3.9905245 and B unchanged 1.9952623; restoreA A15/B0, three stock maxima, final 1.9952623 unchanged; boostB A7/B27, A three stock maxima and four low, B five modifications, two exact zero and 20 low, final B 1.9952623 -> 3.9905245 and A unchanged; restoreB A0/B12, three stock maxima, final 1.9952623 unchanged. 138/138 dispatch=lookup=update=matched, all counters partition correctly (11 modified, four zero, 18 stock maxima, 105 low); other/invalid/unbound/replay/replay_unbound/overlap/rejected/wrong lookup/update/return/nested all zero, expired/blocked false. Pending restore false/true/false/true/false. Manual restoration verified on target only; no independent PCM, acoustic measurement, local mute menu action, replay/reconnect while active, automatic restore or foreign unwind verification. Initial duplicated PowerShell command failed before script launch; subsequent complete run accepted. Unit test console output not supplied (15 expected); runtime successful, not a unit-test pass claim. No raw IDs committed.

## Build 2498 active mute/unmute — 8b16cb84

Full JSON independently parsed and checked (build 2498, active/2498/snapshot revisions 1, output-tag-2, seven snapshots all passed, issues empty). Boost-start zero; boost200 3/3 matched all modified, last 1.9952623 -> 3.9905245; mute adds exactly one matched stock-zero, no additional modification, last 0 -> 0; unmute adds exactly one matched modification, last 1.9952623 -> 3.9905245; finish remains 5 matched/4 modified/1 zero. Separate restore phase: restore50 8/8 low_stock last 0.14358729 unchanged; restore200 cumulative 11/11 (8 low, 3 max_stock), last 1.9952623 unchanged, pending false. Distinct event total 16/16 (not sum of cumulative snapshots). All report error counts and B/other/replay labels zero, all partition and exact match invariants hold; expired/blocked false. Local menu mute/unmute operator-directed; no independent UI/mute-state or PCM measurement. One unchanged connection, no active reconnect, replay, foreign unwind or auto-restore established. No raw identifiers committed. Active local mute/unmute gate passed.

## Build 2498 named command census — 85155ff

Operator built and ran sigscan successfully (25.60s). Full 173-line report read. Two validated rows each for get_pending_reply and set_pending_reply; get_state zero in this row-shape test (not proof of unsupported command). Two contiguous runs of 10 rows each around reply controls, no cap. Independently found set_local_volume rows 0x1705ab60 -> 0xa6c9770 and 0x170ad030 -> 0xab1e010; set_local_mute rows 0x1705ab90 -> 0xa6c9900 and 0x170ad060 -> 0xab1e1a0. Other four exact candidates zero. All four entry bodies 91 bytes, copy 0x48 argument bytes, store client at +0x48, initialize state +0x50, allocate/copy 0x58 bytes, return box and candidate future vtable. Volume vtables 0x17042208/0x170b4268, mute 0x17042268/0x170b42c8. These are command entry constructors, not the actual poll or volume operation. No schema, units, locality, account selection, completion or same-value reapply proven. Do not call yet.

## Build 2498 named volume poll detail — 1fe4b46

Operator built and ran sigscan in 2.33s. Both uploaded files read; standalone report 246 lines, console transcript 269. Both registry and future layout validations passed. Poll functions 0xa4e88b0..0xa4e89dc and 0xa91a9a0..0xa91aacc, 300 bytes/86 instructions each, complete linear decode. Both look up exact `user_id` (length 7) via 0xa769415 and `volume` (length 6) via 0xa77250e, test returned dword 0xffffffff, then pass client RCX, parsed word RDX, f32 XMM2 to common handler 0xafb3e30 at 0xa4e899f/0xa91aa8f. Handler not captured: direct-call size zero means no exact accepted unwind bounds, not empty function. Poll initial state 0, argument cleanup, writes state 1, returns; no observed pending/resume path in either poll body. Outer JSON runner completion and internal scheduling still untested. Neighbor rows include `local_volume` 0x1705ab78 -> 0xa6c97f0 and 0x170ad048 -> 0xab1e090; `local_mute`, `set_voice_output_volume`, `voice_output_volume` separately. Getter not yet analyzed. Literal-selected callee filter found zero; exact field parsers need targeted capture. JSON scalar representation (string vs number), scale/clamp, side effects, same-value behavior, account ownership and end-to-end command execution remain unverified. No commands invoked.

## Build 2498 command path — 8bb59db

Operator built and ran sigscan in 2.47s; standalone 577 lines and transcript 598 lines, standalone contained in transcript (Python checked). Both named-command field parsers captured fully: 0xa769415 (196 bytes/51 instructions), 0xa77250e (221 bytes/57). Shared lookup 0xba52aa0; ID scalar helper 0xcb335b0 returns a discriminant and RDX payload; volume scalar helper 0xa7600ae feeds f32 at output +4. Scalar representation still requires the helper bodies. Shared setter 0xafb3e30 has no unwind record; first four instructions are `mov r8,rdx; xor edx,edx; movaps xmm3,xmm2; jmp 0xafb5470`, a 13-byte thunk, followed by int3 padding. The remainder of the unbounded 512-byte preview belongs to neighboring code, not the setter. The previous entry-jump-only follower did not follow this fourth instruction. Zero second argument semantics unproven. Both getter constructors (91 bytes/31 instructions) validated, vtables 0x17042228/0x170b4288 size 0x58 align 8, poll 0xa4e8a50/0xa91ab40 (372 bytes/99 instructions each, complete). Both parse user_id using same helper then call 0xafb3260 at 0xa4e8ad8/0xa91abc8, return f32 in XMM0 to result conversion. No observed pending/resume path in getter poll; error/unwrap paths present. No live request, no confirmed scalar JSON encoding, unit scale, side effects, account or same-value behavior. Do not treat adjacent unbounded preview code as setter evidence.

## Build 2498 named command core — e7708ae

Operator built sigscan in 2.34s and supplied standalone output (713 lines) matching the console transcript (734 lines). All five bounded roots complete: setter 1839 bytes/412 instructions, getter 356/89, ID conversion 238/62, f32 conversion 131/39, field lookup 33/10; 2597 bytes/612 instructions total. Decoded actual referenced constants: f32 200 at 0x12b18fc8, f32 100 at 0x12ae7bb8, f64 100 at 0x12c314c8, 1 at 0x12ae8200, 20 at 0x12fa8938, 6 at 0x16af67d0, 1/2.8 at 0x170d59e0. Setter clamps finite input in 0..200, performs inverse-curve-shaped math and snaps to 100 if absolute distance of transformed coordinate from 100 is <1; math callee identities inferred, not fully established. Conditional target-ID early exit (0xafb55ba), reason not established. Calls 0xafb56fd -> 0xac96f10, 0xafb5708 -> 0xa8f6c0, schedules task-like 0x5a8-byte object via 0xafb58c3 -> 0xad07e30, calls 0xafb58e3 -> 0xafb3b90 and 0xafb590c -> 0xafb6500 with ID, literal default, 7-byte length, clamped value and flag; conditional 0xafb5a5e -> 0xb06f930 with literal user and ID/value/flag. No claim of locality, downstream dedup, transport success or absence of sync. Getter uses 0xc867e10 at 0xafb32a4, returns XMM0 unchanged after reference/TLS housekeeping. ID scalar conversion delegates to visitor-like helpers (0xcb440e0 and 0xded810), volume conversion to 0xcb6a190/0xa2b7d0d; JSON string ID and numeric ok response are test hypotheses, not established external schema. No runtime requests executed in capture.

## Build 2498 named getter probe revision 1 — b19fd3c9

Operator built loader successfully in 13.06s, launched stock-only read probe and manually set A=50/B=200. First request rejected at main_is before local_volume (main account mismatch or unavailable). Follow-up local PowerShell check: device_prefs.json exists, requested account cache.sqlite exists, desktop.main_account key absent. No getter execution or response evidence; no claim of external schema or scale. No raw IDs recorded. Revision 2 permits absent key only in the explicit-account read experiment, requires a valid JSON preferences object, rejects malformed or contradictory key, binds to a unique retained client verified by get_state, checks preference presence and identity and retained-client snapshot before and after read. Existing general command selection and store behavior unchanged. No writes to device_prefs or setter commands. Compilation and live retry pending.

## Build 2498 named getter revision 2 — 91dbb106

Full JSON parsed. Initial operator-confirmed A=50/B=200 returned numeric ok A=14.358729362487791 and B=199.52622985839844. Runtime revision 2 explicit account selection, get_state checks and string-ID named getter requests completed for both. Script incorrectly compared raw values to UI percentages and stopped. Both agree within 0.000001 with previous rounded stock setter gain times 100 (50: 0.14358729 * 100; 200: 1.9952623 * 100). Formula 100*0.5^2.8 and 100*10^(6/20) also agrees within f32 rounding; two points do not establish whole curve or setter input semantics. No setter invoked. Not a completed A/B isolation test: A200/B50 remaining. Script report revision 3 retains runtime API revision 2, compares the two independent raw references at tolerance 0.001 and records UI and raw expectations. No rebuild needed. Unit test console log not supplied.

## Offline candidate voice policy

Python independently evaluated the reference forward curve against uploaded 91dbb106: f32(100*0.5^2.8) = 14.358729362487793 and f32(100*10^0.3) = 199.52622985839844, agreeing with the returned numbers to JSON floating representation precision. Calculated gain at 199/200/201/250/300/400 UI = 1.981527/1.995262/2.005239/2.494078/2.992893/3.990525 under the continuous linear-above-stock proposal. These are computations, not additional live captures. New Rust test-only policy has 8 tests, not compiled/run at authoring time (Rust compiler unavailable in authoring container). No change to production behavior, no setter execution, no reapply or PCM evidence. Live getter v3 pending.

## Offline policy checkpoint — 037cadc

Operator ran rustc --edition=2024 --test crates/runtime-desktop/src/volume_policy.rs and executed binary: all eight tests passed, zero failures/ignored/filtered, 0.00s reported. This validates only the pure candidate math and substitution predicates, not runtime integration, PCM or native setter. Added nine pure preference tests; new suite pending execution. No participant IDs or live account data recorded.

## Offline preference checkpoint — cfedf12

Operator built and ran standalone rustc policy suite, 17/17 tests passed, zero failed/ignored/measured/filtered, 0.01s. All nine preference tests passed, including capacity and account isolation. Model remains test-only, no native state or disk persistence. Upstream merged at 4298165, full tree/overlap verification passed; Windows compile/regression of merged source pending. Existing live getter v3 and reapply still unverified.

## Merged Windows compilation — aa54ea9

Operator fast-forwarded cfedf12..aa54ea9 and ran cargo +stable-x86_64-pc-windows-gnu test -p phoenix-runtime-desktop --profile dev-fast --lib volume_. Compiled in 52.79s; 44 passed, 0 failed/ignored/measured, 43 filtered, 0.01s. Breakdown: 4 identity, 1 account preference, 3 minimal, 4 probe, 8 math, 9 preferences, 15 scoped. No live runtime regression or new DLL launch established. Added 11 offline transaction tests, pending execution.

## Offline transaction checkpoint — 4226025

Operator built and ran standalone rustc policy suite, 28/28 passed, 0 failed/ignored/measured/filtered, 0.01s. Eleven transaction tests passed, including reply/observation ordering, recovery, stale ticket and reconnect rules. No live execution. Added 12 test-only coordinator tests; pending compilation/run.

## Offline coordinator checkpoint — 0364dd4

Operator built and ran standalone Rust suite: 40/40 passed, 0 failures/ignored/measured/filtered, 0.31s. Twelve coordinator tests passed; not evidence of actual queue drain, native retirement or runtime behavior. Added nine storage tests, pending Cargo compilation/run. No native hooks changed.

## Native-first crosswalk 2498 — 12513cb

Operator built sigscan in 21.69s, exact executable hash guard completed; full standalone 218 lines contained in 264-line console transcript (Python checked). UI and conversion locator passed. Conversion target 5f6ac5 confirms finite clamp raw 0..200 /100, nonfinite fallback 1. Receiver 2 raw matches, 1 candidate after 100/200 constant and bounds filter, entry d9bcf7a, cap d9bcfe3, sole direct ref e3ce95e. First post-clamp consumer d9bd014 -> d9d83d3, second d9bd05f -> d9f1bb5 conditional on d9bd235. UI, receiver and conversion load same 200 literal 12b18fc8. Strong 2383 shape/ABI correspondence; no live validation or full consumer classification. See NATIVE_SITE_CROSSWALK.md. Next focused bounded receiver/consumer capture; no runtime modifications.

## Native receiver follow-up — d26fb92

Operator built sigscan in 2.94s and supplied two matching outputs (305 standalone lines exactly matching console lines 26–330 of 331, Python verified). Reference guards passed. Caller 2860 decoded instructions, receiver 113/398 bytes, map consumer 84/280, task constructor 20/70; 217 instructions/748 bytes across three exact bodies. Predicate d9bd235 missing unwind bounds (one MISS), not a compiler error. Map stores raw f32 unchanged at bucket+28, flag at+24; task writes outer3e/subtype8000000000000012, scalar+28 or zero depending on BL. Static correspondence with 2383 established. No new SHA invocation in this transcript, prior guard and reference checks passed. No live dispatch, persistence or sync confirmation. N2 can begin with named state consumers; remaining N1 gaps tracked in crosswalk. No runtime modifications.

## Native state capture — c5bd23e

Operator ran reference script, both SHA guards passed, standalone 619 lines match console 20–638 of 640 (Python checked). Getter source c867e10 316/82, event wrapper ac96f10 566/151, default afb6500 689/173, user b06f930 798/194: four complete bodies, total 2369 bytes/600 instructions. Getter returns f32 from 24-byte hash bucket unchanged, default 100. Default branch records f32 and schedules work; user branch constructs record and passes to d6f8eb6. No direct proof of persistence, sync, writer/reader identity or extended values. See NATIVE_STATE_TRACE.md. Next targeted static follow-up script pending run. No runtime changes.

## Native state follow-up — 378968c

Operator completed script, both SHA guards passed, 322-line standalone matches console lines 22–343 of 345 (Python verified). Three complete roots: afb3b90 507/105, b0332a0 387/99, d6f8eb6 199/61; total 1093 bytes/265 instructions. Native task capture, guard release-like helper and intermediate record copy classified; no direct persistence or network proof. Both literal searches succeeded: audio_context_settings 1 literal/2 shown loads; settings-proto 11 literals/11 shown loads. Next bounded literal neighborhoods and optional immutable cache metadata census. Python census passed a synthetic privacy/unchanged-bytes/WAL-skip fixture; actual Windows script/cache pending. No runtime changes.

## Native sync anchors — 6226412

Operator report 318 physical lines (Python inspected), exact 2498 SHA and end marker. Six aligned neighborhoods present, 294 printed instructions total, no MISS. Two audio_context_settings branches resemble generated field-error context; four settings-proto neighborhoods resemble route construction. No proven serialization/merge or sync boundary. Cache census skipped by Discord process guard, so not a cache test. Next run only existing metadata helper while client closed; no rebuild/runtime change.

## Cache census follow-up

Operator confirmed Discord process guard passed. `python` emitted only `Python` (likely Windows alias; not independently verified); `py -3` executed helper successfully. One anonymous cache found, status nonempty_wal_skipped, caches_truncated=false. No table or key evidence yet. Do not delete/checkpoint original WAL or start Phoenix to clear it. Added explicit `--wal-copy` option: closed-client requirement, copies database and nonempty WAL to OS temp, no original SQLite connection, no SHM copy, reads copy with mode=ro (not immutable), explicit connection close then temp cleanup; checks source metadata before/after copy and after query, discards results if changed. Metadata checks are not a transactional live snapshot; keep all Discord processes stopped. Original default immutable skip unchanged. Temporary copy contains private data locally; never upload it, and abnormal process termination may leave temp directory. Only anonymous existing metadata report is intended for sharing. No runtime changes, new option not executed yet. Next run only metadata helper via py -3 with --wal-copy and same closed-client guard.

## Cache census Windows result — 15b231a

Closed-client guard passed. Python Launcher ran --wal-copy, one cache / 23 ordinary tables / no truncation / status ok. Only meta in known_tables, reported match has empty exact_keys and key_patterns_present. No matching fixed key/pattern reported; no data values or raw database supplied. Successful bounded metadata census, not proof of absence of native storage or original-byte hash verification. No runtime changes. Next stock-only retention control, then narrow passive transport observation only if needed.

## N2 synchronization diagnostics (2026-12-06)

Detailed observations and limitations: [NATIVE_STATE_TRACE.md](NATIVE_STATE_TRACE.md).

| Checkpoint | Executed result | Limits |
| --- | --- | --- |
| ab6855a | Exact 2498 SHA guard; audio-settings literal scan exit 1, AUDIO_SETTINGS_UPDATE scan exit 0 with two xrefs. | Negative literal search is not absence of route. |
| 75bceab | Two bounded disassembly neighborhoods; direct call between the functions found. | No direct native merge or dispatch direction established. |
| 15398cc | WASM source compiled on Windows; initial packing blocked by missing wasm-opt, subsequently installed and initialized. Host compile 46.194 ms. Three REST registrations; both Gateway subscriptions not-in-this-build. | Registration alone does not establish traffic delivery. |
| 30e9879 / e1e8db0 | Two HTTP 200 PATCH settings-proto/1 responses; operator confirmed change then restoration. | No payload fields, exclusive route or native persistence proven. |
| 5453d41 | 11/11 synthetic wire fixture groups passed equivalent JS validator (six positive, five rejected subset cases). | Fixture validity only, not production containment or live merge. |
| b49e1b1 / 262a3a2 | WASM v0.1.1 installed, host compile 53.9053 ms; four PATCH HTTP 200 responses with shape=ok and field 16 present. Operator also tested stream volume. | Counts are wire entry occurrences, not unique keys or complete snapshot proof. Four standalone Rust shape tests not reported as run. |

| Response sequence | User entries / explicit volume | Stream entries / explicit volume |
| --- | --- | --- |
| 1 | 137 / 137 | 61 / 60 |
| 2 | 137 / 137 | 61 / 60 |
| 3 | 137 / 137 | 62 / 61 |
| 4 | 137 / 137 | 62 / 61 |

Both maps were present in successful settings-proto/1 responses. No actual keys or float values were decoded. The stream count increase is consistent with a newly materialized setting, not proof of its identity or precise action correlation. No alternative audio-settings callback visible. The probe was read-only; no above-stock writes or request mutations. Native lifetime, incoming merge, outgoing containment, stream amplification and N3 remain unverified. No new tests executed in this documentation consolidation.

## Repository maintenance (2026-12-06)

A temporary Git repository with the proposed diagnostic allowlist and nested
ignore rules passed 22/22 git check-ignore cases: 12 permitted source,
configuration, lockfile and synthetic fixture paths; 10 ignored build,
private report, credential-file and unapproved paths. This verifies the
proposed rule subset, not the operator's entire local working tree. No native
experiment or audio code changed. Actual workspace Cargo.lock capture and
the two route / four shape standalone Rust tests remain pending; the review
environment has no Rust toolchain.

### Maintenance completion: Windows results (d4f3b34)

Operator successfully pulled the maintenance commit and ran both standalone
Rust suites: routes 2/2, shape 4/4, no failures or ignored tests. The standalone
shape compile produced one dead_code warning for Error::label, used by the
full plugin. Git status listed only the nested diagnostic Cargo.lock in the
diagnostic directory. The supplied Cargo-generated lockfile was parsed as
TOML v4, 41 distinct packages (38 crates.io dependencies and three local
crates), with all dependency names resolved within the lockfile and registry
checksum strings structurally valid. No dependency update or regeneration:
the original 9393-byte file is tracked, SHA-256
b6a2741815d868ec72c150d18fed6df33d0660db125043c624993a75ebc383fe.
This is structural validation, not a registry checksum audit or a fresh
cargo metadata --locked / WASM build. Repository maintenance complete for
the agreed scope; next action remains N2.5. No runtime source changes.

## N2.5 native scalar source (2071b6c)

Static PE capture passed both hash guards; complete 377-byte ac05650 body (100 instructions) and two reported direct getter code refs, zero pointers. Named getter afb3260 and deferred source ac05650 both call c867e10; the latter preserves the returned f32 unchanged to XMM0, with a separate low-byte flag. No runtime or serialization/persistence evidence. Historical task layout suggests audio command path. Recovered earlier setter callback table evidence; next bounded dispatch/callback capture pending. See [NATIVE_STATE_TRACE.md](NATIVE_STATE_TRACE.md).

## N2.5 native map callback (73ce814)

Exact-reference static capture: two complete bodies, 595 bytes total, 135 decoded instruction lines. Verified callback slot +0x20, candidate ae53730 -> b8ac840, and post-callback map-shaped processing at +0x670 -> c8dc690. No native writes performed; actual writer body, sync and persistence remain open. Next two-body capture pending.

## N2.5 native map writer (4657e97)

Exact-reference static capture; standalone 313 lines exactly match console 22–334 of 336. Both SHA guards passed. Two complete bodies, 1290 bytes / 302 decoded instructions. b8ac840 matches native map lookup and float offset, compares default/prior value and forwards unchanged scalar in 16-byte record to candidate insertion helper. c8dc690 processes two old/new map pairs and returns vector-like changes. No additional upper clamp in captured writer body, no live above-stock writes, no proven storage or sync. Move to bounded sync-boundary capture; see NATIVE_STATE_TRACE.md.

## N2.5 static sync boundary (a6c7bfc)

Exact-reference capture passed both hash guards; 959 report lines match console 23–981. Three complete bodies (4827 bytes, 944 instructions). c867260 updates native state; two route roots share formatting helper 0f21442. No verified outgoing scalar/HTTP method link or persistence verdict. Static discriminator closed as inconclusive; next scoped runtime route-origin proposal recorded in NATIVE_STATE_TRACE.md, not implemented or tested.

## N2.5 Runtime Route Origin implementation

Source review only. Three unit tests authored; Windows compile, linking and execution pending. No new runtime results. See [RUNTIME_ROUTE_ORIGIN.md](RUNTIME_ROUTE_ORIGIN.md).

### First Windows build attempt (8f8d83e)

Operator pulled successfully. The opt-in runtime unit-test build stopped before linking with E0277: sha2 0.11 digest output does not implement LowerHex. Compiler also reported deprecated AtomicUsize::fetch_update and recommended try_update. Changed the fingerprint comparison to a fixed 32-byte array (same reference hash), copied the finalized digest bytes directly, and adopted try_update with the same ordering and reservation semantics. No diagnostic scope changes. Tests and loader/injector build did not run; retry pending. No live trial.

### Windows build verification (02aa987)

Targeted route-origin tests passed: 3 passed, 0 failed, 119 filtered out. Optimized dev-fast test build 18.21 s. Loader/injector build succeeded in 16.30 s. No warnings in supplied console output. Runtime unwinding, fingerprint arm and route origin remain untested. Explicit-DLL injector still applies staged Phoenix updates from ordinary Sunbird home; preflight requires no staged directories and exact reference SHA-256. Next one bounded stock-only trial, no rebuild.

### Runtime Route Origin live trial

READY; two matching events, each captured 32 frames, with 30 identical ordered Phoenix RVAs. Operator reports near-immediate change-to-log appearance; latency unmeasured. Missing PHOENIX_HOME parent prevented locator cache save; no failure of observed stack capture. No request-body, scalar, persistence or merge verdict. Next bounded static return-address range mapping; no new runtime test or rebuild.

### Runtime route stack range mapping (70c78ee)

Exact-reference static report; 30/30 mapped, 30 distinct ranges, all return-1 probes and length arithmetic verified locally, 67387 aggregate range bytes. No MISS. No symbol/serializer verdict. Next four observed caller bodies, 7119 bytes, pending static capture.

### Observed route caller capture (8ef4b56)

1457 report lines exactly match console 23–1479; four complete bodies, 7119 bytes / 1426 instructions. Three indirect dispatch calls and one corroborated direct frame 21-to-20 call. No semantic serializer verdict. Next bounded metadata census; synthetic self-test and reference run pending.

### Rust metadata census (2823cea)

Python Launcher 3.14.7; synthetic self-test passed; exact-reference PE census completed. One rustc path hash (73dc9167f1cd099e525c9ade2e068d1907b78564), one hashbrown 0.17.1 source-path version, no other allowlisted markers. Public Rust source/issue corroborate revision 1.99.0-nightly (2026-08-01). No codec, ABI or build-flag proof. RIFT deferred. Outbound aggregate diagnostic proposed for approval only; not implemented or executed.

### Outbound aggregate diagnostic implementation

Source review only. Five new synthetic tests plus three existing route-origin tests pending Windows compile/run. No live evidence. Lockfile references existing base64 0.23.1 package; --locked build verification pending. See RUNTIME_OUTBOUND_SHAPE.md.

### First outbound Windows build (2ad5195)

Locked test compilation succeeded (1m 51s), without warnings in the supplied output. 7/8 targeted tests passed; categories_and_map_separation panicked in the synthetic len_field helper because its 135-byte audio field exceeded the one-byte length limit. Parser classification assertion not reached. Fixed test-only varint length generation, asserted the combined case crosses 127 bytes, added explicit length boundary test (0, 127, 128, 16383, 16384). Nine targeted tests now expected. Production parser and scope unchanged. Retry pending; loader/injector build did not execute.

### Outbound Windows retry (0b355e4)

Locked GNU dev-fast build 12.94 s, all 9 targeted tests passed, 0 failed, 119 filtered out. Locked loader/injector build 15.28 s. No warnings in supplied console. Live capture and outbound shape/units remain unverified. Next one bounded stock-only trial using existing isolated build, no rebuild; exact fingerprint and staged-update preflight, create PHOENIX_HOME before launch.

### Outbound live trial and offline containment feasibility

READY; two supported outbound shape observations, user 138 -> 137 all present/other-stock, stream 62 both (1 absent, 2 raw100, 59 other-stock), no outside/invalid. Action correlation not independently confirmed. All category partitions sum correctly. No repeat. Direct JS execution of authored fixture checker on original 11 and final 13 groups passed; actual copy-only candidate output compared with goldens, input unchanged, idempotent, rejected fixtures unchanged. No Node entrypoint run, no live rewriter or persistence test. See NATIVE_STATE_TRACE.md.

### Incoming boundary review and synthetic decision contract

Source review only for native paths. Direct JS execution of checkIncoming passed all 16 new synthetic decision cases, with inputs unchanged. Original 13 outgoing groups retained unchanged (not rerun this turn); Node entrypoint not run. No runtime merge, correlation, persistence or containment implementation. Name-only DispatchObserver coverage probe proposed, not implemented or executed. N3 remains blocked.

### Name-only observer diagnostic implementation

Source review only. Two new tests for exact-name and length filtering; eleven targeted tests expected including previous route/outbound suites. No build or live result yet. Existing fingerprint and event budget reused, no new hook/dependency. See RUNTIME_INCOMING_NAMES.md.

### Incoming names Windows build (013221b)

Locked GNU dev-fast compilation 1m 55s; 11/11 tests passed, 0 failed, 119 filtered out. Loader/injector build 15.00s. No warnings in supplied console. Live coverage pending. Upstream GitHub release v0.7.0 published 2026-12-06T01:28:56Z; compared exact main 54433f4 with research head 013221b: merge base 00f0f95, one upstream-only commit, 161 research-side commits, upstream-only changes limited to Cargo.toml, Cargo.lock and plugins/Cargo.lock. Keep verified 0.6.9-based build for the bounded trial. No merge, executable update or rebuild in this checkpoint.

### Incoming names live coverage and upstream checkpoint

013221b build: READY, callback_seen, four USER_SETTINGS_PROTO_UPDATE callback records all at 10:03:30; budget exhausted. Positive coverage outside ordinary plugin lookup, not four unique dispatches or a pre-merge verdict. AUDIO_SETTINGS_UPDATE unknown. Trial complete. Merge fd12d8d incorporates upstream 54433f4/v0.7.0; verified 22 version edits and preserved research base64 lock entry. No new build, no Phoenix update. Next one static literal anchor search with existing sigscan, pending execution.

### Incoming name anchor static report (cdcf45a)

Exact-reference search exited 0; attached 24-line, 1665-byte report read locally. Six literal occurrences, nine code references, six function roots; two direct-reference owners selected for bounded classification. No reducer or merge verdict. Next script authored, execution pending. No runtime changes.

### Direct incoming event filter capture (04f6e4a)

Local attachment comparison: 296 report lines, 14865 bytes, exactly match console 23–318. Two complete bodies, 1229 bytes/285 instructions. Both filter accepted names and call distinct success-path targets b4cf660 and 991f60. No direct volume operation or proven reducer/merge. Next one bounded two-target capture authored, not run; no runtime change.

### Incoming success-path handler capture (73ba1e7)

Actual local Python attachment check: 343 report lines, 17033 bytes, exact console lines 23–365 of 367. Two complete bodies 711/724 bytes, 157/175 instructions. Both inspect 0xa8-stride records for tag 0x0c and schedule tasks; no proven native audio merge. Name-based static series closed. Next concrete offline final-body Rust/local-sink containment implementation, not a live rewriter. No new code/build/test in this checkpoint.

### Workflow reset evidence recheck

Actual Python file comparison executed on available mounted report/console pairs. Using read_text(encoding='utf-8-sig').splitlines(), each standalone report is an exact contiguous match starting at console line 23. File bytes and physical line counts: native-sync-boundary 49204/959; native-route-callers 74766/1457; incoming-candidates 14865/296; incoming-handlers 17033/343. Counted instruction lines matching RVA format only inside fn headers and end markers: sync-boundary 342/483/119 (944); route-callers 895/175/89/267 (1426, excluding repeated predecessor previews); incoming-candidates 181/104 (285); incoming-handlers 157/175 (332). This is an independently executed transcription/count check now, not proof of runtime execution or retrospective proof that earlier claimed local checks actually ran. No Rust, PowerShell, client or live checks executed for workflow reset.

### VB-W01 acceptance and evidence review

Source review of be5b2e3 confirmed four changed files, direct parent ad00d3e,
offline action allowlist, stock flag guard, explicit target reuse, Cargo exit
propagation and no install/launch path. Accepted. Windows tests and build
(11/11, 17.33 s) are operator/Codex-reported in the immutable
[handoff](https://github.com/01M/sunbird/blob/be5b2e3f7304434726e4a2d28d1ea1441537aeb4/docs/volume-booster/TASK.md);
not independently rerun here. Nonblocking limitations: target marker does
not attest individual binaries, default executable selection may prefer
DiscordDevelopment.exe; use explicit path for native fingerprint work.
No runtime edits in acceptance. CI and broader script consolidation deferred.

The four report/console pairs listed in the workflow reset evidence recheck
were actually rechecked with Python in the current review session: identical
contiguous matches at console line 23, same reported byte/line and instruction
counts (944, 1426, 285, 332 respectively). This confirms those counts now,
not whether a tool ran on an earlier turn.

### VB-N26-01 acceptance (1ada4d1)

SOURCE review verified direct parent 7b3562c and four changed paths. The
existing outbound census file differs solely by a cfg(test, Windows x64)
module registration; no production request hook changed. Reviewed the
bounded reader, same-context duplicate key rejection, validation-before-copy,
borrowed Base64 string splice, action precedence and owned recording sink.
Accepted within its documented synthetic subset. Codex-reported Rust 18/18
and Node 29/29 (see immutable
[handoff](https://github.com/01M/sunbird/blob/1ada4d17c9a53febecef96f4b8a10401c06506be/docs/volume-booster/TASK.md));
not independently rerun. Manual formatting because nightly rustfmt unavailable.

Limitations: unrelated nested JSON and unknown protobuf fields are opaque,
route classification uses an artificial unrelated allowlist, and the model
does not exercise actual native ownership, mutation or cleanup. In real
finish(), tag-1 replacement drops the old Bytes before constructing the
new representation; caught finish panic still forwards to send. Drop also
forwards for cleanup. Neither synthetic reject nor a source comment proves
a safe host failure/cleanup path. Next VB-N26-02 tests the actual Rust-owned
body representation offline, without live transport changes. N2 and N3 gates
unchanged.

### VB-N26-02 implementation (46b617d plus working-tree changes)

TESTED on Windows x86-64 with locked offline GNU dev-fast in the existing
`target-volume-lab`. Six synthetic RawBytes ownership tests and 18 existing
route-origin tests passed. See the [handoff](TASK.md#implementation-handoff)
for commands, ownership assertions and the unverified native requirements.

### VB-N26-02 acceptance (80c7810)

SOURCE review verified direct parent 46b617d and the eight changed paths. The transport change registers a Windows x64 test-only module; the other Rust changes expose the existing test-only policy/fixture. The LocalBody adapter uses actual Rust-owned RawBytes and checks allocation identity and strong counts via Weak, prepares before swapping, retains original owner on refusal, and consumes local ownership at sink completion. It accepts only the local owned vtable, not a native host vtable. Accepted within the synthetic scope. Codex-reported 6/6 ownership and 18/18 route-origin tests and ordinary Clippy success; strict Clippy stopped on two warnings in the locator source (verified unchanged versus 46b617d). Commands and limits in [handoff](https://github.com/01M/sunbird/blob/80c7810b77b4a6fd7d2f7d57f0e92ca23389ea12/docs/volume-booster/TASK.md); not independently rerun. No native send, cleanup, host allocator or poll ABI evidence. Stop expanding models without a decision-changing need. Next VB-N25-01 addresses native owner and retention, with no live trial or above-stock write. N2 open, N3 blocked.

### VB-N25-01 acceptance (c15ec5c)

Reviewed commit parent and two documentation changes, including the reported exact-fingerprint 221-byte/70-instruction resolver decode and source/dataflow handoff. Accepted as bounded static evidence; no independent execution or native validation by reviewer. Same-client, same-slot conditional readback linkage is supported by the report; account/session binding and writer publication are unresolved. Online stock restart cannot distinguish local persistence from server reload. No additional Codex assignment at this checkpoint; select a discriminating experiment before spending another implementation cycle. N2 open, N3 blocked.

## Getter v4 live result — 2026-12-09

LIVE (operator-run; report and console reviewed, not independently executed).
Checkout reported as 5800aeb7; fresh VB-W03 artifacts from 3dc48779 and
matching artifact hashes reported before launch. The existing script ran
against the pinned 2498 executable, passed its runtime readiness handshake
(getter revision 2, shadow revision 1 ready, active/lifecycle revisions
absent), and completed all three stock-range phases. No rebuild reported.
Only sanitized numeric evidence is retained.

| Phase | UI A / B (%) | Raw A | Raw B | Result |
| --- | --- | --- | --- | --- |
| initial | 50 / 200 | 14.358729362487791 | 199.52622985839844 | PASS |
| A200 | 200 / 200 | 199.52622985839844 | 199.52622985839844 | PASS |
| B50 | 200 / 50 | 199.52622985839844 | 14.358729362487791 | PASS |

All six readings match the existing reference points within 0.001.
At each single-participant UI change, the other participant's getter result
was unchanged. UI values and runtime operation are operator-reported;
no independent launch-time artifact or unrelated-plugin audit occurred.

Restoration: the operator subsequently confirmed restoring both original UI
values manually, but submitted an empty confirmation rather than YES. The
JSON records operatorConfirmed=false, readbackMatchesOriginal=false,
status=unconfirmed. The script did not attempt the final readback and exited
with its expected restoration-not-verified exception. This is not a measured
restoration mismatch. Original raw values were not retained, so retrospective
automatic verification is impossible. The three-phase research result is
accepted as bounded evidence; the full v4 protocol is not accepted. Do not
repeat the entire trial just for the omitted confirmation; require verified
restoration before any later experiment for which it is an acceptance gate.
No evidence of extended gain/state, persistence, complete account isolation,
native merge, export containment or automatic rollback. N2 open, N3 blocked.

## VB-W04 standalone Native API contract, 2026-12-09

TESTED on Windows x64 at base `80442d63` with the diagnostic changes:
locked GNU fixture and packer builds succeeded. Sunbird's SDK packer
validated one unlisted Windows x86-64 WASM component. Six local DLL tests
passed, including status, invalid input and unload/reinit. Two stock
consent-format parser tests and two existing platform tests passed. The
foreign-component test exercised the stock WASM host's refusal to start
an unrelated synthetic component with an unsupported manifest.
Commands, exit codes, hashes and the per-case evidence matrix are in
[VB-W04](https://github.com/01M/sunbird/blob/80039472becdfd5029ea57acc95518dec3df9560/docs/volume-booster/TASK.md#execution-handoff-2026-12-09).

SOURCE: ordinary WASM startup follows Safe Mode, but the early loader can
map a previously recorded DLL before looking for an early export. The
fixture has no early export (verified directly). Ordinary cleanup retires
library resources without unmapping the image. UNVERIFIED: actual
approval/denial, host hash enforcement, native call and host-driven
lifecycle for this package. No live client or production runtime changes.
N2 open, N3 blocked.

## VB-W04 acceptance (c4130ff3)

SOURCE/diff review confirms direct parent 80442d6 and changes limited to
the diagnostic workspace, ignore rules and three documentation files.
The unlisted, disabled-by-default Windows x86-64 SDK component uses the
documented native grant. The benign DLL checks ABI v1, accepts only the
fixed synthetic input, returns a fixed reply when initialized, and clears
its local active flag on unload. It retains no host pointer, registers no
hooks or host resources, and has no early export. The direct Python tests
exercise local exports rather than the host import. The default .invalid
URL deliberately cannot support a fresh host load.

ACCEPTED within the assigned offline scope: Codex-reported SDK build and
package validation, six direct fixture tests and four existing runtime
tests (two consent-format and two platform tests). Review did not rebuild,
rerun Windows tests or independently hash the local binaries. The initial
failed attempts and eventual successful commands are retained in the
[handoff](https://github.com/01M/sunbird/blob/c4130ff39f9bb7e6df5bb8d41d73215180481650/docs/volume-booster/TASK.md#execution-handoff-2026-12-09).

Native API remains the preferred delivery direction. Source evidence
does not guarantee image unmapping or absence of early mapping in Safe
Mode. Keep startup inert and do not depend on early initialization for
the first design; mapping is not equivalent to activation or proof of
restoration. Actual host consent, digest enforcement, load/call, disable,
reload, uninstall, Safe Mode and restart remain unverified. Host-driven
resource cleanup is not tested by a fixture that owns no host resources.

No further offline packaging or generic research cycle is warranted.
A possible next checkpoint is one separately authorized, non-audio
host lifecycle trial using the same inert fixture and documented delivery,
with ordinary user consent; no bypass of approval, no audio changes or
production runtime changes. A supported artifact delivery route is still
needed. No live trial, publication or new Codex assignment is authorized
by this acceptance. N2 open, N3 blocked.

## VB-W05 outcome — partial evidence, 2026-12-09

Preparation accepted within its scope: reviewer confirmed remote HEAD
f3f4b0cf, prerelease title/state, one asset with matching digest and size,
and tag target c4130ff3 through GitHub metadata. Anonymous byte download
and both local package builds are Codex-reported; not independently rerun.
The operator reports completing the scenario approximately as planned.
The client is closed. Subsequent local examination found no retained logs:
Windows stderr was not redirected and the in-memory console was lost on
exit. No client relaunch or rebuild was performed during recovery.

| Case | Surviving evidence |
| --- | --- |
| Correct library consent and init | Operator/Codex-reported local state: native.json contains the correct digest and running entry. SOURCE: ordinary successful init precedes recording running. Bounded support for normal library initialization; no independent inspection of the local state. |
| First refusal | UNVERIFIED: Not Now not recorded. |
| Incorrect digest | UNVERIFIED: compiled wrong WASM in cache does not prove host digest rejection. |
| native.call | UNVERIFIED: success marker not retained; init is not proof of call success. |
| Disable/re-enable, restart, Safe Mode | Operator broadly reports completion; individual outcomes not retained. UNVERIFIED for formal acceptance. |
| Uninstall and restoration | UNVERIFIED; correct variant still listed as installed and enabled in isolated home when inspected. |

No FAIL inferred solely from missing evidence. The full VB-W05 protocol is
not accepted; preparation and bounded initialization evidence are accepted.
Keep the isolated home intact and do not use it as an ordinary profile;
remove the diagnostic normally at the next authorized use. No new generic
Native API investigation or full scenario replay is assigned. Carry the
missing contract cases into later qualification before enabling active
functionality; for any future live test preserve minimal plugin-specific
evidence before closing the session (capture only sanitized relevant output).
The lack of complete host qualification does not prevent offline development
of the product's inert package and supported settings interface. Native API
remains preferred; N2 open, N3 blocked. No actual boost, host resource
cleanup, account containment or audio restoration established.

## VB-W06 acceptance (548f788e)

ACCEPTED within the assigned offline product-package scope. Source/diff
review confirms one commit after b2df114, six changed files, a new SDK
package and a seven-line workspace lock entry containing only sunbird-sdk.
The 33-line plugin is unlisted, disabled by default, Windows x86-64 only;
no native grant, gain setting, extra toggle, audio operation or network
operation. Its sole status button reports unavailable and repeats the
same text in a toast. No production runtime changes.

Codex-reported SDK packaging, locked Cargo check and WASM manifest
inspection passed. The local 17742-byte component digest and exact
commands are in the immutable [handoff](https://github.com/01M/sunbird/blob/548f788ebc2b9836699b3d51d17aac7a6806b988/docs/volume-booster/TASK.md#execution-handoff-2026-12-09).
Reviewer did not independently build or inspect the local WASM bytes.
Pinned nightly lacks Clippy; client rendering, activation and audio
behavior remain unverified. No release or live trial.

The product shell is complete for this stage. Do not spend another task
on generic SDK tests or inert UI additions. The remaining substantive
blocker is a supported native participant-volume integration contract
that can provide local received-audio gain, participant/session isolation,
readback, and safe restoration without exporting extended settings to the
service. The documented native library loading API alone is not evidence
of such a volume interface. Prefer a supported host/SDK extension or
maintainer-confirmed integration path; do not assume one exists.
No further implementation assignment or upstream submission in this
acceptance. Native First remains; N1/N2 unresolved, N3 blocked. The
unverified VB-W05 cases remain qualification requirements, not a request
to replay the whole test now.
