//! Temporary N2.5 Windows route-origin diagnostic. No request/body mutation.
//! This is not the production VolumeBooster.
use std::{
   ffi::c_void,
   fs::File,
   io::Read,
   ops::Range,
   sync::{OnceLock, atomic::{AtomicUsize, Ordering}},
   time::{Duration, Instant},
};

#[path = "volume_outbound_shape.rs"]
mod outbound_shape;
#[cfg(all(test, windows, target_arch = "x86_64"))]
pub use outbound_shape::volume_final_body;
#[path = "volume_incoming_names.rs"]
pub(crate) mod incoming_names;

use phoenix_hook::image::{Format, Image};
use sha2::{Digest, Sha256};

const REFERENCE_SHA: [u8; 32] = [
   0x30, 0x44, 0x5d, 0x31, 0x30, 0x29, 0xbe, 0xa0,
   0x98, 0x2b, 0x10, 0x64, 0x60, 0xd9, 0x6c, 0x90,
   0x33, 0xb3, 0x6e, 0x42, 0x7c, 0xa0, 0xb6, 0xd4,
   0x7d, 0x00, 0xf7, 0xfe, 0x87, 0x68, 0x48, 0x98,
];
const MAX_EVENTS: usize = 4;
const MAX_FRAMES: usize = 32;
const WINDOW: Duration = Duration::from_secs(300);
const ROUTE: &str = "/users/@me/settings-proto/1";

#[link(name = "kernel32")]
unsafe extern "system" {
   fn GetModuleHandleW(name: *const u16) -> *mut c_void;
   fn RtlCaptureStackBackTrace(skip: u32, capture: u32, frames: *mut *mut c_void, hash: *mut u32) -> u16;
}

struct Trace {
   base: usize,
   executable: Vec<Range<usize>>,
   started: Instant,
   events: AtomicUsize,
}

static TRACE: OnceLock<Trace> = OnceLock::new();

fn requested() -> bool {
   option_env!("SUNBIRD_VOLUME_ROUTE_ORIGIN") == Some("1")
      && option_env!("SUNBIRD_VOLUME_OUTBOUND") != Some("1")
      && option_env!("SUNBIRD_VOLUME_INCOMING_NAMES") != Some("1")
      && option_env!("SUNBIRD_VOLUME_BOOST_TEST") != Some("1")
      && std::env::var("SUNBIRD_VOLUME_ROUTE_ORIGIN_ARM").is_ok_and(|value| value == "1")
}

fn outbound_requested() -> bool {
   option_env!("SUNBIRD_VOLUME_OUTBOUND") == Some("1")
      && option_env!("SUNBIRD_VOLUME_ROUTE_ORIGIN") != Some("1")
      && option_env!("SUNBIRD_VOLUME_INCOMING_NAMES") != Some("1")
      && option_env!("SUNBIRD_VOLUME_BOOST_TEST") != Some("1")
      && std::env::var("SUNBIRD_VOLUME_OUTBOUND_ARM").is_ok_and(|value| value == "1")
}

fn file_hash(path: &std::path::Path) -> Option<[u8; 32]> {
   let mut file = File::open(path).ok()?;
   let mut digest = Sha256::new();
   let mut buf = vec![0u8; 64 * 1024];
   loop {
      let n = file.read(&mut buf).ok()?;
      if n == 0 { break; }
      digest.update(&buf[..n]);
   }
   let mut hash = [0u8; 32];
   hash.copy_from_slice(&digest.finalize());
   Some(hash)
}

fn validate(image: &Image<'static>) -> Option<Trace> {
   if image.format != Format::Pe || image.pointer_width != 8 { return None; }
   // SAFETY: null asks Windows for the main executable's loaded module.
   let base = unsafe { GetModuleHandleW(std::ptr::null()) } as usize;
   if base == 0 || image.pdata?.image_base != base { return None; }
   let exe = std::env::current_exe().ok()?.canonicalize().ok()?;
   if std::path::Path::new(&image.path).canonicalize().ok()? != exe { return None; }
   if file_hash(&exe)? != REFERENCE_SHA { return None; }
   let mut executable = Vec::new();
   for seg in image.segments.iter().filter(|seg| seg.executable && !seg.bytes.is_empty()) {
      let end = seg.addr.checked_add(seg.bytes.len())?;
      u32::try_from(seg.addr.checked_sub(base)?).ok()?;
      u32::try_from(end.checked_sub(base)?).ok()?;
      executable.push(seg.addr..end);
   }
   if executable.is_empty() { return None; }
   Some(Trace { base, executable, started: Instant::now(), events: AtomicUsize::new(0) })
}

