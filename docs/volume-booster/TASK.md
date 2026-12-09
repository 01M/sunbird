# VB-W05: One benign Native API host contract trial

State: READY (planning and preparation; publication not yet authorized).
Planning base: 80039472becdfd5029ea57acc95518dec3df9560.
VB-W04 accepted; operator reports independent review complete.
[Previous acceptance and artifacts](https://github.com/01M/sunbird/blob/80039472becdfd5029ea57acc95518dec3df9560/docs/volume-booster/TASK.md).
Native API remains preferred. N2 open, N3 blocked.

## Outcome

One bounded operator-controlled trial of the existing inert diagnostic
package, including consent refusal and a genuine SHA-256 mismatch,
followed by normal activation and lifecycle. No voice call, audio changes,
host resource registration, reverse engineering, new framework or runtime
modifications. No research cycle solely to increase coverage.

## Preparation and delivery

- Use the existing VB-W04 fixture source and SDK packer. Reuse the exact
  tested DLL if available and its recorded digest matches; do not rebuild
  the client or rerun the six DLL and four runtime tests. Verify the
  fingerprint of the stock reference client and supported Sunbird version,
  use an isolated test configuration with no unrelated active plugins,
  and preserve user data and previous research artifacts.
- Proposed delivery: one dedicated, clearly labeled test-only GitHub
  prerelease asset in the public 01M/sunbird fork, not a production release
  or upstream submission. Publish only the benign fixture DLL, subject to
  explicit approval. Alternative: an existing trusted HTTPS static-file
  host serving the identical bytes. No authentication secrets, raw caches,
  test account data or proprietary artifacts. No TLS exceptions, manual
  consent/cache edits, or debug-console native load. Source review confirms
  native::load requires HTTPS and checks the downloaded bytes before
  ordinary loading; fetch::get follows redirects. Verify the actual URL
  returns the exact DLL bytes without credentials before use.
- Use the existing VB_W04_DLL_URL and VB_W04_DLL_SHA256 packaging inputs
  to prepare two local variants of the same WASM component. One pins the
  real digest, the other a different, syntactically valid 64-hex digest.
  Use the same HTTPS URL and unchanged DLL. Keep the variants separately
  named in the local output directory; install only one at a time through
  the supported plugin UI. The negative variant is never published.
  Verify package identity, variant digests and manifest, record actual
  hashes. The wrong digest must not correspond to a cached file in the
  fresh test configuration. No plugin or DLL source change required.
- Local preparation is delegated to Codex; do not start a client or
  publish a release as part of unattended preparation. If the actual HTTPS
  URL is unavailable, report the delivery blocker and stop before packing
  final variants. Once delivery is approved and ready, present all
  operator actions together. No repeated broad research.

## Unified operator scenario

| Step | Expected result / required evidence |
| --- | --- |
| 1. Negative variant, ordinary first enable | Native warning appears; choose Not Now. No success marker or ordinary library initialization. Record actual denial status; do not confuse lack of logs with proof of no mapping. |
| 2. Same negative variant, ordinary retry/approval | Use supported retry or normal restart if needed, allow only the known inert fixture. Any per-library prompt uses ordinary consent. Host must report actual downloaded SHA-256 differing from the expected valid digest. A permission error, network error or malformed digest is not a hash-mismatch pass. No successful call. |
| 3. Remove negative variant, install correct variant | Ordinary uninstall/install and approval; no side-loading the cache or editing permissions. Confirm normal host load and the fixture's existing "Native contract fixture returned ok" marker. |
| 4. Disable, enable, ordinary reload/restart | Record actual UI state and fresh success marker after activation. No additional call should be initiated while disabled; this alone does not establish host cleanup timing. Use the supported UI only. |
| 5. Safe Mode with fixture previously enabled | Use ordinary Restart without plugins, confirm Safe Mode and that the ordinary session is suppressed. No fresh success marker. Mapping of the DLL may still occur; do not assert absence of mapped image or proof of unload. |
| 6. Normal restart and uninstall | Verify ordinary activation returns when expected, then remove the fixture using the UI. Restore the original configuration. Confirm removal and no subsequent ordinary activation. |

Collect only minimal plugin-specific status/error lines and screenshots if
needed, with private data omitted. No entire application logs, real account
IDs, credentials, private messages or recordings. If observed behavior
differs, stop, record the exact case, disable/uninstall the diagnostic
normally, and restore the original configuration. Do not retry indefinitely.
The inert fixture owns no host resources, so this trial cannot validate
host-driven hook cleanup or audio restoration. Record evidence as observed,
source-reviewed or unverified. No claims of complete containment, native
state ownership or N3 readiness.

## Acceptance and next step

Accept the delivery contract only within observed scope after one scenario.
If the user-facing denial, digest rejection, successful call or lifecycle
fails, record the concrete blocker; fix only what is needed to resolve it.
Do not start a second generic Native API research effort or parallel
Held/Tweak implementation. Update TASK and durable STATUS/TEST_RESULTS
with actual outcomes and stop for review. After acceptance, proceed to the
next bounded VolumeBooster-specific design/development step under the
existing Native First gates. N2 and N3 safety criteria are unchanged.
No above-stock connected-account writes, audio mutation or production
release authorized.
