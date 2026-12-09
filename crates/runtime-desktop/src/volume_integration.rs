//! Opt-in, local, single-participant integration trial for the archived 2498
//! voice path. Not the released plugin. No extended native state writes.

use std::{
   cell::Cell,
   collections::VecDeque,
   sync::{Mutex, OnceLock, atomic::{AtomicBool, AtomicU32, Ordering}},
   time::{Duration, Instant},
};
use phoenix_hook::image::Image;
use phoenix_sigs::locate::volume_boost as locate;
use crate::os::{DesktopOs, Os};

#[path = "../../../plugins/volume-booster/src/volume.rs"]
mod policy;
use policy::{NativeSelection, EXTENDED_MAX, STOCK_MAX};

const WINDOW: Duration = Duration::from_secs(120);
const EVENT_WINDOW: Duration = Duration::from_secs(3);

type Inverse = unsafe extern "C" fn(f32) -> f32;
type Slider = unsafe extern "C" fn(*mut u8, f32, f32, f32) -> *mut u8;
type Forward = unsafe extern "C" fn(f32) -> f32;
type Dispatch = unsafe extern "C-unwind" fn(usize, usize, usize, usize, usize, usize, u32);
type Lookup = unsafe extern "C-unwind" fn(usize, u32) -> usize;
type Gain = unsafe extern "C" fn(*mut u8, f32);

static INVERSE: OnceLock<Inverse> = OnceLock::new();
static SLIDER: OnceLock<Slider> = OnceLock::new();
static FORWARD: OnceLock<Forward> = OnceLock::new();
static DISPATCH: OnceLock<Dispatch> = OnceLock::new();
static LOOKUP: OnceLock<Lookup> = OnceLock::new();
static UPDATE: OnceLock<Gain> = OnceLock::new();
static READY: AtomicBool = AtomicBool::new(false);
static EVER_EXTENDED: AtomicBool = AtomicBool::new(false);
static INVERSE_CALLS: AtomicU32 = AtomicU32::new(0);
static SLIDER_CALLS: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
struct Pending {
   participant: u64,
   selection: NativeSelection,
   at: Instant,
}
impl Pending {
   fn matches(self, participant: u64, gain: f32, now: Instant) -> bool {
      self.participant == participant && now.saturating_duration_since(self.at) <= EVENT_WINDOW
         && gain.is_finite() && gain > 0.0
         && (gain - self.selection.stock_raw() / 100.0).abs() <= 0.00005
   }
}

struct Trial {
   target: u64,
   expires: Instant,
   slider_calls: u32,
   target_menu_calls: u32,
   forward_calls: u32,
   active: bool,
   failed: bool,
   pending: Option<Pending>,
   applied: Option<NativeSelection>,
   restore_required: bool,
   last_stock: Option<f32>,
   stock_proofs: u8,
   matched: u32,
   boosts: u32,
   trace: VecDeque<String>,
}
impl Trial {
   fn new(target: u64, now: Instant) -> Self {
      Self {
         target, expires: now + WINDOW, active: false,
         slider_calls: 0, target_menu_calls: 0, forward_calls: 0,
         failed: false, pending: None, applied: None, restore_required: false,
         last_stock: None, stock_proofs: 0, matched: 0, boosts: 0,
         trace: VecDeque::new(),
      }
   }
   fn live(&self, now: Instant) -> bool {
      !self.failed && now < self.expires
   }
   fn enable(&mut self, now: Instant, range_installed: bool) -> bool {
      if self.live(now) && range_installed && self.target_menu_calls > 0
         && self.stock_proofs >= 2 && !self.restore_required {
         self.active = true;
         self.pending = None;
         self.expires = now + WINDOW;
         true
      } else {
         false
      }
   }
   fn stop(&mut self) {
      self.active = false;
      self.pending = None;
   }
   fn take_selection(&mut self, participant: u64, gain: f32, now: Instant) -> Option<NativeSelection> {
      let pending = self.pending.filter(|pending| pending.matches(participant, gain, now))?;
      self.pending = None;
      Some(pending.selection)
   }
   fn record(&mut self, event: String) {
      if self.trace.len() == 24 {
         self.trace.pop_front();
      }
      self.trace.push_back(event);
   }
   fn status(&self) -> String {
      format!(
         "stock_proofs={}; range_installed={}; target_menu_calls={}; slider_calls={}; forward_calls={}; total_inverse_calls={}; total_slider_calls={}; enabled={}; matched={}; boosts={}; restore_required={}; expired={}; failed={}",
         self.stock_proofs, EVER_EXTENDED.load(Ordering::Acquire), self.target_menu_calls, self.slider_calls,
         self.forward_calls, INVERSE_CALLS.load(Ordering::Relaxed),
         SLIDER_CALLS.load(Ordering::Relaxed), self.active && self.live(Instant::now()),
         self.matched, self.boosts, self.restore_required, Instant::now() >= self.expires,
         self.failed
      )
   }
}
static TRIAL: Mutex<Option<Trial>> = Mutex::new(None);

