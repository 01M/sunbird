# N1 — Native volume site crosswalk (2026-12-06)

Authoritative execution plan: [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md). This is an offline evidence checkpoint, not a patch list authorized for execution.

## Pinned sources and constraints

- Our branch at a036c53, [locator source](https://github.com/01M/sunbird/blob/a036c53fd4038c342c4836c62ceb78a5d1c079bb/crates/sigs/src/locate/volume_boost.rs), TRANSPORT.md, TEST_RESULTS.md; prior live and static results are kept distinct.
- PhoeCord a32930c1089e3000c601433c7a49d944616ffc42: [seven site declarations and operand shapes](https://github.com/Nanda070/phoecord/blob/a32930c1089e3000c601433c7a49d944616ffc42/crates/phoecord-loader/src/hooks/found.rs#L369-L446), [2208 signatures](https://github.com/Nanda070/phoecord/blob/a32930c1089e3000c601433c7a49d944616ffc42/signatures/phoenix.toml#L126-L151), entry.rs install_volume_booster, hooks/volume.rs, ui/voice.rs; PRs #219/#221/#249. Vencord blob 0592fca5b26c7bc48f8e3ac1291b9732cde24ba3.
- PhoeCord's seven sites all refer to f32 200, three specifically for stream slider drag/fill/keys. Its EngineClamp shape is the same finite fallback branch/zero/max/min family as our 2383 receiver (not the 2.0 participant dispatcher). UserClamp/StreamClamp have the same guarded max and load sequence as our two native setter variants; exact user-vs-stream label assignment across builds remains unproved. Their MenuSliderMax call prefix is a suffix of our ROOT pattern; semantic correspondence strong but exact callee offsets are build-dependent. No source transplantation.
- PhoeCord groups are user, stream, engine, menu slider and three stream slider operands. install_volume_booster returns true if any group succeeds; it does not require the entire audio chain. Patches are process-lifetime; group rollback attempted, errors ignored on restore. Do not copy this partial-readiness policy. Their current docs explicitly leave 2498 volume signatures and live in-call checks open.
- No claims that PhoeCord has no other volume implementation anywhere; this conclusion is scoped to the inspected declared and installed sites.

## Crosswalk

RVA values below are research references only, not production locators. 2383 and 2498 executable fingerprints in the active plan.

| Semantic stage / units | PhoeCord 2208 site | Our 2383 evidence | Our 2498 evidence | Assessment |
|---|---|---|---|---|
| Shared menu slider UI max f32 200 | MenuSliderMax; call then callee +0xdd | ROOT/SLIDER/CONSTRUCTOR validated; v4 visual range | inverse call 667e485, slider call 6487e23; locate passed | High-confidence same menu construction family, verify actual cap load and builder; not an actual same-build address comparison |
| Display/inverse math, UI max f64 200 | No separate listed patch | inverse wrapper and clamp validated | inverse math bb70180; same locator passed | Separate cap from slider constructor; inspect display roundtrip above stock |
| Forward UI -> raw | No dedicated patch | v4 UI 400 -> raw 794.3282 | forward call 6509bea, prior locator pass | Preserve original curve, not a gain clamp; no live above-stock 2498 proof |
| Client state raw max 200 | UserClamp/StreamClamp | B 5b79dc0 clamp load 5b79f1a; A 5b7b5a0 load 5b7b6fa; user and stream zero-flag converge B, other stream A | named setter thunk afb3e30 -> core afb5470; clamp block afb55c0..55d2, literal 12b18fc8; stream alternate not mapped | Shape match, not one-to-one name mapping; preserve early exit and snap; native storage/sync unproved |
| Keyed state raw f32 | No map replacement listed | getters 6aeb1a0 / 6af1680, defaults 100/18, native mutation 6067f70, actual user map plateau | local_volume getter afb3260, two live raw replies; map owner/stream path open | N2, no direct bucket mutation |
| Receiver raw max 200 | EngineClamp | 8b15f3f, load 8b15fa8, fallback 100, post-call 8b15fd9 -> af8d06b; v7/v8 evidence | Not relocated; prior volume-check didn't test this locator | Strong shape match against our RECEIVER_CLAMP; first missing voice stage |
| Raw -> gain, clamp 200 then /100 | No matching site in seven | leaf b51e02b, call e2c7488; fallback1, cap200, divisor100, 53 bytes | call cfb8268 validated by same full-body locator, tail d0f2140 | Confirm target and constants in focused report; not a new fifth cap |
| Participant update gain 0..2 | No matching site in seven | fae9867 cap load, store and leaf call fae98a3 | dispatcher cda4590, tag11 branch cda566a, cap block cda71a2, literal 12ae7ea0, lookup cda71d4, leaf call cda71e9 | Static + stock/active runtime match. Distinct unit from raw 200; no broad literal edit |
| Second/replay gain 0..2 | No matching site in seven | second leaf call faeaf30 | lookup cda8dda, leaf call cda8e06, same 2.0 literal but separate instruction | Static branch; tag9 reachability and active lifecycle still unknown |
| Final scalar setter | No listed hook | fc827b0, 32 bytes, subjective A/B/A v13 | fc47640, exact leaf, scoped A/B and mute/unmute verified | Useful fallback/measurement boundary; no need to change if native extension reaches it |
| Dedicated stream slider drag/fill/keys | Three listed sites | Not individually mapped | Not mapped | Separate stream gate, do not accidentally treat shared context menu as complete stream parity |

## Focused remaining voice capture

New sigscan command volume-native-crosswalk, revision 1, offline only. Uses existing independent UI/gain locators and relaxed form of our original RECEIVER_CLAMP: finite guard + branch displacements + fallback and upper raw constants, removes state-field suffix. Prints candidate count, at most eight candidate neighborhoods and entry refs; validates bounded function membership, fallback 100 and cap 200. Not an accepted locator, can miss changed encodings or find unrelated clamps. No new hooks, no live memory, no account data. UI builder prefix and inverse wrapper, conversion leaf and resolved original constants printed for unit crosswalk. A zero or multiple hit is not a reason to patch; follow verified callers or report missing. Caller/reachability evidence required even for one hit. Source not compiled/run by author.

Run after exact 2498 SHA guard using an offline sigscan build; no Phoenix restart or participants. Do not repeat previous 6457-instruction dispatcher dump or named-command capture just to reconfirm already established facts. Once report arrives classify receiver candidates and locate producer edges; only then close N1 voice mapping or explicitly document missing sites. Dedicated stream controls remain a scoped gap, not assumed mapped. N2 can proceed on existing setter/getter evidence without claiming N1 fully closed. No above-stock mutation authorized.

