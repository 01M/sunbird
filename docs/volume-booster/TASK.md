# VB-N26-03: Verify settings interception capabilities

State: ACCEPTED. Planning base: 5205c84. One writer, research branch.
Read root and research AGENTS.md, STATUS.md, IMPLEMENTATION_PLAN.md (N2/N3),
and [independent review](INDEPENDENT_REVIEW_2026-12-06.md).
Previous accepted [VB-N25-01 handoff](https://github.com/01M/sunbird/blob/5205c846f9e5c1ca12b5adc0690bec91321999ac/docs/volume-booster/TASK.md).

## Decision

Can the current Sunbird settings interception infrastructure cover the
incoming paths needed by Native First on reference Phoenix 2498, or is a
specific missing host capability blocking it? Separately verify the
post-merge stock build once. Do not equate registration with delivery,
delivery with native state application, or synthetic containment with
complete export protection.

## Source findings already reviewed (do not repeat broad source review)

At 5205c84:

- FakeNitro [lib.rs:1688-1758,1786-1849,1948-1997](../../plugins/fakenitro/src/lib.rs)
  handles settings-proto/1 PATCH request observation, GET/PATCH response
  restoration, READY and USER_SETTINGS_PROTO_UPDATE. It ignores some
  gateway registration failures with .ok(); it does not cap volume.
- [wasm/imports.rs:505-555](../../crates/runtime/src/wasm/imports.rs)
  resolves both subscribe and intercept through gateway::event and returns
  NotInThisBuild for an absent entry. [gateway.rs:363-365,607-688](../../crates/runtime/src/gateway.rs)
  uses the live registry; supported before hooks may replace JSON before
  the original reducer. Native observer fan-out is not a substitute for
  missing pre-reducer coverage ([observers.rs:180-235](../../crates/runtime-desktop/src/observers.rs)).
- [ready.rs:34-71,81-153](../../crates/runtime-desktop/src/ready.rs) offers
  two READY paths, conditional on locators and registry lookup; missing
  text and large session payloads can pass unmodified. READY is not proof
  of persistence or complete incoming coverage.
- [desktop discord.rs:692-804,1009-1091,1196-1258](../../crates/runtime-desktop/src/discord.rs)
  contains immediate/deferred requests and buffered/streamed responses.
  Request observation or replacement failures can forward the original;
  only supported body representations are replaced. Drop already has a
  host-owned cleanup/error path, but native ownership and export coverage
  still require proof before any integration. Response rewrite requires
  working poll hooks and a consumed body; streamed status is already fixed.
  [runtime discord.rs:588-619](../../crates/runtime/src/discord.rs) falls
  back to original response on timeout (4s). Generic hooks are not a
  fail-closed final-export guard. No new transport implementation in scope.

## Local execution (offline only)

1. Verify clean branch, expected fork remote and fast-forward to this
   assignment. Record exact execution HEAD. No force, no unrelated edits.
   Use the reference exe path explicitly (do not infer it from host version
   or prefer a newer executable by filename). Confirm SHA-256
   30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898.
   On mismatch/missing file stop native checks and report; do not update
   or downgrade Phoenix. Verify no inherited SUNBIRD_VOLUME_* flags.
2. Run the existing stock lab workflow once:
   scripts/volume-lab.ps1 status -ReferenceExe <verified path>;
   test -ReuseTarget; build -ReuseTarget (omit ReuseTarget only for a new
   target as documented). Use the existing locked offline GNU toolchain
   and target marker, no dependency updates, clean, launch or installation.
   Record test count, exits, DLL/injector paths and SHA-256, source HEAD,
   and any build blocker. If a command fails, stop dependent checks.
3. Reuse an existing current-revision registry/transport locator report
   if its executable and scanner provenance are established. Otherwise
   use the current source sigscan on the verified executable (existing
   compatible scanner or one locked offline build of sigscan only).
   The default sigscan <exe> dump locates GatewayRegistry and lists names
   plus HTTP transport details; inspect only READY, USER_SETTINGS_PROTO_UPDATE,
   AUDIO_SETTINGS_UPDATE and one positive registry control such as
   MESSAGE_CREATE, registry total and available transport send/poll
   indication. Do not paste the whole dump; record presence/absence,
   successful registry parse, tool source revision and executable hash.
   Static registry membership is not live registration, and locator
   success is not a live response rewrite. If the existing tool cannot
   give a trustworthy result, report the limitation; no new scanner,
   generic disassembly or alternate registry hunt. Recheck hash afterward.
4. Based on these facts, produce a capability matrix for outgoing
   final-body protection, GET/PATCH response, READY and each incoming
   event, with SOURCE/STATIC/TESTED/LIVE/UNVERIFIED labels, missing edge,
   and whether a further test would change the design. Reuse prior live
   findings (do not rerun old observer or stock PATCH trials). If the
   registry still lacks the event, ordinary WASM interception cannot
   solve that path on this build. Propose at most one narrowly bounded
   subsequent discriminator, or stop if none is justified. No automatic
   new task or claim that incoming merge/account ownership is solved.

## Acceptance and stop

- One current stock build/test result with artifact provenance and exact
  reference fingerprint, or explicit blocker. No launch or injection.
- Current-source static registry/transport evidence, or explicit reason
  unavailable; no claims of live handler success without live evidence.
- Clear reuse vs missing-host-capability decision and the smallest
  justified follow-up; preserve the independent review's direction.
- No new Rust code, diagnostics, fixtures, parser, storage, CI changes
  or broad scans. No network requests to Discord, synthetic frames,
  account changes, payload/credential capture, extended volume or live
  UI actions. The stock A/B getter test is a separate operator task,
  requiring restoration procedure and consenting participants.
- Update this TASK to REVIEW with concise command/results/handoff and
  STATUS for durable facts only. Link existing evidence instead of
  creating a new notebook. Commit focused documentation, push only to
  the research branch, stop. N2 open, N3 blocked; no product implementation
  or upstream submission authorized.

## Execution handoff, 2026-12-06

Execution HEAD `87ffbec97726a4700b381bee55936b3462673f04`. The clean
`experiment/volume-booster` branch fast-forwarded from `eb1c7b9` via
`git pull --ff-only fork experiment/volume-booster` (exit 0, GitHub fork
`01M/sunbird`). Windows x86-64, GNU stable, dev-fast, stock flags. No
inherited `SUNBIRD_VOLUME_*` environment entries.

- STATIC: `Get-FileHash` matched Phoenix 2498 before and after the checks.
  Explicit path `%USERPROFILE%\AppData\Local\DiscordPhoenix\app\Discord.exe`,
  SHA-256 `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`.
- TESTED (workflow): `pwsh -NoProfile -File scripts/volume-lab.ps1 status -ReferenceExe <explicit path above>`
  exited 0, found all required tools and accepted the existing stock target
  marker. `pwsh -NoProfile -File scripts/volume-lab.ps1 test -ReuseTarget`
  exited 101 during locked offline dependency resolution. Cargo could not
  check out `sunhook-sys` at pinned revision `76bcec8a` offline. Zero
  tests executed. The dependent `build -ReuseTarget` was skipped. Existing
  `target-volume-lab/x86_64-pc-windows-gnu/dev-fast/phoenix.dll` and
  `phoenix-inject.exe` are pre-existing, with no current build hashes or provenance.
- UNVERIFIED (current static coverage): no compatible dump with established
  scanner provenance was available. One
  `cargo +stable-x86_64-pc-windows-gnu build --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-volume-lab -p sigscan`
  exited 101 on the same pin. No scanner ran. Registry parse, total, READY,
  both incoming entries, MESSAGE_CREATE control and HTTP send/poll locators
  therefore have no current static result. No dependency fetch or alternate scan.

## Capability decision

The source reviewed above is unchanged between the planning and execution
revisions in the relevant crates and FakeNitro. Historical LIVE observations
retain their original provenance in [the native trace](NATIVE_STATE_TRACE.md)
and [test results](TEST_RESULTS.md).

| Edge | Evidence and reusable capability | Missing edge / decision impact |
| --- | --- | --- |
| Outgoing final body | SOURCE: existing request observation/replacement and host-owned Drop path. LIVE (historical): stock settings-proto/1 PATCH and two pre-verdict forms. TESTED (historical, synthetic): final-body model and recording sink. | Native ownership, cleanup and complete export coverage are UNVERIFIED. Existing generic hooks can pass the original and cannot serve as the fail-closed guard. |
| GET/PATCH response | SOURCE: FakeNitro precedent and buffered/streamed transport hooks. LIVE (historical): stock PATCH HTTP 200 and response shapes. | Current send/poll resolution and native application of rewritten volume are UNVERIFIED. Replacement requires working poll hooks and body consumption, with original-response fallback on timeout. Reuse is conditional. |
| READY | SOURCE: two conditional native paths. LIVE (historical): READY observed. | Current registry/locator coverage and delivery of a rewritten volume value through both paths are UNVERIFIED. Reuse for startup only, with no persistence or full incoming coverage inferred. |
| USER_SETTINGS_PROTO_UPDATE | SOURCE: ordinary WASM subscribe and intercept share registry lookup. LIVE (historical, operator evidence): registration returned NotInThisBuild and native observer callbacks saw the event name. | The missing WASM pre-reducer entry on the historically tested setup blocks reuse there. Current membership and native state application are UNVERIFIED. Observer fan-out does not provide rewrite coverage. |
| AUDIO_SETTINGS_UPDATE | SOURCE: same lookup requirement. STATIC (historical): native name reference. LIVE (historical, operator evidence): registration returned NotInThisBuild, native delivery unestablished. | The same WASM capability is missing on the historically tested setup. Current membership, delivery and native application are UNVERIFIED. |

The reusable response and READY paths cover only part of Native First.
Current-source static verification is blocked, and historical registration
failures give no basis for treating ordinary WASM interception as complete.
At most one subsequent discriminator is justified: once the exact pinned
dependency is available offline, run the current-source default sigscan
dump against the same fingerprint and check only the listed entries and
transport indications. Continued absence would rule out ordinary WASM for
the missing entries on 2498; presence would establish a candidate for
registration only. No new task is started. N2 remains open and N3 blocked.

## Review and bounded continuation

The first execution report at [081624d](https://github.com/01M/sunbird/commit/081624d7658fe1628ae8fedd33fc34a916b74be2) is accepted as an accurate blocker report, not a completed capability verification. Planning review confirmed the exact Cargo.lock source and that the pinned [Sunhook commit 76bcec8a0327cc9bc8bd3015106879b45590a902](https://github.com/sunbird-tools/sunhook/commit/76bcec8a0327cc9bc8bd3015106879b45590a902) exists upstream. The local Cargo cache is missing the locked revision; no Rust compilation failure has yet been established.

Resume this same task, not a new experiment. The only exception to the earlier offline constraint is one bounded dependency acquisition from Cargo's configured sources, using `cargo +stable-x86_64-pc-windows-gnu fetch --locked --target x86_64-pc-windows-gnu` in the clean research checkout. This may fetch other locked workspace dependencies for the selected target. Do not update dependencies, change Cargo.lock, change registries or sources, manually alter the Cargo cache, disable TLS verification, or contact Discord. Confirm the lockfile and working tree are unchanged after fetch. If fetching fails, report the exact error and stop; no repeated retries or fallback version changes. All subsequent test/build/scanner commands remain locked and offline.

After successful fetch, resume only the outstanding checks in local execution steps 1–4, reusing target-volume-lab and the existing tools. Recheck the executable fingerprint and stock flags, run the stock test and dependent build, then the current-source registry/transport verification if prerequisites permit. Preserve the previous execution handoff, append results and return to REVIEW. No live client launch, injection, new implementation, or extended native writes. N2 open, N3 blocked.

## Continuation results, 2026-12-06

Execution HEAD `ef39975290b3e7bc3108f7858b1e3eaf37a2b6ae`, reached from
`081624d` with `git pull --ff-only fork experiment/volume-booster` (exit 0).
One `cargo +stable-x86_64-pc-windows-gnu fetch --locked --target x86_64-pc-windows-gnu`
exited 0 and populated the configured Cargo cache. The checkout stayed clean.
Cargo.lock SHA-256 before and after was
`A507AD998B1FD6EE633DF6DB2F7F97668241A68EB68197A99FC8CFDF4DBA6840`.

- TESTED (stock workflow, Windows x64 GNU dev-fast, no inherited
  `SUNBIRD_VOLUME_*`): `status -ReferenceExe <same explicit path as above>`,
  `test -ReuseTarget` and `build -ReuseTarget` in
  `scripts/volume-lab.ps1` each exited 0. Test filter
  `volume_route_origin::`: 18 passed, 0 failed, 125 filtered out. Both Cargo
  invocations were locked and offline. The build targets were phoenix-loader
  and phoenix-inject. Outputs relative to the repository:

  | Artifact | SHA-256 |
  | --- | --- |
  | `target-volume-lab/x86_64-pc-windows-gnu/dev-fast/phoenix.dll` | `DF9C5839B6DB047362F561E64FF402BAFE13F46BD3BAC8B95CA08160192FF628` |
  | `target-volume-lab/x86_64-pc-windows-gnu/dev-fast/phoenix-inject.exe` | `1CCCC57D2CE2C96821942C37FDA476A9E24D01E547DC4ED1A0B7352BC1176E86` |

- STATIC: one `cargo +stable-x86_64-pc-windows-gnu build --locked --offline --profile dev-fast --target x86_64-pc-windows-gnu --target-dir target-volume-lab -p sigscan`
  at the execution HEAD exited 0. The output `sigscan.exe` in the same
  dev-fast directory had SHA-256
  `B7734608F2AE09589B0311A0D2CBDD174B0702607603129481A9CA6A1672D56B`.
  Default `sigscan.exe <same explicit reference path>` exited 0. The Phoenix
  2498 hash immediately before and after was
  `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`.
  Registry parsed successfully with 93 events and 80 distinct handlers.
  The positive control MESSAGE_CREATE and READY were present.
  USER_SETTINGS_PROTO_UPDATE and AUDIO_SETTINGS_UPDATE were absent.
  HTTP transport resolved send and poll with one slot each, plus host
  allocation and deallocation locators.

### Updated capability decision

This supersedes only the unverified current build and static results in the
previous handoff. The SOURCE and historical LIVE evidence there retains
its original scope.

| Edge | Current result and design consequence |
| --- | --- |
| Outgoing final body | TESTED: stock synthetic tests passed. STATIC: transport send located. Complete native export coverage, ownership, and fail-closed behavior remain UNVERIFIED. Generic request hooks still cannot serve as the final guard. |
| GET/PATCH response | STATIC: send and poll located. SOURCE: existing response hooks are reuse candidates. Live rewrite and native application remain UNVERIFIED. |
| READY | STATIC: registry entry present. SOURCE: conditional startup paths are reuse candidates. Live registration, complete startup rewrite and persistence remain UNVERIFIED for this build. |
| USER_SETTINGS_PROTO_UPDATE | STATIC: absent from the located registry. SOURCE: ordinary WASM requires that registry entry for pre-reducer interception. Historical native observer delivery supplies no rewrite or merge boundary. |
| AUDIO_SETTINGS_UPDATE | STATIC: absent from the located registry. The same SOURCE restriction applies. Native delivery and merge remain UNVERIFIED. |

Ordinary WASM interception cannot cover either missing incoming event on
reference 2498. The open host capability is a pre-application interception
point for those events. Another registry lookup or observer-only trial
would not resolve it. No further experiment is justified within this task.
Phoenix was not launched or injected. N2 remains open, N3 blocked, and no
subsequent task was started.

## Planning acceptance and next decision

Accepted after independent source/handoff review of [472c0a6](https://github.com/01M/sunbird/commit/472c0a65cc6c1a84b181af020d6491eb4b9d2b79), not an independent rerun on Windows. The current stock build is usable as an offline baseline. Both settings-event names are absent from the successfully parsed current-source registry; ordinary WASM interception is not sufficient for them on the reference build. The HTTP and READY paths are partial reuse candidates only. Close this capability census. No new name scans, observer census or redundant stock HTTP trials.

Next priority is the already pending stock getter A/B test, not a new Codex research task. The read-only script revision 4 retains runtime API revision 2 and the independent 50/200 reference values; it adds an original getter baseline before UI changes, manual restoration on normal completion or phase failure, and a final readback comparison against the original. Original values and IDs are not saved in the report. Restoration remains operator-controlled; abrupt termination or unavailable participants can prevent it. The script change is SOURCE reviewed only, not executed or parsed on Windows yet.

Operator prerequisites: two consenting participants in the same call, known original UI percentages, neither muted, exact reference executable hash, a provenance-checked compatible getter-only shadow DLL (API revision 2, shadow revision 1 ready, active/lifecycle absent), isolated research home, no staged update and no other diagnostic modes. Reuse an existing compatible DLL only if its provenance and mode are established. The new stock lab DLL is not a getter-probe build. Do not rebuild or launch until participants and prerequisites are confirmed. If unavailable, defer this trial rather than repeat offline research. Normal UI changes only, no setter or extended native values. Accept the three phases and restoration only when all readbacks pass and original values are restored. An interrupted or failed trial requires manual restoration, and may be incomplete. This does not resolve account/session ownership across changes, disk persistence or synchronization.

No new Codex assignment, live launch or N3 approval by this acceptance. Further work should target a minimal local-gain demonstration on 2498 with native state kept within stock bounds, as a separate explicitly scoped experiment if justified; do not equate that with native extended-state N3. The missing pre-application settings path and export protection remain open for Native First product implementation.