pub fn control(action: String, participant: Option<String>) -> String {
   if !READY.load(Ordering::Acquire) {
      return "unavailable: test build or archived call sites not ready".to_owned();
   }
   if crate::safe_mode::reason().is_some() {
      return "unavailable: Safe Mode".to_owned();
   }
   let Ok(mut state) = TRIAL.lock() else { return "unavailable: trial state poisoned".to_owned() };
   match action.as_str() {
      "start" => {
         if state.as_ref().is_some_and(|s| s.restore_required) {
            return "restore ordinary volume for the previous participant first".to_owned();
         }
         let Some(target) = participant.as_deref().and_then(|s| s.parse::<u64>().ok()).filter(|&id| id != 0) else {
            return "start requires the selected test participant ID as a string".to_owned();
         };
         *state = Some(Trial::new(target, Instant::now()));
         "stock-only validation started".to_owned()
      },
      "enable" => {
         let Some(s) = state.as_mut() else { return "start stock validation first".to_owned() };
         if s.enable(Instant::now(), EVER_EXTENDED.load(Ordering::Acquire)) {
            "extended gain trial enabled".to_owned()
         } else {
            format!("not enabled: {}", s.status())
         }
      },
      "stop" => {
         let Some(s) = state.as_mut() else { return "inactive".to_owned() };
         s.stop();
         format!("stopped; restore via a nonzero stock slider value; {}", s.status())
      },
      "status" => state.as_ref().map_or_else(|| "ready; no trial".to_owned(), Trial::status),
      "trace" => state.as_ref().map_or_else(|| "ready; no trial".to_owned(), |s| {
         s.trace.iter().map(String::as_str).collect::<Vec<_>>().join("\n")
      }),
      _ => "use start, enable, status, trace or stop".to_owned(),
   }
}

thread_local! {
   static MENU_USER: Cell<Option<u64>> = const { Cell::new(None) };
}

/// Only the existing native user-menu builder supplies its target.
pub fn with_menu_user<T>(id: Option<u64>, f: impl FnOnce() -> T) -> T {
   struct Reset(Option<u64>);
   impl Drop for Reset {
      fn drop(&mut self) { MENU_USER.set(self.0); }
   }
   let _reset = Reset(MENU_USER.replace(id));
   if READY.load(Ordering::Acquire)
      && let Ok(mut state) = TRIAL.lock()
      && let Some(s) = state.as_mut()
      && id == Some(s.target)
      && s.live(Instant::now())
   {
      s.target_menu_calls = s.target_menu_calls.saturating_add(1);
   }
   f()
}

