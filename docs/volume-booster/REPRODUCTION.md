# Reproduction and handoff

> **Historical record, not an execution guide.** For the active Native First plan and next action, see [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md). Earlier commands, blockers and next steps below refer to their original checkpoints.

At the start of this historical notebook, the checkpoint was diagnostics v4. Do not rebuild just to inspect the running instance, and do not assume any old RVA is valid after an update. The actual Windows machine is controlled by the developer; GitHub access alone does not provide live process access.

## Environment record

Known: Windows 11 x64, GNU Rust toolchain, MSYS2 MinGW64, upstream Sunbird 0.6.7. The current executable version and SHA-256 have now been collected; see [BUILD_FINGERPRINT.md](BUILD_FINGERPRINT.md). Full DevTools commit/channel are still pending. The running v4 runtime remains based on 0.6.7; the source branch has merged upstream 0.6.8 but has not been built or launched. No account data or absolute user-home paths needed.

While the tested Phoenix is still running, use PowerShell to identify candidates without dumping command lines or credentials:

```powershell
Get-Process Discord -ErrorAction SilentlyContinue |
    Where-Object { $_.Path -and $_.Path -like '*DiscordPhoenix*' } |
    ForEach-Object {
        $f = Get-Item -LiteralPath $_.Path
        [pscustomobject]@{
            PID = $_.Id
            Executable = $f.Name
            FileVersion = $f.VersionInfo.FileVersion
            ProductVersion = $f.VersionInfo.ProductVersion
            SHA256 = (Get-FileHash -LiteralPath $f.FullName -Algorithm SHA256).Hash
        }
    }
```

Confirm the relevant process if multiple different binaries appear. Record the version and hash, not the PID, in project evidence; also copy the build/channel from the client's About/DevTools if available. If no match is returned, inspect the actual process name and path locally rather than assuming a hash. An equivalent command was run and returned the main executable and crash handler; results are recorded in BUILD_FINGERPRINT.md.

## DevTools reference

