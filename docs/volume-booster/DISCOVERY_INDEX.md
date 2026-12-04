# Discovery index

Historical search results and candidate addresses, retained to avoid redoing the initial reconnaissance. This is a working index reconstructed from research notes, not an exhaustive fresh scan. RVAs are build-specific. Roles not dynamically verified are explicitly candidates.

## Strings and code references

| Query | Referencing function / call-site RVAs | Interpretation |
| --- | --- | --- |
| User Volume | 0x32d32a0 / 0x32d3503; 0x4ae39ae / 0x4ae3a7d | shared UI candidates; first verified |
| Stream Volume | 0x32d32a0 / 0x32d34a5; 0x4ae39ae / 0x4ae3a29 | same UI candidates |
| set_user_volume | 0x105e9797 / 0x105ec09c | serialization/dispatch candidate, not confirmed engine |
| set_local_volume | no references reported | not proof of absence |
| set_stream_volume | no hits reported | not proof of absence |
| set_output_volume | 0x104850d0 / 0x10485110; 0x105ee4e8 / 0x105ef920 | candidate output control, do not confuse with per-user gain |
| set_volume | 0xfdfe422 / 0xfdfebd0, 0xfdfec9e; 0x1127a2c5 / 0x1127a3b9; 0x1127b053 / 0x1127b13b | unclassified |
| user_volume | 0x6da7c1c / 0x6da7c49 | verified constructor label |
| user_volume | 0x6551d80 / 0x6551da5, 0x6551dfd | telemetry user_volume_setting_updated |
| user_volume | 0xdb4d2a0 / 0xdb4d593 | UI layout, not gain |
| user_volume | 0xdcb2490 / 0xdcb2590, 0xdcb259f | async panic metadata |
| local_volume | 0x5f59570 / 0x5f59629; 0xf1c9f80 / 0xf1cade3 | local_volumes settings references; actual storage and sync path unverified |

### stream_volume search

String RVA | Function RVA | Reference RVA
--- | --- | ---
0x135ba7c1 | 0x306b430 | 0x306b48a
0x135ce782 | 0x6da7d09 | 0x6da7d36
0x135ce939 | 0x6da9cf3 | 0x6da9d20
0x135d24a2 | 0x3183680 | 0x31841e0
0x135d8e50 | 0x31e07f0 | 0x31e0800
0x135d8e50 | 0x31e0820 | 0x31e0848
0x135f392b | 0x32f2fa0 | 0x32f43f6
0x135f883a | 0x3300d83 | 0x3300e1a
0x136082fa | 0x33ee4c9 | 0x33ee555
0x13629c22 | 0x35448e0 | 0x3544afe
0x16be656a | 0xdbda550 | 0xdbda70e, 0xdbda73d
0x16c021e2 | 0xdc9f2f0 | 0xdc9ff50, 0xdc9ff69

The verified stream operation constructor is 0x6da9cf3. Other hits are not necessarily relevant.

## Forward wrapper references

Earlier scan found the following call sites and containing functions. Only 0xdb33d8a in 0xdb33cb0 is dynamically confirmed for the current prototype.

| Call site | Function |
| --- | --- |
| 0x31cad2e | 0x31cac73 |
| 0x31cdaf8 | 0x31cd9a3 |
| 0x345768d | 0x3457660 |
| 0x34ab27e | 0x34ab26e |
| 0x7e2e640 | 0x7e2e530 |
| 0x7e2e84a | 0x7e2e750 |
| 0xdb33d8a | 0xdb33cb0 |
| 0xdb341cd | 0xdb34110 |
| 0xdb5005e | 0xdb5001c |

Inverse wrapper had 11 reported references. Shared f32 200 at 0x130200f4 hit the 64-result cap; f64 200 at 0x130d52b8 had 23 reported references. Neither is safe as a global patch target.

## Read and write path notes

Earlier static analysis: shared UI 0x32d32a0 selects a user/stream branch, calls one of 0x5b78d50 or 0x5b76ed0, then inverse at 0x32d33a5 and slider builder at 0x32d33c1. Which backing store each getter uses and whether it applies a clamp remain open.

The callback 0xdb33cb0 reads f32 at RDX+8. A tag at RDX+0 and flag at +4 affect branching, not fully classified. A branch calls 0xa606590 before forward conversion; another bypasses it. Both analyzed downstream branches receive the converted value: one passes it on stack to 0x31ca716, the other packages a 24-byte argument for 0x6d98d25.

The callback wrapper 0xdb455c0 is referenced by a Rust vtable at 0x16bdc4b0; a construction path at 0xdaded13 leads back to shared UI. Vtable/capture layouts are historical static-analysis notes, not a public ABI.

At 0x31caa04, the examined queue path reads f32 at 0x31caa7f, copies it at 0x31caad5, calls 0x6d9d253 at 0x31cab13 and then 0x322edcc at 0x31cab2a. This is not a verified engine boundary.