pub fn install(image: &Image<'static>) {
   if option_env!("SUNBIRD_VOLUME_INTEGRATION_TEST") != Some("1") { return; }
   if crate::discord_version::installed().as_deref() != Some("0.1.0.2498") {
      return log::warn!("volume integration: requires Discord 0.1.0.2498");
   }
   let Ok(ui) = locate::locate(image) else {
      return log::warn!("volume integration: archived UI locator unavailable");
   };
   let Ok(forward) = locate::locate_forward_capture_2498(image, ui) else {
      return log::warn!("volume integration: archived forward participant capture unavailable");
   };
   let Ok(scope) = locate::locate_scope_evidence_2498(image) else {
      return log::warn!("volume integration: archived 2498 scope locator unavailable");
   };
   // All-or-none activation: an incomplete installation remains pass-through.
   // SAFETY: the archived call-site locator validates the original ABI.
   let Some(orig) = (unsafe { crate::hook_call::<Lookup>(image, scope.lookup, lookup as *const () as usize, "volume trial lookup") }) else { return };
   let _ = LOOKUP.set(orig);
   // SAFETY: the archived locator validates the scalar-update call.
   let Some(orig) = (unsafe { crate::hook_call::<Gain>(image, scope.update, update as *const () as usize, "volume trial gain") }) else { return };
   let _ = UPDATE.set(orig);
   // SAFETY: forward all seven arguments to the archived 2498 dispatcher.
   let Some(orig) = (unsafe { crate::hook_call::<Dispatch>(image, scope.dispatcher_call, dispatch as *const () as usize, "volume trial dispatch") }) else { return };
   let _ = DISPATCH.set(orig);
   // SAFETY: the archived wrapper takes and returns one f32.
   let Some(orig) = (unsafe { crate::hook_call::<Inverse>(image, ui.inverse_call, inverse as *const () as usize, "volume trial inverse") }) else { return };
   let _ = INVERSE.set(orig);
   // SAFETY: the validated caller keeps the live capture in RDI. The wrapper
   // takes one f32, so RDX is available for the detour's second argument.
   let Some(orig): Option<Forward> = (unsafe {
      crate::typed(
         image.hook_call(forward, &[0x48, 0x89, 0xfa], forward_value as *const () as usize),
         "volume trial forward",
      )
   }) else { return };
   let _ = FORWARD.set(orig);
   // SAFETY: forward the validated constructor's unchanged ABI.
   let Some(orig) = (unsafe { crate::hook_call::<Slider>(image, ui.slider_call, slider as *const () as usize, "volume trial slider") }) else { return };
   let _ = SLIDER.set(orig);
   READY.store(true, Ordering::Release);
   log::info!("volume integration: all sites ready; inactive");
}

extern "C" fn inverse(raw: f32) -> f32 {
   INVERSE_CALLS.fetch_add(1, Ordering::Relaxed);
   // SAFETY: forward to the original conversion.
   let stock = unsafe { INVERSE.wait()(raw) };
   if !READY.load(Ordering::Acquire) || (stock - STOCK_MAX).abs() > 0.1 { return stock; }
   let Ok(state) = TRIAL.lock() else { return stock };
   let Some(s) = state.as_ref() else { return stock };
   if s.active && s.live(Instant::now()) && MENU_USER.get() == Some(s.target) {
      if let Some(volume) = s.applied.and_then(NativeSelection::extended) {
         return volume.percent();
      }
   }
   stock
}

extern "C" fn slider(out: *mut u8, min: f32, max: f32, value: f32) -> *mut u8 {
   SLIDER_CALLS.fetch_add(1, Ordering::Relaxed);
   let mut ceiling = max;
   if READY.load(Ordering::Acquire) {
      // The control may be constructed before a participant menu or trial exists.
      if min == 0.0 && max == STOCK_MAX && crate::safe_mode::reason().is_none() {
         EVER_EXTENDED.store(true, Ordering::Release);
         ceiling = EXTENDED_MAX;
      }
      if let Ok(mut state) = TRIAL.lock() {
         if let Some(s) = state.as_mut() {
            if s.live(Instant::now()) {
               s.slider_calls = s.slider_calls.saturating_add(1);
               let target_menu = MENU_USER.get() == Some(s.target);
               s.record(format!("slider: min={min:.1} max={max:.1} installed_max={ceiling:.1} value={value:.1} target_menu={target_menu}"));
            }
         }
      }
   }
   // SAFETY: forward the original native constructor arguments.
   unsafe { SLIDER.wait()(out, min, ceiling, value) }
}

extern "C" fn forward_value(value: f32, capture: usize) -> f32 {
   // SAFETY: forward the original UI coordinate to the native conversion.
   let raw = unsafe { FORWARD.wait()(value) };
   if !READY.load(Ordering::Acquire) { return raw; }
   let selection = NativeSelection::from_ui_raw(raw);
   let now = Instant::now();
   if let Ok(mut state) = TRIAL.lock() {
      if let Some(s) = state.as_mut() {
         if s.live(now) && voice_participant(capture) == Some(s.target) {
            s.forward_calls = s.forward_calls.saturating_add(1);
            s.record(format!("forward: slider={value:.1}% native_raw={raw:.4}"));
            s.pending = selection
               .filter(|v| v.extended().is_none() || s.active)
               .map(|selection| Pending { participant: s.target, selection, at: now });
         }
      }
   }
   // A still-open extended menu cannot send extended values down this path,
   // even after the operator stops the trial.
   if EVER_EXTENDED.load(Ordering::Acquire) {
      if let Some(selection) = selection {
         return selection.stock_raw();
      }
      if raw.is_finite() && raw > policy::STOCK_UI_RAW {
         return policy::STOCK_UI_RAW;
      }
   }
   raw
}