/// Called only after the existing transport entry is installed.
/// Fingerprint the on-disk main executable once; this is not a full in-memory
/// integrity attestation. Any validation failure disables only this diagnostic.
pub(crate) fn install(image: &Image<'static>) {
   let outbound = outbound_requested();
   if !requested() && !outbound { return; }
   match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| validate(image))) {
      Ok(Some(trace)) => {
         if TRACE.set(trace).is_ok() {
            if outbound {
               log::info!("volume-outbound: READY max_events=4 window_seconds=300");
            } else {
               log::info!("volume-route-origin: READY max_events=4 max_frames=32 window_seconds=300");
            }
         }
      },
      _ if outbound => log::warn!("volume-outbound: disabled (validation or initialization failed)"),
      _ => log::warn!("volume-route-origin: disabled (validation or initialization failed)"),
   }
}

fn matches_route(method: &str, path: Option<&str>) -> bool {
   method.eq_ignore_ascii_case("PATCH")
      && path.and_then(|path| path.split(['?', '#']).next()) == Some(ROUTE)
}

fn reserve(events: &AtomicUsize, elapsed: Duration) -> Option<usize> {
   if elapsed >= WINDOW { return None; }
   events.try_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
      (n < MAX_EVENTS).then_some(n + 1)
   }).ok().map(|n| n + 1)
}

fn rva(base: usize, executable: &[Range<usize>], addr: usize) -> Option<u32> {
   if !executable.iter().any(|range| range.contains(&addr)) { return None; }
   u32::try_from(addr.checked_sub(base)?).ok()
}

fn capture(trace: &Trace, seq: usize) {
   let mut frames = [std::ptr::null_mut::<c_void>(); MAX_FRAMES];
   // SAFETY: frames is a writable array of MAX_FRAMES pointer slots;
   // Windows captures only the current thread. No stack memory is copied or
   // dereferenced by this diagnostic. The optional hash output is not requested.
   let n = usize::from(unsafe {
      RtlCaptureStackBackTrace(0, MAX_FRAMES as u32, frames.as_mut_ptr(), std::ptr::null_mut())
   });
   if n > MAX_FRAMES { return; }
   let offsets = frames[..n].iter()
      .filter_map(|&addr| rva(trace.base, &trace.executable, addr as usize))
      .map(|offset| format!("0x{offset:x}"))
      .collect::<Vec<_>>();
   // Only executable-image RVAs and counts escape the local array.
   // Preserve order; a zero-count capture is an inconclusive observation.
   log::info!("volume-route-origin: seq={seq} captured={n} phoenix_frames={} rvas=[{}]",
      offsets.len(), offsets.join(","));
}

/// Observe only an already existing request's method and normalized path.
/// No headers, body, raw URLs, absolute pointers or account keys logged.
pub(crate) fn record(method: &str, path: Option<&str>) {
   let Some(trace) = TRACE.get() else { return; };
   if !matches_route(method, path) { return; }
   let Some(seq) = reserve(&trace.events, trace.started.elapsed()) else { return; };
   // A Rust panic in this optional diagnostic must not change the normal verdict.
   // This cannot catch native faults in an OS unwinder.
   let _ = std::panic::catch_unwind(|| capture(trace, seq));
}

/// Only called by the outbound compile opt-in, before the normal verdict.
pub(crate) fn record_outbound(method: &str, path: Option<&str>, body: &[u8]) {
   let Some(trace) = TRACE.get() else { return; };
   if !matches_route(method, path) { return; }
   let Some(seq) = reserve(&trace.events, trace.started.elapsed()) else { return; };
   let _ = std::panic::catch_unwind(|| outbound_shape::record(seq, body));
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn exact_route_only() {
      assert!(matches_route("PATCH", Some(ROUTE)));
      assert!(matches_route("patch", Some("/users/@me/settings-proto/1?x=1")));
      for path in ["/users/@me/settings-proto/2", "/users/@me/settings-proto/10",
         "/users/@me/settings-proto/1/", "/prefix/users/@me/settings-proto/1",
         "/users/@me/audio-settings/default/123"] {
         assert!(!matches_route("PATCH", Some(path)));
      }
      assert!(!matches_route("GET", Some(ROUTE)));
      assert!(!matches_route("PATCH", None));
   }

   #[test]
   fn bounded_events_and_window() {
      let events = AtomicUsize::new(0);
      assert_eq!(reserve(&events, WINDOW), None);
      for seq in 1..=MAX_EVENTS {
         assert_eq!(reserve(&events, Duration::ZERO), Some(seq));
      }
      assert_eq!(reserve(&events, Duration::ZERO), None);
      assert_eq!(events.load(Ordering::Relaxed), MAX_EVENTS);
   }

   #[test]
   fn filters_and_normalizes_executable_addresses() {
      let base = 0x100000usize;
      let ranges = [base+0x1000..base+0x2000, base+0x4000..base+0x5000];
      assert_eq!(rva(base, &ranges, base+0x1000), Some(0x1000));
      assert_eq!(rva(base, &ranges, base+0x4fff), Some(0x4fff));
      for addr in [0, base, base+0x2000, base+0x3000, base+0x5000] {
         assert_eq!(rva(base, &ranges, addr), None);
      }
   }
}
