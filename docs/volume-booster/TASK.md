# VB-N26-03: Verify settings interception capabilities

State: READY. Planning base: 5205c84. One writer, research branch.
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
