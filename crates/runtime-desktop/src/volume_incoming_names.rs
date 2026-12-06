//! Temporary name-only DispatchObserver coverage census, not a merge hook.
use super::{Trace, WINDOW, reserve, validate};
use phoenix_hook::image::Image;
use std::sync::{
   OnceLock,
   atomic::{AtomicBool, Ordering},
};

static TRACE: OnceLock<Trace> = OnceLock::new();
static CALLBACK_SEEN: AtomicBool = AtomicBool::new(false);
const PROTO: &[u8] = b"USER_SETTINGS_PROTO_UPDATE";
const AUDIO: &[u8] = b"AUDIO_SETTINGS_UPDATE";

fn requested() -> bool {
   option_env!("SUNBIRD_VOLUME_INCOMING_NAMES") == Some("1")
      && option_env!("SUNBIRD_VOLUME_ROUTE_ORIGIN") != Some("1")
      && option_env!("SUNBIRD_VOLUME_OUTBOUND") != Some("1")
      && option_env!("SUNBIRD_VOLUME_BOOST_TEST") != Some("1")
      && std::env::var("SUNBIRD_VOLUME_INCOMING_NAMES_ARM").is_ok_and(|value| value == "1")
}

pub(crate) fn install(image: &Image<'static>) {
   if !requested() {
      return;
   }
   match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| validate(image))) {
      Ok(Some(trace)) => {
         if TRACE.set(trace).is_ok() {
            log::info!("volume-incoming-names: READY max_callbacks=4 window_seconds=300");
         }
      },
      _ => log::warn!("volume-incoming-names: disabled (validation or initialization failed)"),
   }
}

fn eligible_len(len: usize) -> bool {
   len == PROTO.len() || len == AUDIO.len()
}

fn label(name: &[u8]) -> Option<&'static str> {
   if name == PROTO {
      Some("USER_SETTINGS_PROTO_UPDATE")
   } else if name == AUDIO {
      Some("AUDIO_SETTINGS_UPDATE")
   } else {
      None
   }
}

/// Called after original observer lookup. No event payload, store, effects,
/// observer identity, or arbitrary event name is read or logged.
/// # Safety
/// A non-null event pointer describes a live event-name slice of event_len
/// bytes for this call, as supplied to the existing native observer.
pub(crate) unsafe fn record(event: *const u8, event_len: usize) {
   let Some(trace) = TRACE.get() else { return; };
   if event.is_null() || trace.started.elapsed() >= WINDOW {
      return;
   }
   let _ = std::panic::catch_unwind(|| {
      // Fixed heartbeat; no name or payload read for this control.
      if !CALLBACK_SEEN.swap(true, Ordering::Relaxed) {
         log::info!("volume-incoming-names: callback_seen");
      }
      if !eligible_len(event_len) {
         return;
      }
      // SAFETY: forwarded live name slice; length matches one of two constants.
      let name = unsafe { std::slice::from_raw_parts(event, event_len) };
      let Some(kind) = label(name) else { return; };
      let Some(seq) = reserve(&trace.events, trace.started.elapsed()) else { return; };
      log::info!("volume-incoming-names: seq={seq} event={kind}");
   });
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn exact_names_only() {
      assert_eq!(label(PROTO), Some("USER_SETTINGS_PROTO_UPDATE"));
      assert_eq!(label(AUDIO), Some("AUDIO_SETTINGS_UPDATE"));
      for other in [b"".as_slice(), b"READY", b"USER_SETTINGS_PROTO_UPDATE_EXTRA",
         b"user_settings_proto_update", b"AUDIO_SETTINGS_UPDATE\0", b"AUDIO_SETTINGS_UPDATX"] {
         assert_eq!(label(other), None);
      }
   }

   #[test]
   fn only_candidate_lengths() {
      for len in 0..=128 {
         assert_eq!(eligible_len(len), len == PROTO.len() || len == AUDIO.len());
      }
      assert!(!eligible_len(usize::MAX));
   }
}
