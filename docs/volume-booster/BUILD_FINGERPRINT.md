# Build fingerprint and upstream synchronization

> **Current reference:** Phoenix 2498 (SHA-256 below) for static N1/N2 evidence. The latest live probe logs identify an installed Sunbird updater version, not a freshly measured Phoenix executable hash. Recheck the actual binary before any native diagnostic or write. See [active plan](IMPLEMENTATION_PLAN.md).

| Reference | Identifier | Evidence |
| --- | --- | --- |
| Historical Phoenix 2383 | 0.1.0.2383 | On-disk fingerprint below; v13 audible proof. |
| Reference Phoenix 2498 | 0.1.0.2498 | On-disk fingerprint below; 2498 static captures and prior scoped tests. |
| Research branch SDK | 0.6.9 | Probe compilation transcript; not installed host identity. |
| Installed Sunbird host | 2026.12.06.0103-54433f4 | Operator updater console during N2.4; not an executable hash or independent upstream audit. |
| Latest live diagnostic | volume-sync-probe 0.1.1 | Installed WASM compiled and initialized; N2.5 response-shape observation. |


Collected from the running Windows Phoenix installation on 2026-12-04 using Get-Process, file version metadata and Get-FileHash SHA256. The main executable and crash handler were reported separately.

| Field | Main executable | Crash handler |
| --- | --- | --- |
| Name | Discord.exe | Discord Phoenix Crash Handler.exe |
| File version | 0.1.0.2383 | 0.1.0.2383 |
| Product version | 0.1.0.2383 | 0.1.0.2383 |
| Size (bytes) | 512091064 | 8135096 |
| SHA-256 | `2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945` | `556AD1D1BC5FFFA39B583E8146A402C8CBA84B6B0E9055B7C4215F1701A4BADA` |

Full DevTools version string, commit and channel have not been supplied for this particular capture. The main executable is the research target, not the crash handler. Hashes identify the on-disk files at collection time, not an independent hash of the mapped image.

## Historical 2383 source and runtime distinction

- Tested runtime: diagnostics v4, [fd9a439](https://github.com/01M/sunbird/commit/fd9a439477cf56fe269ed4c60894aa2c117ef27f), Sunbird 0.6.7, original upstream d488d63.
- Current merged source: [f5cf58d](https://github.com/01M/sunbird/commit/f5cf58dcf9c6c32264f59460a67a2ebb305e5131), upstream [9823d96](https://github.com/sunbird-tools/sunbird/commit/9823d96a4de863cc1286d87a01cf9675004e53af), Sunbird 0.6.8. Nine upstream commits integrated; local runtime and locator module blobs unchanged; two shared registration files merged.
- The merged source has not yet been compiled or run. Do not label its runtime compatibility as verified.
- Upstream 0.6.8 contains locator fixes for build 2498. Those are not evidence of compatibility of our custom locators on 2498.
- The new launcher calls discord::apply before launching, including with an explicit DLL path. An already staged Discord update may change the binary and invalidate the RVAs. Preserve the running instance during this research pass; re-fingerprint and revalidate if the client changes.

The earlier recorded module base is 0x7ff6fa450000, consistent with the new disassembly. It is an ASLR-dependent observation, never a runtime constant.

## Build 2498 transition — 2026-12-05

Operator confirmed on-disk main executable FileVersion/ProductVersion 0.1.0.2498, length 526333880, SHA-256 `30445D313029BEA0982B106460D96C9033B36E427CA0B6D47D00F7FE87684898`. Previous 2383 SHA remains historical evidence and must not be changed in its capture scripts. The active-mute experiment stopped at its SHA guard after launcher invocation; no phase ran. Staged update application by the launcher is a plausible explanation, not independently established for this event. Do not inject experimental DLLs into 2498 until structural and ABI revalidation. Offline `sigscan <exe> volume-check` now inventories existing structural locators and bounded old-build anchors; it never launches or modifies the target. New static matches are not compatibility certification. No new runtime support yet.
