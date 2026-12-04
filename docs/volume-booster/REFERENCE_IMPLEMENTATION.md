# Reference implementation and upstream requirements

## Vencord VolumeBooster

Source reviewed 2026-12-04: [src/plugins/volumeBooster/index.ts](https://github.com/Vendicated/Vencord/blob/main/src/plugins/volumeBooster/index.ts), observed Git blob 0592fca5b26c7bc48f8e3ac1291b9732cde24ba3. This is a behavioral reference, not copied implementation code.

- Configurable multiplier 1 to 5, step 0.5, default 2.
- Extends user and stream slider maxima (embedded desktop stock maximum 200).
- Web/Vesktop-specific path removes rounding, creates a Web Audio gain node and uses the media volume divided by 100 (zero when muted).
- Outgoing Audio Context Settings sync values are capped at 200.
- Incoming synchronized values should not overwrite local volume above 200.

The native Rust Phoenix client has a different audio pipeline. Do not assume the same internal gain representation or synchronization mechanism. A slider maximum of 400 is currently a UI experiment, not evidence that the final gain is exactly 4x or 8x. At the observed forward conversion boundary it maps to 794.3282. A product decision about mapping the above-stock UI scale should follow engine measurements.

## Sunbird

Pinned upstream [AGENTS.md](https://github.com/sunbird-tools/sunbird/blob/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/AGENTS.md) was re-read. It requires Rust-backed plugin APIs, native locators under crates/sigs, no hardcoded build-address fallback, real device validation, no private credential or chat captures, and no committed build output. Follow its style (edition 2024, three-space Rust indentation, nightly rustfmt for touched files only, explicit SAFETY invariants and targeted lints). Current experimental source has not yet been cleaned up for upstream style/lints.

Relevant entry points:
- [Desktop native DevTools](https://github.com/sunbird-tools/sunbird/blob/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/runtime-desktop/src/js/native.rs): console-only inspection and observation functions.
- [Plugin API declaration](https://github.com/sunbird-tools/sunbird/blob/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/runtime/phoenix.d.ts) and [WIT package](https://github.com/sunbird-tools/sunbird/tree/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/wit): future typed API integration.
- [Locator crate](https://github.com/sunbird-tools/sunbird/tree/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/sigs) and [sigscan](https://github.com/sunbird-tools/sunbird/tree/d488d63f44a4e8658833d35ca1d6d3c65acf7efc/crates/sigscan): locator validation.
- [PR #239](https://github.com/sunbird-tools/sunbird/pull/239) was reviewed during earlier reconnaissance as a notification/UI sound-volume proposal; it was not established as a per-user voice gain API. Its current status is not asserted here.

No public volume booster API has been established for the pinned baseline. The prototype exposes a trusted developer-console-only toggle, not plugin capability. Recheck upstream before designing any new public interface or opening a PR.