// Scope identity and scalar validation follow the archived 2498 observer.
// Only the live record and lookup result of the same dispatch are used.
fn read(addr: usize, len: usize) -> Option<Vec<u8>> {
   if !(1..=40).contains(&len) || addr < 0x1_0000
      || addr.checked_add(len)? > 0x8000_0000_0000 { return None; }
   let bytes = Os::read_memory(addr, len)?;
   (bytes.len() == len).then_some(bytes)
}
fn word(bytes: &[u8], offset: usize) -> Option<usize> {
   Some(usize::from_le_bytes(bytes.get(offset..offset + 8)?.try_into().ok()?))
}
fn voice_participant(capture: usize) -> Option<u64> {
   let fields = read(capture.checked_add(0x38)?, 9)?;
   if fields[8] != 0 { return None; }
   word(&fields, 0).map(|id| id as u64)
}
fn decode(record: usize) -> Option<(u64, f32)> {
   let data = read(record, 40)?;
   if word(&data, 0)? != 11 { return None; }
   let gain = f32::from_le_bytes(data.get(32..36)?.try_into().ok()?);
   if !(0.0..=2.0).contains(&gain) { return None; }
   let cap = word(&data, 8)?;
   let ptr = word(&data, 16)?;
   let len = word(&data, 24)?;
   if !(1..=20).contains(&len) || cap < len { return None; }
   let id_bytes = read(ptr, len)?;
   let text = std::str::from_utf8(&id_bytes).ok()?;
   let id = text.parse::<u64>().ok()?;
   if id == 0 || id.to_string() != text { return None; }
   Some((id, gain))
}

#[derive(Clone, Copy)]
struct Frame {
   id: u64,
   expected: f32,
   object: Option<usize>,
   lookups: u8,
   updates: u8,
   invalid: bool,
   sent: Option<f32>,
   selection: Option<NativeSelection>,
}
impl Frame {
   fn valid(self) -> bool {
      !self.invalid && self.lookups == 1 && self.updates == 1 && self.object.is_some()
   }
}

#[derive(Clone, Copy)]
struct Scope {
   depth: u32,
   frame: Option<Frame>,
}
thread_local! {
   static SCOPE: Cell<Scope> = const { Cell::new(Scope { depth: 0, frame: None }) };
}
fn begin(record: usize) -> Option<Frame> {
   if !READY.load(Ordering::Acquire) { return None; }
   let target = {
      let state = TRIAL.lock().ok()?;
      let s = state.as_ref()?;
      if !s.live(Instant::now()) && !s.restore_required { return None; }
      s.target
   };
   let (id, gain) = decode(record)?;
   if id != target { return None; }
   Some(Frame {
      id, expected: gain, object: None, lookups: 0, updates: 0,
      invalid: false, sent: None, selection: None,
   })
}

struct ScopeGuard(Option<Scope>);
impl ScopeGuard {
   fn enter(record: usize) -> Self {
      Self(SCOPE.try_with(|cell| {
         let mut previous = cell.get();
         let frame = if previous.depth == 0 { begin(record) } else {
            if let Some(ref mut f) = previous.frame { f.invalid = true; }
            None
         };
         cell.set(Scope { depth: previous.depth.saturating_add(1), frame });
         previous
      }).ok())
   }
   fn close(&mut self, returned: bool) {
      let Some(previous) = self.0.take() else { return; };
      let Ok(Some(f)) = SCOPE.try_with(|cell| cell.replace(previous).frame) else { return; };
      let Ok(mut state) = TRIAL.lock() else { return; };
      let Some(s) = state.as_mut() else { return; };
      if s.target != f.id { return; }
      if !returned || !f.valid() {
         s.failed = true;
         s.stop();
         return;
      }
      let Some(sent) = f.sent else { return; };
      s.matched = s.matched.saturating_add(1);
      let selection_matched = f.selection.is_some();
      s.record(format!(
         "gain: stock={:.4} sent={sent:.4} selection_matched={selection_matched}",
         f.expected
      ));
      if sent.to_bits() != f.expected.to_bits() {
         s.boosts = s.boosts.saturating_add(1);
         s.applied = f.selection;
      } else if sent > 0.0 {
         s.restore_required = false;
         s.applied = None;
         if !s.active {
            if let Some(selection) = f.selection {
               let raw = selection.stock_raw();
               if selection.extended().is_none() && raw > 0.0 && raw < 190.0
                  && s.last_stock.is_none_or(|old| (old - raw).abs() > 1.0) {
                  s.stock_proofs = s.stock_proofs.saturating_add(1);
                  s.last_stock = Some(raw);
               }
            }
         }
      }
   }
}
impl Drop for ScopeGuard {
   fn drop(&mut self) { self.close(false); }
}

