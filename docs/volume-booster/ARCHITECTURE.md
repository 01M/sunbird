# Architecture

## Goals

Extend native user/stream controls while keeping volume independent for every object, preserving stock behavior when disabled, avoiding global constant changes, and failing closed on incompatible binaries. Keep local amplification separate from account synchronization if the latter has a stock range restriction (not yet verified for Phoenix).

## Current implementation (diagnostics v4)

- [Runtime](../../crates/runtime-desktop/src/volume_boost.rs): compile-time environment gate, runtime toggle, call-site detours for inverse conversion and slider construction.
- [Locators](../../crates/sigs/src/locate/volume_boost.rs): PE64 pattern matching, call-edge validation, source labels, original constants, unique filtered matches.
- Integration: runtime-desktop/src/lib.rs, runtime-desktop/src/js/native.rs, sigs/src/locate.rs.
- Stock limit 200; experimental limit 400. Forward math is not changed.
- Diagnostic detours record inverse input/output, forward input/output, and f32 at +0x10 in user/stream operation arguments. All observed values are passed through unchanged.
- 256-entry bounded mutex-protected journal, monotonic event IDs; enabling after disabling clears journal (not sequence counter). Repeated enabled calls return existing journal. No per-object identifiers or explicit reset yet.
- Core hook readiness and diagnostic hook readiness are distinct. If a diagnostic locator fails, the other hooks may still work. Partial installation of core hooks leaves the experiment disabled if readiness fails; no transactional unhook is implemented.

## Observed flow

```text
UI slider -> change callback -> forward conversion
          -> user/stream operation constructor [measured]
          -> async transport [unresolved]
          -> voice engine receiver [unresolved]
          -> effective audio gain [unverified]
```

The inverse call is a read/display path, not proof of persistence. A constructor is not the engine receiver. Numeric arguments are not measured PCM gain.

## Limitations

No custom persistence, account sync handling, public SDK/WASM API or production compatibility tests. User and stream independence must be tested with multiple targets, menu reopening, reconnect and restart. The diagnostic journal cannot attribute adjacent records to an identity without a controlled test.

Before shipping, review the hook ABI, locator robustness across builds, logging overhead and failure/rollback semantics. Never log raw user IDs, private audio or authentication material.
