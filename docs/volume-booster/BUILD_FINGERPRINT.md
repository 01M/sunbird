# Build fingerprint and upstream synchronization

Collected from the running Windows Phoenix installation on 2026-12-04 using Get-Process, file version metadata and Get-FileHash SHA256. The main executable and crash handler were reported separately.

| Field | Main executable | Crash handler |
| --- | --- | --- |
| Name | Discord.exe | Discord Phoenix Crash Handler.exe |
| File version | 0.1.0.2383 | 0.1.0.2383 |
| Product version | 0.1.0.2383 | 0.1.0.2383 |
| Size (bytes) | 512091064 | 8135096 |
| SHA-256 | `2A88FBC673A73937C3995C189B8127B3477AFEE468479BBF14D9C30D1E0A2945` | `556AD1D1BC5FFFA39B583E8146A402C8CBA84B6B0E9055B7C4215F1701A4BADA` |

Full DevTools version string, commit and channel have not been supplied for this particular capture. The main executable is the research target, not the crash handler. Hashes identify the on-disk files at collection time, not an independent hash of the mapped image.

## Source and runtime distinction

- Tested runtime: diagnostics v4, [fd9a439](https://github.com/01M/sunbird/commit/fd9a439477cf56fe269ed4c60894aa2c117ef27f), Sunbird 0.6.7, original upstream d488d63.
- Current merged source: [f5cf58d](https://github.com/01M/sunbird/commit/f5cf58dcf9c6c32264f59460a67a2ebb305e5131), upstream [9823d96](https://github.com/sunbird-tools/sunbird/commit/9823d96a4de863cc1286d87a01cf9675004e53af), Sunbird 0.6.8. Nine upstream commits integrated; local runtime and locator module blobs unchanged; two shared registration files merged.
- The merged source has not yet been compiled or run. Do not label its runtime compatibility as verified.
- Upstream 0.6.8 contains locator fixes for build 2498. Those are not evidence of compatibility of our custom locators on 2498.
- The new launcher calls discord::apply before launching, including with an explicit DLL path. An already staged Discord update may change the binary and invalidate the RVAs. Preserve the running instance during this research pass; re-fingerprint and revalidate if the client changes.

The earlier recorded module base is 0x7ff6fa450000, consistent with the new disassembly. It is an ASLR-dependent observation, never a runtime constant.