extern "C-unwind" fn dispatch(out: usize, connection: usize, record: usize,
   a4: usize, a5: usize, a6: usize, a7: u32) {
   let mut guard = ScopeGuard::enter(record);
   // SAFETY: forward all seven validated arguments to the original call.
   unsafe { DISPATCH.wait()(out, connection, record, a4, a5, a6, a7) };
   let tracked = SCOPE.try_with(|cell| cell.get().frame.is_some()).unwrap_or(false);
   let returned = tracked && read(out, 4).is_some_and(|b| b.as_slice() == 2u32.to_le_bytes());
   guard.close(returned);
}

extern "C-unwind" fn lookup(context: usize, handle: u32) -> usize {
   // SAFETY: forward the original lookup and use its live return slot.
   let result = unsafe { LOOKUP.wait()(context, handle) };
   let _ = SCOPE.try_with(|cell| {
      let mut scope = cell.get();
      let Some(ref mut f) = scope.frame else { return; };
      f.lookups = f.lookups.saturating_add(1);
      f.object = read(result, 8).and_then(|b| word(&b, 0))
         .filter(|&p| p >= 0x1_0000)
         .and_then(|p| p.checked_add(0x40))
         .filter(|&p| p < 0x8000_0000_0000);
      f.invalid |= f.lookups != 1 || f.object.is_none();
      cell.set(scope);
   });
   result
}

fn proposed_gain(object: usize, gain: f32) -> f32 {
   SCOPE.try_with(|cell| {
      let mut scope = cell.get();
      let Some(ref mut f) = scope.frame else { return gain; };
      f.updates = f.updates.saturating_add(1);
      f.invalid |= f.updates != 1 || f.lookups != 1 || object == 0
         || f.object != Some(object) || f.expected.to_bits() != gain.to_bits();
      let mut sent = gain;
      if f.valid() {
         if let Ok(mut state) = TRIAL.lock() {
            if let Some(s) = state.as_mut().filter(|s| s.target == f.id) {
               let now = Instant::now();
               if s.live(now) {
                  if let Some(selection) = s.take_selection(f.id, gain, now) {
                     f.selection = Some(selection);
                     if s.active {
                        if let Some(boosted) = selection.boosted_gain(gain, false) {
                           // Mark before application; stopping is not restoration.
                           s.restore_required = true;
                           sent = boosted;
                        }
                     }
                  }
               }
            }
         }
      }
      f.sent = Some(sent);
      cell.set(scope);
      sent
   }).unwrap_or(gain)
}

extern "C" fn update(object: *mut u8, gain: f32) {
   let sent = proposed_gain(object as usize, gain);
   // SAFETY: use only the original setter's current live object.
   unsafe { UPDATE.wait()(object, sent) };
}

#[cfg(test)]
mod tests {
   use super::*;
   #[test]
   fn activation_requires_two_stock_observations() {
      let now = Instant::now();
      let mut trial = Trial::new(1, now);
      assert!(!trial.enable(now, true));
      trial.target_menu_calls = 1;
      trial.stock_proofs = 1;
      assert!(!trial.enable(now, true));
      trial.stock_proofs = 2;
      assert!(!trial.enable(now, false));
      assert!(trial.enable(now, true));
      trial.stop();
      assert!(!trial.active);
      trial.restore_required = true;
      assert!(!trial.enable(now, true));
   }
   #[test]
   fn pending_selection_matches_only_fresh_stock_endpoint() {
      let now = Instant::now();
      let p = Pending { participant: 1, selection: NativeSelection::from_ui_raw(794.3282).unwrap(), at: now };
      assert!(p.matches(1, 1.9952623, now));
      assert!(!p.matches(1, 0.0, now));
      assert!(!p.matches(1, 0.5, now));
      assert!(!p.matches(1, 1.9952623, now + EVENT_WINDOW + Duration::from_millis(1)));
      let mut trial = Trial::new(1, now);
      trial.pending = Some(p);
      assert_eq!(trial.take_selection(2, 1.9952623, now), None);
      assert_eq!(trial.take_selection(1, 0.5, now), None);
      assert_eq!(trial.take_selection(1, 1.9952623, now), Some(p.selection));
      assert_eq!(trial.take_selection(1, 1.9952623, now), None);
   }
}
