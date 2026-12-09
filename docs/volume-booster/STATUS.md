# VolumeBooster status

VB-W06 accepted after source/diff review (548f788e; offline scope only). The standalone
`plugins/volume-booster` SDK package builds as an unlisted, default-off
Windows x86-64 voice plugin. Its status row reports that voice boost is
unavailable. The component manifest and status strings were checked offline.
Client rendering and activation remain unverified. N2 is open and N3 remains
blocked. See [TASK.md](TASK.md#execution-handoff-2026-12-09) for the artifact
and the requirements that remain before active gain.

Updated 2026-12-09. Upstream main 14bc5ea (Sunbird 0.8.0) integrated at 0ca4afe. Stock baseline verified offline at 1d46d909. Bounded stock-range getter live evidence is now available; full baseline/lifecycle verification remains pending.
Earlier accepted tasks: [VB-W02](https://github.com/01M/sunbird/blob/0de30ec7e6fa31b2beda49c2ac41eb4c0cbd2740/docs/volume-booster/TASK.md) (report 9bb5a3ef, accepted after report and diff review; not independently rerun). [VB-W03](https://github.com/01M/sunbird/blob/5800aeb7e17618c18bde344b3a0c28de4145aba5/docs/volume-booster/TASK.md) accepted after report and diff review (cd382108; not independently rerun). Getter v4 three-phase result accepted as bounded live evidence; full restoration readback not performed. Earlier accepted task: VB-W04, offline scope only (c4130ff3; [acceptance](https://github.com/01M/sunbird/blob/80039472becdfd5029ea57acc95518dec3df9560/docs/volume-booster/TASK.md)). Operator reports independent review complete. VB-W05 preparation accepted; host result partial (TASK.md). Latest accepted task: VB-W06 (offline product shell). Next blocker: supported native participant-volume integration contract; no further generic Native API trial or inert UI task assigned.
Windows x86-64 only. Native First; Native API preferred for standalone delivery (design decision, not validated production architecture).

## Baseline

- Reference Phoenix 2498 SHA-256:
  `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`.
  Recheck on-disk executable before native work; installed host version is not
  an executable fingerprint.
- Latest offline baseline: 1d46d909, stock locked GNU dev-fast,
  18 targeted tests passed and loader/injector built in `target-volume-lab`.
  The explicit Phoenix 2498 reference matched before and after the workflow.
  See [VB-W02](https://github.com/01M/sunbird/blob/0de30ec7e6fa31b2beda49c2ac41eb4c0cbd2740/docs/volume-booster/TASK.md#execution-handoff-2026-12-09) for commands and hashes.
- Getter v4: VB-W03 built fresh stock-range shadow artifacts offline at
  3dc48779 in `target-vb-w03-getter-2498` and reproduced zero PowerShell
  parser errors. See [the handoff](https://github.com/01M/sunbird/blob/5800aeb7e17618c18bde344b3a0c28de4145aba5/docs/volume-booster/TASK.md#execution-handoff-2026-12-09)
  for flags, hashes and preflight findings. The subsequent v4 run passed its readiness handshake and three stock phases; restoration readback unconfirmed. See TEST_RESULTS.md.
  The historical shadow DLL's provenance remains unverified.
- Previous offline baseline: ef39975 (upstream 30b2793 integrated), stock locked GNU dev-fast,
  18 targeted tests passed and loader/injector built in `target-volume-lab`.
  Artifact and scanner hashes are recorded in [VB-N26-03](https://github.com/01M/sunbird/blob/bfd9ae4e03660f949450dfb93763dac582f3fac0/docs/volume-booster/TASK.md). Previous baseline: ad00d3e (11 tests).
  The on-disk Phoenix 2498 hash matched when the executable was supplied
  explicitly. See [VB-W01 handoff](https://github.com/01M/sunbird/blob/be5b2e3f7304434726e4a2d28d1ea1441537aeb4/docs/volume-booster/TASK.md) for commands and scope.
- Last verified diagnostic build: 013221b (Sunbird 0.6.9), locked GNU dev-fast,
  11 targeted tests passed and loader/injector built. Observer live trial
  complete. The nested WASM lockfile is historical. Regenerate with Cargo
  only if that completed probe is needed.
- Preserve existing target directories and binaries. No active experimental
  amplification is authorized; local process state must be verified, not assumed.

## Product evidence

| Capability | Evidence level and remaining work |
| --- | --- |
| Voice gain beyond stock | LIVE: subjective 2383 A/B/A; no objective PCM measurement or complete 2498 gain/lifecycle validation. |
| Participant isolation and mute | LIVE: scoped 2498 setter/mute trials; end-to-end replay, reconnect and account ownership unresolved. |
| Native UI/state | STATIC + LIVE: native getter, three stock-range A/B phases passed on 2498 (v4); manual restoration operator-confirmed, final readback absent; writer family and deferred getter linkage; extended native UI, actual persistence and merge unproven. |
| Outgoing settings | LIVE: stock PATCH settings-proto/1 HTTP 200; four response shapes, two pre-verdict outbound shapes; field 16 and both maps. Not complete export coverage. |
| Incoming settings | LIVE: USER_SETTINGS_PROTO_UPDATE appears in native observer callbacks despite missing public registry entry. Callback fan-out not unique events. STATIC: filters and task scheduling, no merge site. AUDIO_SETTINGS_UPDATE coverage unknown. |
| Containment | TESTED (synthetic): Rust final-body model and recording sink matched 7 positive and 6 rejected outgoing fixture groups. The Node oracle also passed 16 incoming decision cases with assumed facts. Native containment remains unverified. |
| Restart/persistence | UNVERIFIED for extended native state. Stock restart retention operator-reported, not a controlled local-vs-server test. |
| Stream boost / production locators / release | UNVERIFIED. No upstream submission authorized. |

## Gates and next work

N0 frozen. N1 sufficient for N2 research but not closed. N2.5 unresolved.
N2.6 offline Rust final-body decision accepted at 1ada4d1 after source
review ([handoff](https://github.com/01M/sunbird/blob/1ada4d17c9a53febecef96f4b8a10401c06506be/docs/volume-booster/TASK.md)). The earlier Node run reported 29/29 cases.
VB-N26-02 accepted at 80c7810 after source review ([handoff](https://github.com/01M/sunbird/blob/80c7810b77b4a6fd7d2f7d57f0e92ca23389ea12/docs/volume-booster/TASK.md)). Codex-reported 6/6 ownership and 18/18 route-origin tests, ordinary Clippy passed, strict Clippy blocked by two baseline locator warnings. Not independently rerun. No production transport changes. The Rust-owned adapter is feasible only in its synthetic subset; native cleanup and full export coverage remain unproven. VB-N25-01 accepted at c15ec5c: reported bounded resolver decode confirms conditional shared context for named getter and deferred readback, not account/session ownership or live map publication. No independent rerun. Stock online restart protocol cannot discriminate local persistence from server reload; defer as redundant to operator-reported stock retention. VB-N26-03 verified ef39975 with 18 targeted stock tests and a locked offline GNU dev-fast loader/injector build after the approved locked fetch. Current sigscan on fingerprinted Phoenix 2498 parsed 93 events and 80 handlers, with READY and MESSAGE_CREATE present and both incoming settings events absent. Send and poll resolved statically. Ordinary WASM interception lacks the entries required for both incoming events. Live response rewrite, native merge and complete export protection remain unverified (see [handoff](https://github.com/01M/sunbird/blob/bfd9ae4e03660f949450dfb93763dac582f3fac0/docs/volume-booster/TASK.md)). Capability census closed. Getter A/B script revision 4 adds manual original-value restoration and readback verification; syntax-checked and source-reviewed. The three-phase trial has run; the full protocol remains incomplete because no restoration readback was attempted. Do not repeat solely for the omitted confirmation.
N3 blocked on native evidence, complete containment and rollback. N4/N5 not
started. VB-W01 accepted after source review of be5b2e3; operator/Codex-reported Windows checks, not independently rerun. The lab target marker identifies intended stock build directory, not individual DLL provenance; explicitly specify reference executable for future native work. Further wrapper migration and CI automation deferred until concrete repeatable needs.

Closed experiments: current registry/transport capability census, cache census, route/response/outbound shape and route
stack, Rust metadata, incoming names and bounded static name-based series.
No new dump or live trial without an explicit decision-changing question.
No separate preference store, coordinator or recovery implementation.

## Resume review, 2026-12-09

Source review at [Sunbird 14bc5ea](https://github.com/sunbird-tools/sunbird/tree/14bc5ea86842ebb876d4422c141913c0fbb65dbe); not new executable evidence.

- The Windows x64 stable package pin in [web/discord.json](https://github.com/sunbird-tools/sunbird/blob/14bc5ea86842ebb876d4422c141913c0fbb65dbe/web/discord.json) remains 2498, with unchanged package SHA-256. Still verify the installed executable separately.
- [Native API](https://github.com/sunbird-tools/sunbird/blob/14bc5ea86842ebb876d4422c141913c0fbb65dbe/crates/runtime/src/native.rs) supports user-approved hash-pinned libraries, host-provided locator index/cache, and host-managed hook cleanup. This is a new integration candidate, not an accepted production design or proof of restoring audio state. Libraries can remain mapped; early initialization, Safe Mode, opt-out and restoration need explicit validation. Existing Held/tweak integration remains a comparison candidate.
- [Hosted UI](https://github.com/sunbird-tools/sunbird/blob/14bc5ea86842ebb876d4422c141913c0fbb65dbe/wit/ui.wit) adds native slider controls. [Hosted slider locator](https://github.com/sunbird-tools/sunbird/blob/14bc5ea86842ebb876d4422c141913c0fbb65dbe/crates/sigs/src/locate/hosted/slider.rs) is a useful source reference for GPUI research. Creating a plugin slider does not extend an existing voice/stream slider or establish audio/state behavior.
- [READY](https://github.com/sunbird-tools/sunbird/blob/14bc5ea86842ebb876d4422c141913c0fbb65dbe/crates/runtime-desktop/src/ready.rs) now uses a session-handler/frame-text rewrite with consistent repeated reads; texts over 2 MiB still pass without rewrite. This may improve startup handling, not establish complete settings reconciliation. Ordinary WASM event lookup still depends on the native registry. Generic HTTP hooks still have fallback paths that deliver the original request/response, so no complete containment claim.
- External comparison: [PhoeCord #330](https://github.com/Nanda070/phoecord/pull/330) merged 2026-12-07 and adapts VolumeBooster to 2498. Its listed live results concern other UI/hooks; the [phase-2 plan at 53c207d](https://github.com/Nanda070/phoecord/blob/53c207d608df8dda3e186d042ec3c3f655686488/docs/phase-2/README.md) still places voice-call validation in 2.5.1. Do not equate implementation completeness with verified gain or sync safety. Sunbird [issue #530](https://github.com/sunbird-tools/sunbird/issues/530) had only the operator's comment at review time. No competing Sunbird plugin found in reviewed public sources.
- Resume order: the stock build and reference fingerprint have been verified offline, and a fresh stock-range diagnostic build is available. At this historical review point the getter A/B v4 and integration decision were pending. See the later live result and design decision. N2 open, N3 blocked.

## Integration decision — 2026-12-09 (design only)

Choose the Sunbird 0.8.0 Native API as the preferred delivery boundary for a
standalone, opt-in Windows x86-64 voice-only plugin. Retain the existing
Held/Tweak research as a fallback comparison, not a second implementation.
This selects packaging/integration direction, not a proven native audio
implementation, nor a final A/B/C selection from IMPLEMENTATION_PLAN.md.
The native UI/state/storage/audio path remains the preferred product design.

Evidence basis: Resume review, 2026-12-09 above, pinned upstream 14bc5ea,
and the existing N1/N2 results. No new upstream census or reverse engineering.
Native API already offers explicit user approval of hash-pinned libraries,
host locator facilities and host-managed hook cleanup. These fit separate
plugin delivery and scoped resource ownership better than carrying the
research runtime changes as a permanent product dependency. Held/Tweak remains
a candidate where a required host lifecycle or supported integration contract
is unavailable; its earlier diagnostic success does not prove a standalone
release or automatic audio restoration.

| Criterion | Native API | Held/Tweak |
| --- | --- | --- |
| Delivery | Preferred standalone package; exact packaging compatibility still to validate | Existing runtime-side research/integration reference; standalone delivery not established |
| Compatibility | Host-provided locator facilities; supported-build readiness still required | Existing research experience; no production locator proof |
| Lifecycle | Host manages registered hook cleanup; early init, Safe Mode, opt-out and library lifetime remain unverified | Host-owned integration can be considered if a concrete lifecycle gap blocks Native API; rollback unproven |
| Existing native voice UI | Neither route proves extension of the existing slider; hosted slider only proves ability to create plugin controls | Same requirement |
| Native state and local-only gain | Same unresolved N1/N2 product gates | Same unresolved N1/N2 product gates |

Minimum component boundaries (requirements, not implementation authorization):
1. Plugin package/manifest: explicit opt-in, platform compatibility and
   approved native library; no research/debug APIs in the release.
2. Thin settings/status surface: enable state, compatibility/readiness and
   supported maximum only when validated. Existing participant UI is the
   intended product surface; a hosted settings slider is not a substitute.
3. Native integration boundary: supported host facilities, explicit
   resource ownership and fail-closed readiness; no raw pointers in plugin
   UI and no production dependency on experimental debug shell.
4. Native voice behavior contract: preserve per-participant native state,
   scale, mute/deafen and received-audio locality. No parallel preference
   store, global output or transmit changes.
5. Safety and restoration contract: no extended state on a connected account
   until complete containment, ownership and rollback are established;
   disable, Safe Mode, restart and failure must be safe. Host hook cleanup
   is not proof of restoring audio/state. If necessary, require restart and
   verify safe state rather than assume unload.
6. Small offline validation suite: benign stand-in packaging/lifecycle,
   stock/no-op and refusal cases; existing synthetic containment fixtures
   remain evidence within their scope, not a production guarantee.

Next checkpoint: a bounded offline, non-audio stand-in assessment of the
Native API package and lifecycle contract (approval, compatibility refusal,
resource cleanup and disable/Safe Mode behavior where supported by the
stand-in). No real-client launch, native audio mutation, network interception,
new binary research or migration. Establish whether the supported interface
can satisfy those requirements; if not, report the exact unsupported
requirement and compare Held/Tweak only for that gap. Do not implement both.
Architecture decision accepted after operator-reported independent review of 93fa80f (no objections; review not independently reproduced here). VB-W04 accepted after source/diff review. The local SDK package and synthetic DLL ABI passed offline (Codex-reported; not independently rerun). At VB-W04, host consent, hash enforcement and lifecycle were unverified; see later partial VB-W05 outcome. Source shows that Safe Mode suppresses the ordinary WASM session, but the early loader can map a recorded DLL before testing for its early export. See [VB-W04 handoff](https://github.com/01M/sunbird/blob/80039472becdfd5029ea57acc95518dec3df9560/docs/volume-booster/TASK.md#execution-handoff-2026-12-09) for the contract assessment. No further offline packaging cycle is warranted. VB-W05 plans one operator-controlled benign host contract trial, including ordinary consent refusal and digest mismatch. Operator explicitly approved one public test-only prerelease, vb-w05-fixture, not Latest, pinned to c4130ff39f9bb7e6df5bb8d41d73215180481650 and the verified VB-W04 fixture digest. The prerelease is published and both local variants prepared (f3f4b0cf; metadata independently checked, local bytes operator-reported). The subsequent operator scenario lost its logs on exit; local state supports correct library initialization but does not prove denial, digest rejection, native.call or lifecycle. Full VB-W05 acceptance remains open. See TEST_RESULTS.md. Startup must remain inert; do not rely on early initialization or image unmapping. Keep N2 open and N3 blocked. Stream support, persistence
overlay, cross-platform expansion, release and upstream submission deferred.

## Evidence pointers

[Site crosswalk](NATIVE_SITE_CROSSWALK.md) · [Native state trace](NATIVE_STATE_TRACE.md)
· [Test history](TEST_RESULTS.md) · [Fingerprints](BUILD_FINGERPRINT.md)
· [References](REFERENCES.md). Open only the relevant section.

The workflow reset rechecked four available report/console pairs with Python
(see TEST_RESULTS.md). This verifies report transcription and instruction counts,
not native execution or semantic interpretation. Other historical checks
retain their original provenance; do not promote them to independently verified
without the actual evidence.