Pinned native implementation: [native.rs](https://github.com/sunbird-tools/sunbird/blob/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/runtime-desktop/src/js/native.rs).

- strings, refs, scan: candidate discovery, not proof of semantics. Results are bounded (MAX_LIST 64 for scan/code refs).
- fn: function bounds when available; leaf thunks may have none.
- dis/read/readU64/readStr: read-only inspection; dis count capped at 500 in the reviewed implementation.
- hook(addr, limit), hooks(), unhook(id): temporary observation hooks. limit caps logged events, not total hit counter. Installation modifies native code and may destabilize the client; remove only known temporary hooks.
- Native observation logs integer argument registers, caller and short pointer previews, not XMM register values. Do not infer float arguments from absent register data.
- Prefer numeric-only diagnostic records. Never publish raw invocation/dispatch frames, auth headers, debug-shell tokens or private logs.

## Completed initial downstream inspection

The command below was executed after fingerprinting the current executable. Output is retained in [TRANSPORT.md](TRANSPORT.md), which also lists the next inspection targets.

```js
(() => {
    return [
        ["User downstream", "+0x32ae03b"],
        ["Stream dispatch", "+0xdc8018e"]
    ].map(([name, addr]) => {
        const bounds = phoenix.native.fn(addr);
        let lines = phoenix.native.dis(addr, 180);
        if (bounds && bounds.length === 2) {
            lines = lines.filter(l =>
                parseInt(l.split(" ")[0], 16) <
                parseInt(bounds[1], 16)
            );
        }
        return name + "\n" + JSON.stringify(bounds) +
            "\n\n" + lines.join("\n");
    }).join("\n\n");
})()
```

If no function bounds are available, treat the disassembly as a bounded excerpt, not one function. Inspect transfer targets and argument shape before proposing a new trace. No additional runtime modifications are authorized by this notebook alone.

## Controlled per-object tests (not yet run)

Set target A to a known stock value, B to a different stock value, then change A only. Reopen both menus, record displayed values and journal, repeat with stream independently. Restore values before disabling. Repeat across reconnect and restart in a separate test, watching for sync-induced changes. Do not record user identifiers in public evidence. Current journal cannot distinguish targets by identity.

For acoustic verification, use a repeatable quiet source with consent and unchanged output volume; compare equal-duration samples at 100, 200 and 400 with clipping monitored. Do not use subjective listening alone as proof. Any measured internal argument is not necessarily the effective output gain.

## Next bounded numeric trace (planned, not executed)

See TRANSPORT.md, sixteenth inspection. Temporary native observation at 0x6067f70 (R9+0), 0x68c41b0 (R9+8) and 0xaf8a65b (R8+4, tag 0x27), filter exact expected callers. The debug endpoint GET /events?match=native&limit=256 on localhost:4242 returns newest first. The running isolated test home has its own debug-shell-token; use locally, never print or share it. The native event peek array is RCX/RDX/R8/R9 order, each readable preview 16 bytes. Read the float as little-endian binary32. Ring capacity 256; hook log limits are not hit limits. Restore target setting, unhook only newly installed IDs, preserve raw logs locally, export numeric summaries only. No rebuild or patch is needed for this observation step.

## v5 isolated build and launch plan

Keep the original v4 artifacts in target/dev-fast; use a different CARGO_TARGET_DIR for the new loader and do not install over normal Sunbird. Build only phoenix-loader with SUNBIRD_VOLUME_BOOST_TEST=1 and the previously working GNU/MSYS2 tools. Preserve the existing v4 injector if it is still the known earlier binary. The merged newer injector invokes discord::apply even when an explicit DLL is supplied; this may promote a staged Discord update and invalidate the fingerprint. The reviewed d488d63 injector has no such apply call. Use that earlier injector with the explicit new DLL, check the installed executable SHA-256 before launch, and stop if it changed. Do not remove pending updates. Keep v4 home settings separate from v5 home if practical; this does not isolate Discord account/state. First verify the new probe is installed and stock pass-through tracing works. Do not arm until a controlled single-target test; explicit stock-volume change is required to restore an already-submitted command. No launch or build has been executed by the assistant.

## v6 test plan

Preserve v5 DLL in a separate backup folder, fully close the test client, fast-forward the experiment branch and reuse target-v5 for incremental compilation of phoenix-loader only. Use the reviewed old injector and fingerprint guard as before. Start disabled/idle, enable test, choose a quiet single target at a stock value, and arm with volumeBoostProbe("arm"). Within 15 seconds click above the stock slider cap once; do not drag or change another target. Inspect volumeBoostTest(true) tail and volumeBoostProbe("status") after the two-second burst; verify duplicate 200 commands were all substituted, note any later stock commands and compare audio. Cancel and explicitly set original stock volume. This is planned, not a measured v6 outcome.

## Bundled receiver capture

From the experiment branch on the Windows machine, with v6 running and the probe inactive, run `pwsh -NoProfile -File .\scripts\volume-receiver-capture.ps1`. Follow its single volume-change instruction. It uses the existing v5 test-home token locally and saves a reduced JSON report in the current directory. Do not send the token or raw `/events` data. It replaces only its three named existing observation hooks and removes them in finally; check cleanup flags if interrupted or a hook fails. Native observation hooks still patch live function entries and may crash the test client. No source build required. The script is untested on the actual Windows machine; report errors rather than retrying blindly.

## Bundled engine context capture

Run `pwsh -NoProfile -File .\scripts\volume-engine-capture.ps1` with the same build and inactive v6 probe. This follows the known receiver wrapper one dynamic caller higher and inspects static cross references and nine known engine string-load neighborhoods in the same run. Uses a fixed bound of 16 chunks of 500 instructions per candidate function, reusing decoded results for repeated functions. It does not recursively instrument unknown functions, modify gain, or rebuild. Output `volume-engine-capture.json`. Check cleanup and context completeness flags. Same native observation hook risk and snapshot limitations as the first capture. The first script ran successfully; the second has not run on the Windows machine.

## Static dispatch and process capture

Run `pwsh -NoProfile -File .\scripts\volume-dispatch-capture.ps1` with the same fingerprinted test client running. No volume interaction, hook installation/removal, rebuild or client restart required. Captures bounded complete code of 0xf04bce7 and 0xe496233, static cross references, up to four parent contexts and a process/module inventory limited to the Phoenix process tree and Discord-named processes. Names/IDs only, no command lines, environment, session token or raw event data exported. Output volume-dispatch-capture.json. A bounded decode may be incomplete; process/module reads can fail or race. Script not yet tested on Windows. The previous report's event snapshot can contain stale hook IDs; future dynamic scripts must solve capture isolation before counting or matching events.

## Tag-directed static capture

Run `pwsh -NoProfile -File .\scripts\volume-tag-capture.ps1` with existing test client. No volume interaction or hooks. Resolves outer table index 5 and nested table index 39 against fingerprinted module and verifies targets are decoded instruction boundaries. Traverses bounded direct CFG edges, stops at unresolved indirect/external branches, collects first eight distinct direct callees from inner path. Output volume-tag-capture.json. Static branch reachability does not prove runtime execution; unknown edges and truncation explicitly reported. Not yet tested on Windows.

## v7 receiver cap experiment

Use existing GNU build environment and old injector. Close test client before rebuilding target-v5; preserve working v6 DLL first. Build with SUNBIRD_VOLUME_BOOST_TEST=1. On launch `phoenix.native.volumeBoostTest(true)` must show `receiver cap 400: true` and all prior diagnostic flags true. Arm probe only in isolated controlled single-target test; change from below stock cap to UI 400, compare audible gain with stock 200 and report trace/status. Cancel and manually restore prior setting; restarting with previous DLL restores receiver instruction. The cap patch remains active for the lifetime of v7 even when UI/probe disabled. No global data change. Uncompiled and untested at commit time; if locator fails, do not arm or bypass it. Test uses same 400 internal command as v6, so changes only receiver cap, not the probe amplitude.

## v8 numeric and zero control

Build and launch using v7 procedure, preserve v7 DLL separately before rebuilding. `volumeBoostTest(true)` must show `receiver cap 400: true`, `receiver input trace: true`, `receiver post-clamp trace: true`, and earlier flags. Test on a single active local playback target. Confirm stock slider zero attenuates; restore to 200. `volumeBoostProbe("clear")` clears trace only while inactive. `volumeBoostProbe("arm-zero")` then click UI 400 once (do not drag), listen, report `volumeBoostTest(true)`; cancel, change UI to 100 and verify restoration. Repeat with `clear`, `arm`, UI 400 click, trace, cancel and manual restore. Zero probe may temporarily silence any qualifying command in the bounded window, not per-target; no automatic restoration. No raw target identity recorded. v8 build, locator and ABI untested; stop if flags false or crashes. No higher cap change.

## Downstream static capture

Run `pwsh -NoProfile -File .\scripts\volume-downstream-capture.ps1` with existing v8 client, probe cancelled and stock volume restored. No rebuild or interaction needed. Reads both known downstream consumers and up to 28 bounded functions, including direct callees and float-nearby second-level candidates. Saves volume-downstream-capture.json. No hooks, modifications, raw event data or tokens exported. Static read only; Windows execution not yet verified. Completeness flags, pending queue and function budget must be respected.

### Downstream capture revision

The first downstream script failed on Sunbird's JavaScript interruption limit (`Error: interrupted` during filter). No new report was produced by that run. Replaced monolithic eval with short per-operation calls and PowerShell-side traversal/analysis. Disassembly requests use at most 150 instructions, retry interrupted reads at 50/12, and preserve partial output and errors after each function. Root references remain separate best-effort calls. Same 28-function/12000-instruction overall budget and read-only scope. No Rust/DLL change or rebuild. Revised script is source-reviewed, not executed on Windows yet.

## Task tag capture

The revised downstream script decoded both roots, but silently produced no edges (likely base conversion; exact cause not established). Fixed scalar wrapping and added known call target validation. Do not rerun broad capture yet. Run `pwsh -NoProfile -File .\scripts\volume-task-capture.ps1` with existing v8 and inactive probe. Reads task dispatcher 0xf050ba7 and table index 2, walks bounded direct branch edges, captures predicate 0x8b161fa, alternate constructor caller 0x8b141b6 and up to five direct task callees. Saves partial volume-task-capture.json after each stage. No hooks, rebuild or volume interaction. Source-reviewed, Windows execution unverified; unknown branches and failures retained.

## Apply dispatcher capture

Run `pwsh -NoProfile -File .\scripts\volume-apply-capture.ps1` with existing test client. Reads 0x8b2b2f4, 0xaf8330b and 0x8afe59d; captures up to 12 candidate signed rel32 jump-table windows (32 entries each, targets verified against decoded instruction boundaries). Does not infer actual table index or table length. Bounded separate reads, partial report, no hooks, rebuild or volume change. Output volume-apply-capture.json. Windows execution unverified.

## Concrete method capture

Run `pwsh -NoProfile -File .\scripts\volume-method-capture.ps1` with v8 running, probe inactive and ordinary volume restored. Change one audible source from 100 to about 150 after NOW. Three temporary observation hooks; reject existing target hooks, exclude prior identical snapshots, remove only newly installed hooks in finally. Resolve the 0x12 subtype's table slot within the matched main module, then bounded disassembly of up to four concrete method candidates. Report volume-method-capture.json; no raw identity/args/peek or token exported. Table read after event is non-atomic; no float at record+0x20 captured by 16-byte peek. Hook risk remains. Source-reviewed, not Windows-tested. No build required.

## Concrete gain conversion capture

Run `pwsh -NoProfile -File .\scripts\volume-gain-capture.ps1` with existing v8 test client. Validates known method slot, reads conversion 0xb51e02b and setter 0x86b2a10, candidate scalar constants (both f32/f64 interpretations), direct call context, up to 12 bounded functions prioritized by float-nearby calls or tail jumps, partial output. No hooks, rebuild, or volume change. Output volume-gain-capture.json. Not executed on Windows yet; selection heuristic and bounds can omit relevant code, and scalar candidate interpretation requires instruction-width analysis.

## v9 scoped gain conversion experiment

Close test client, preserve v8 DLL, build and launch with same GNU environment and old injector. Enable volumeBoostTest(true), require receiver flags and new gain conversion trace true. Restore normal 100 then 200 and compare sound. Clear inactive trace, arm normal probe, click UI 400 once. Expected trace: receiver post clamp 400, gain stock 400 -> 2, gain sent 400 -> 4. Report listening outcome and trace. Cancel, manually set 100, verify restoration, disable experiment or restart. Scope is exact 400 input while enabled, not identity-bound or time-bound at conversion; upstream bounded probe remains unchanged. No general amplification/persistence yet. Source reviewed, not built or tested against Windows binary; stop if locator false or instability.

## v10 control

Close client, back up v9 DLL, rebuild and launch as v9. Enable test, require all flags including gain command trace true. One audible target only. Restore 100 then 200. Clear trace and arm-half, click UI 400 once. Expected receiver 350, gain stock 2.0, gain sent 0.5, gain command 0.5. Listen, read journal, cancel and restore 100 then 200. Repeat with arm (expected receiver 400, gain sent and command 4). Restore manually and disable/restart. No new gain cap. Do not equate trace with actual PCM. Source reviewed, not compiled or Windows tested.

## Engine command capture

Use existing v10, no rebuild. Repeat normal arm after cancel, restore 100 then 200, clear trace, click 400 once. Report journal and listening result, cancel and restore 100. Then run `pwsh -NoProfile -File .\scripts\volume-engine-command-capture.ps1`. Read-only bounded static capture of 0xb596370 (record submission candidate) and 0xb595f30 (diagnostic/enum candidate), up to 12 related functions and 16 separate string anchor queries. Output volume-engine-command-capture.json. String matches are candidate leads only; calls and constants are heuristic, unresolved indirect calls possible. Existing report prefix verifies executable and method slot. Source reviewed, not Windows-tested.

## Engine route capture

Run `pwsh -NoProfile -File .\scripts\volume-engine-route-capture.ps1` in existing v10 client, probe cancelled, ordinary volume restored. Decodes expected naming-table entry with outer branch validation and bounded reads, captures independent named anchor contexts and queue producer 0xfb7df20, chooses unique eligible callees before applying limit. Report volume-engine-route-capture.json. No hooks, rebuild, gain change or audio recording. Source reviewed, not Windows-tested. The exact v10 4x listening outcome is still needed.

## Engine receiver search

With current v10, probe inactive and ordinary volume restored, run `pwsh -NoProfile -File .\scripts\volume-engine-receiver-capture.ps1`. Static scans for queue geometry, groups hits by function, prioritizes stride/copy with matching geometry, excludes known sender from selected candidates, reads up to 16 candidate bodies and geometry-matching refs, plus exact name-reference parent. Saves partial volume-engine-receiver-capture.json. No hooks, gain changes or rebuild. Pattern coverage and native scan limit 64 may omit receiver; Windows execution unverified. If no good candidate, use narrower encoding variants or dynamic tracing, not blind cap changes.

## Targeted dequeue capture

Do not repeat broad scan. Run `pwsh -NoProfile -File .\scripts\volume-engine-dequeue-capture.ps1` with existing v10, probe inactive and ordinary volume restored. Reads six exact geometry candidates and up to ten unique caller bodies, saves caller references and a bounded call-site window if a parent body is truncated before its reference. Partial report saved after each body. Output volume-engine-dequeue-capture.json. No hooks, rebuild, gain change or audio recording. Source reviewed, not Windows-tested. General scan selector also fixed to include multiple rare geometry matches.

## Engine consumer capture

Run `pwsh -NoProfile -File .\scripts\volume-engine-consumer-capture.ps1` in existing v10. Reads exact reader parents 0xfb972f0 and 0xfb95980, up to 12 bodies and 15000 instructions, bounded direct caller ancestry, call-site windows and candidate jump tables. Saves partial volume-engine-consumer-capture.json. No hooks, rebuild, gain change or audio recording. Source reviewed, not executed on Windows. Indirect callers and large/truncated dispatch bodies can require further focused inspection.

## Focused engine dispatch capture

Run `pwsh -NoProfile -File .\scripts\volume-engine-dispatch-capture.ps1` in existing v10. Verifies three known call sites, reads 0xb5c4380 and 0xb5accf0 (up to 12000 instructions each), candidate relative jump tables (up to 64 entries, may include adjacent tables; confirm actual bounds), scalar constant candidates and refs. Output volume-engine-dispatch-capture.json. No hooks, rebuild, gain change or audio recording. Source reviewed, not Windows-tested. Tables may use other encodings or exceed cap; indirect targets not resolved automatically.

## Participant dispatcher capture

Run `pwsh -NoProfile -File .\scripts\volume-participant-dispatch-capture.ps1` in existing v10. Checks common wrapper and nested handoff call targets. Reads 0xfae7210 up to 22000 instructions, tables/constant candidates and bounded static control-flow windows at candidate indices 7/11 (120 instructions each), optionally captures up to eight unique direct float-nearby callees within a 30000-instruction overall budget. Saves volume-participant-dispatch-capture.json. Candidate path selection is heuristic, linear context can include adjacent blocks, no claim of actual dispatch index or dynamic execution; Windows execution unverified. No hooks, rebuild, gain change or audio recording.

## v11 participant cap experiment

Close client, back up v10 DLL, build and launch same GNU environment and original injector. Enable test and require participant cap 4x true along with prior flags. Set 100 then 200, clear inactive trace, arm, click 400 once within 15s, listen and report volumeBoostTest(true) output. Expect gain command 4; cap patch verification only, not a dynamic post-clamp trace. Cancel, restore 100, disable or restart stock. Cap patch stays installed in experimental process. Windows build/locator unverified; stop if false or unstable. Downstream call ABI not yet inspected, so no additional typed hook.

## Post-v11 participant gain capture

Use existing v11 (no rebuild), cancel probe and restore ordinary 100%. Run `pwsh -NoProfile -File .\scripts\volume-participant-gain-capture.ps1`. Verifies original executable and known method slot, reads live cap operand and f32 value from the actual patched instruction, validates downstream call target, disassembles 0xfc827b0 and bounded related direct calls. Output volume-participant-gain-capture.json. No hooks or gain mutations. Static capture cannot confirm dynamic call execution or scalar XMM1. Source reviewed, not Windows-tested.

## Audio-path reconnaissance

Use existing v11 with probe cancelled and ordinary volume restored; no rebuild. Run `pwsh -NoProfile -File .\scripts\volume-audio-path-capture.ps1`. Combines existing live cap verification and bounded participant method traversal with 26 independent string queries and up to 12 ranked candidate bodies (separate 6000-instruction budget). Save partial report after each query/body. Output volume-audio-path-capture.json. String matches, DSP-like instructions and static direct edges are hypotheses only; native result caps, optimized/inlined code, indirect calls and bounded body reads can omit relevant functions. No hooks, audio buffer reads, recordings or gain changes. Source reviewed; Windows execution unverified.

## v12 minimal mode

Close client. Preserve v11 and use separate CARGO_TARGET_DIR target-minimal. Set SUNBIRD_VOLUME_BOOST_TEST=1 and SUNBIRD_VOLUME_BOOST_MINIMAL=1; same GNU toolchain and old injector, DLL target-minimal/dev-fast/phoenix.dll. Enable volumeBoostTest(true), require minimal v12 and both traces true. Stock slider stays max 200. Adjust target to 100 then 150 or 100 as baseline, cancel/clear/arm, promptly set 200 once. Expect participant update ~1.9953 or 2 -> 4.0; observe selected replay and subsequent stock update. Listen after burst, report trace; restore 100 and cancel. Only a single controlled target; avoid other adjustments. Half/zero control available if necessary. No prior cap patch or UI extension. Windows build/locator and new unit test unverified; stop if flags unavailable. Remove MINIMAL env and use prior v11 DLL to return to old experiment, or stock to remove hooks.

## v13 repeatable A/B without timeout

Close client; rebuild minimal target with both compile-time env flags as in v12, preserving prior DLL if needed. Enable volumeBoostTest(true), require minimal v13 and both hooks ready. Cancel, clear, stock; adjust same target 199 -> 200 and listen. Set volumeBoostProbe("boost"), adjust 199 -> 200, listen. Set "stock", adjust 199 -> 200, listen. Repeat freely, no timer. Boost always applies at near-stock max for the selected context until manual stock/cancel. Status reports mode, selection and modifications since last mode switch. Journal retained across mode changes. Half/zero optional causal controls, not necessary for initial A/B. Cancel and restore 100 before leaving call. Do not disconnect or change target while boosted; address reuse not production-safe. Windows compilation and tests pending.

## v14 phase 1 — identity aliases (no rebuild)

Use merged minimal v13, set stock/cancel, restore ordinary values. Two consenting participants A/B in one call; prepare both at 100%. Run scripts/volume-identity-capture.ps1, follow four prompts with one click each (A150, B150, A100, B100). Temporary generic entry observers for native map, gain constructor, participant dispatch, limit 64 each per phase. Report volume-identity-capture.json, equality aliases only, numeric volume and counts/cleanup. Raw argument snapshots remain in local DevTools event ring; do not share raw events. No direct leaf observation, no complete key proof from 16-byte peeks, no dynamic identity claim yet. Hooks change code temporarily, potential client crash, restart if cleanup fails. Source reviewed, not Windows-tested. No new DLL needed.

### Identity capture revision 2 (supersedes exact-percent instructions)

Two different people A/B, any initial volume. Start each phase in PowerShell, press Enter to arm, then open the correct user's menu in Discord and change volume slightly, return to PowerShell and press Enter. A, B, A, B. No required percentages, no opening menu before arming. Output volume-identity-capture-v2.json. Added aliases of existing observer peeks, no new read operations. Do not share raw event logs. Report if same target was used; no identity proof yet.

### Identity layout capture (after successful revision 2)

Run `pwsh -NoProfile -File .\scripts\volume-identity-layout-capture.ps1` in the running build-2383 client environment; output `volume-identity-layout-capture.json`. No voice call or slider actions required. Fingerprint and call edges checked; read code only, bounded known roots and windows, partial output saved. Windows execution pending.

### Full-key identity capture (requires rebuilt minimal DLL)

Close Phoenix; preserve v13 DLL. Set SUNBIRD_VOLUME_BOOST_TEST=1, SUNBIRD_VOLUME_BOOST_MINIMAL=1, SUNBIRD_VOLUME_IDENTITY_TRACE=1, build loader in a separate target-identity directory. Start with old injector, same home and 2383 executable. Enable volumeBoostTest(true), cancel, stock. Run scripts/volume-identity-full-key.ps1, A/B/A/B with any small volume changes, export volume-identity-full-key.json. Generic hooks unchanged, specialized events contain bounded pseudonymous equality aliases only. Hash collisions possible; no actual Discord user ID exported or validated externally. Run targeted volume_identity_tests on Windows. Temporary entry hooks may crash; stop on cleanup failure. No permanent boost changes.

### Full-key revision 2 (supersedes v1)

Rebuild same target-identity directory with existing three flags, close Phoenix first. Run targeted volume_identity_tests (three) and minimal_tests (three). Launch old injector, enable minimal v13, cancel. Same script `volume-identity-full-key.ps1`, A/B/A/B arbitrary small changes, output `volume-identity-full-key-v2.json`. Revision handshake prevents old DLL. The 4 temporary entry hooks plus existing leaf diagnostics capture only exact callers and tag; 32 matched events/site and 32 leaf entries, capped counters show possible truncation. No actual boost during identity test. Thread/sequence correlation and leaf object alias are diagnostic only. No raw identifiers, audio or cached pointer access. Restore stock manually; restart on cleanup failure.
