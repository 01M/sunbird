//! Build 2383 opt-in shadow experiment. No gain substitution or persistent
//! participant pointers. The dispatcher ABI is inferred from the archived
//! complete caller/callee disassembly; this is not a production hook.
use std::{
   cell::Cell,
   sync::{Mutex, OnceLock},
   time::{Duration, Instant},
};
use phoenix_hook::image::Image;
use serde::Serialize;
use crate::os::{DesktopOs, Os};

type Dispatch = unsafe extern "C-unwind" fn(usize, usize, usize, usize, usize, usize, u32) -> usize;
type Lookup = unsafe extern "C-unwind" fn(usize, u32) -> usize;
static DISPATCH: OnceLock<Dispatch> = OnceLock::new();
static LOOKUP: OnceLock<Lookup> = OnceLock::new();

pub(crate) fn mode() -> bool {
   option_env!("SUNBIRD_VOLUME_SCOPE_SHADOW") == Some("1")
}
fn ready() -> bool {
   DISPATCH.get().is_some() && LOOKUP.get().is_some()
}

fn call_target(image: &Image<'_>, at: usize) -> Option<usize> {
   let bytes = image.read(at, 5)?;
   if bytes[0] != 0xe8 { return None; }
   let displacement = i32::from_le_bytes(bytes[1..5].try_into().ok()?);
   at.checked_add(5)?.checked_add_signed(displacement as isize)
}

// Exact build-specific fail-closed checks, in addition to the existing
// structural participant gain locator. Do not generalize these RVAs.
fn validated_sites(image: &Image<'_>, update: usize, replay: usize, leaf: usize) -> Option<(usize, usize)> {
   let base = Os::image_base(image);
   if base == 0 || update != base.checked_add(0xfae98a3)?
      || replay != base.checked_add(0xfaeaf30)? || leaf != base.checked_add(0xfc827b0)? {
      return None;
   }
   let at = |rva: usize| base + rva;
   let check = |rva, bytes: &[u8]| image.read(at(rva), bytes.len()) == Some(bytes);
   let dispatch = at(0xb5b65e6);
   let lookup = at(0xfae988e);
   if image.function_bounds(dispatch) != Some((at(0xb5accf0), at(0xb5bb03f)))
      || image.function_bounds(lookup) != Some((at(0xfae7210), at(0xfaec07c)))
      || image.function_bounds(at(0xfbfb830)) != Some((at(0xfbfb830), at(0xfbfb975)))
      || call_target(image, dispatch) != Some(at(0xfae7210))
      || call_target(image, lookup) != Some(at(0xfbfb830)) {
      return None;
   }
   // Caller stack arguments: fifth pointer, sixth pointer, seventh u32.
   // Accept the two equivalent register-register MOV encodings.
   if !check(0xb5b65b4, &[0x49,0x8d,0x86,0xb0,0x16,0,0])
      || !check(0xb5b65bb, &[0x8b,0x8d,0xb0,0xec,0,0])
      || !check(0xb5b65c1, &[0x89,0x4c,0x24,0x30])
      || !check(0xb5b65c5, &[0x48,0x8b,0x8d,0xd8,0xec,0,0])
      || !check(0xb5b65cc, &[0x48,0x89,0x4c,0x24,0x28])
      || !check(0xb5b65d1, &[0x48,0x89,0x44,0x24,0x20])
      || !check(0xb5b65d6, &[0x48,0x8d,0x8d,0xd0,0xeb,0,0])
      || !(check(0xb5b65dd, &[0x4c,0x89,0xea]) || check(0xb5b65dd, &[0x49,0x8b,0xd5]))
      || !(check(0xb5b65e0, &[0x49,0x89,0xd8]) || check(0xb5b65e0, &[0x4c,0x8b,0xc3]))
      || !(check(0xb5b65e3, &[0x4d,0x89,0xf1]) || check(0xb5b65e3, &[0x4d,0x8b,0xce]))
      // Callee stack argument reads and return slot.
      || !check(0xfae726b, &[0x44,0x8b,0xad,0x60,0x07,0,0])
      || !check(0xfae7272, &[0x48,0x8b,0xbd,0x58,0x07,0,0])
      || !check(0xfae7289, &[0x4c,0x8b,0xa5,0x50,0x07,0,0])
      || !check(0xfaea82e, &[0x48,0x8b,0x85,0x68,0x06,0,0])
      // Matched lookup takes a u32; the original then loads *RAX + 0x40.
      || !check(0xfbfb852, &[0x89,0x54,0x24,0x2c])
      || !check(0xfae9885, &[0x8b,0x96,0xb8,0xfe,0xff,0xff])
      || !check(0xfae9893, &[0x90,0x48,0x85,0xc0,0x74,0x10,0x48,0x8b,0x08,0x48,0x83,0xc1,0x40])
      || !(check(0xfae98a0, &[0x0f,0x28,0xce]) || check(0xfae98a0, &[0x0f,0x29,0xf1])) {
      return None;
   }
   Some((dispatch, lookup))
}

pub(crate) fn install(image: &Image<'static>, update: usize, replay: usize, leaf: usize) {
   if !mode() { return; }
   let Some((dispatch, lookup)) = validated_sites(image, update, replay, leaf) else {
      return log::warn!("volume scope: ABI evidence differs; shadow not installed");
   };
   // Install the pass-through lookup first. If dispatcher installation fails,
   // it remains a pass-through with no active run. Installation precedes threads.
   let Some(original) = (unsafe { crate::hook_call::<Lookup>(
      image, lookup, lookup_call as *const () as usize, "volume scope lookup"
   ) }) else { return };
   let _ = LOOKUP.set(original);
   let Some(original) = (unsafe { crate::hook_call::<Dispatch>(
      image, dispatch, dispatch_call as *const () as usize, "volume scope dispatch"
   ) }) else { return };
   let _ = DISPATCH.set(original);
   log::info!("volume scope: shadow ready; stock only");
}

#[derive(Clone, Copy, Default, Serialize)]
struct Counts {
   dispatch: u64,
   lookup: u64,
   update: u64,
   matched: u64,
   rejected: u64,
   wrong_lookup: u64,
   wrong_update: u64,
   wrong_return: u64,
   nested: u64,
}
#[derive(Default, Serialize)]
struct Report {
   // Index 0=A, 1=B, 2=other. No raw identifiers or addresses.
   labels: [Counts; 3],
   invalid: u64,
   unbound: u64,
   replay: u64,
   expired: bool,
}
struct Run {
   a: u64,
   b: u64,
   expires: Instant,
   inflight: u64,
   report: Report,
}
static RUN: Mutex<Option<Run>> = Mutex::new(None);

fn canonical_id(bytes: &[u8]) -> Option<u64> {
   if bytes.is_empty() || bytes.len() > 20 || bytes[0] == b'0'
      || !bytes.iter().all(u8::is_ascii_digit) { return None; }
   std::str::from_utf8(bytes).ok()?.parse().ok()
}
pub(crate) fn start(a: &str, b: &str) -> Result<bool, &'static str> {
   if !mode() || !ready() { return Err("shadow hooks unavailable"); }
   let a = canonical_id(a.as_bytes()).ok_or("invalid ID A")?;
   let b = canonical_id(b.as_bytes()).ok_or("invalid ID B")?;
   if a == b { return Err("IDs must differ"); }
   let mut state = RUN.lock().map_err(|_| "shadow state poisoned")?;
   if state.is_some() { return Err("finish or cancel existing shadow run"); }
   *state = Some(Run { a, b, expires: Instant::now()+Duration::from_secs(180),
      inflight: 0, report: Report::default() });
   Ok(true)
}
pub(crate) fn finish() -> Result<String, &'static str> {
   let mut state = RUN.lock().map_err(|_| "shadow state poisoned")?;
   let r = state.as_ref().ok_or("no shadow run")?;
   if r.inflight != 0 { return Err("dispatcher still in flight; retry finish"); }
   let mut r = state.take().ok_or("no shadow run")?;
   r.report.expired |= Instant::now() >= r.expires;
   serde_json::to_string(&r.report).map_err(|_| "serialize shadow report")
}
pub(crate) fn cancel() -> Result<bool, &'static str> {
   let mut state = RUN.lock().map_err(|_| "shadow state poisoned")?;
   if state.as_ref().is_some_and(|r| r.inflight != 0) { return Err("dispatcher still in flight"); }
   *state = None;
   Ok(true)
}
fn read(addr: usize, len: usize) -> Option<Vec<u8>> {
   if !(1..=40).contains(&len) || addr < 0x1_0000
      || addr.checked_add(len)? > 0x8000_0000_0000 { return None; }
   let data = Os::read_memory(addr, len)?;
   (data.len() == len).then_some(data)
}
fn word(bytes: &[u8], offset: usize) -> Option<usize> {
   Some(usize::from_le_bytes(bytes.get(offset..offset+8)?.try_into().ok()?))
}
fn decode(record: usize) -> Option<(u64, f32)> {
   let data = read(record, 40)?;
   if word(&data, 0)? != 11 { return None; }
   let cap = word(&data, 8)?;
   let ptr = word(&data, 16)?;
   let len = word(&data, 24)?;
   if !(1..=20).contains(&len) || cap < len { return None; }
   let id = canonical_id(&read(ptr, len)?)?;
   let gain = f32::from_le_bytes(data.get(32..36)?.try_into().ok()?);
   (gain.is_finite() && (0.0..=2.0).contains(&gain)).then_some((id, gain))
}

#[derive(Clone, Copy)]
struct Frame {
   label: usize,
   gain_bits: u32,
   lookup: u64,
   update: u64,
   object: Option<usize>,
   wrong_lookup: bool,
   wrong_update: bool,
   nested: bool,
}
impl Frame {
   fn new(label: usize, gain: f32) -> Self {
      Self { label, gain_bits: gain.to_bits(), lookup: 0, update: 0,
         object: None, wrong_lookup: false, wrong_update: false, nested: false }
   }
   fn lookup_result(&mut self, object: Option<usize>) {
      self.lookup = self.lookup.saturating_add(1);
      self.wrong_lookup |= self.lookup != 1 || object.is_none();
      self.object = object;
   }
   fn update_call(&mut self, object: usize, gain: f32) {
      self.update = self.update.saturating_add(1);
      self.wrong_update |= self.update != 1 || self.lookup != 1
         || self.object != Some(object) || object == 0 || gain.to_bits() != self.gain_bits;
   }
   fn matches(self, returned: bool) -> bool {
      returned && !self.nested && !self.wrong_lookup && !self.wrong_update
         && self.lookup == 1 && self.update == 1 && self.object.is_some()
   }
}

fn begin(record: usize) -> Option<Frame> {
   let mut state = RUN.lock().ok()?;
   let r = state.as_mut()?;
   if Instant::now() >= r.expires { r.report.expired = true; return None; }
   let Some(tag) = read(record, 8).and_then(|b| word(&b, 0)) else {
      r.report.invalid = r.report.invalid.saturating_add(1);
      return None;
   };
   if tag != 11 { return None; }
   let Some((id, gain)) = decode(record) else {
      r.report.invalid = r.report.invalid.saturating_add(1);
      return None;
   };
   let label = if id == r.a { 0 } else if id == r.b { 1 } else { 2 };
   r.inflight = r.inflight.saturating_add(1);
   r.report.labels[label].dispatch = r.report.labels[label].dispatch.saturating_add(1);
   Some(Frame::new(label, gain))
}
fn complete(f: Frame, returned: bool) {
   let Ok(mut state) = RUN.lock() else { return };
   let Some(r) = state.as_mut() else { return };
   r.inflight = r.inflight.saturating_sub(1);
   r.report.expired |= Instant::now() >= r.expires;
   let c = &mut r.report.labels[f.label];
   c.lookup = c.lookup.saturating_add(f.lookup);
   c.update = c.update.saturating_add(f.update);
   if f.matches(returned) { c.matched = c.matched.saturating_add(1); }
   else { c.rejected = c.rejected.saturating_add(1); }
   c.wrong_lookup = c.wrong_lookup.saturating_add(u64::from(f.wrong_lookup));
   c.wrong_update = c.wrong_update.saturating_add(u64::from(f.wrong_update));
   c.wrong_return = c.wrong_return.saturating_add(u64::from(!returned));
   c.nested = c.nested.saturating_add(u64::from(f.nested));
}

#[derive(Clone, Copy)]
struct Scope {
   depth: u32,
   frame: Option<Frame>,
}
thread_local! {
   static SCOPE: Cell<Scope> = const { Cell::new(Scope { depth: 0, frame: None }) };
}
fn enter_scope(mut previous: Scope, frame: Option<Frame>) -> (Scope, Scope) {
   let next = if previous.depth == 0 { frame } else {
      if let Some(ref mut f) = previous.frame { f.nested = true; }
      None
   };
   (previous, Scope { depth: previous.depth.saturating_add(1), frame: next })
}
struct Guard(Option<Scope>);
impl Guard {
   fn enter(record: usize) -> Self {
      Self(SCOPE.try_with(|cell| {
         let previous = cell.get();
         let frame = if previous.depth == 0 { begin(record) } else { None };
         let (previous, next) = enter_scope(previous, frame);
         cell.set(next);
         previous
      }).ok())
   }
   fn close(&mut self, returned: bool) {
      let Some(previous) = self.0.take() else { return };
      if let Ok(Some(f)) = SCOPE.try_with(|cell| cell.replace(previous).frame) {
         complete(f, returned);
      }
   }
}
impl Drop for Guard {
   fn drop(&mut self) { self.close(false); }
}

extern "C-unwind" fn dispatch_call(out: usize, connection: usize, record: usize,
   a4: usize, a5: usize, a6: usize, a7: u32) -> usize {
   let mut guard = Guard::enter(record);
   // All seven arguments and the returned result pointer are forwarded.
   let result = unsafe { DISPATCH.wait()(out, connection, record, a4, a5, a6, a7) };
   guard.close(out != 0 && result == out);
   result
}

extern "C-unwind" fn lookup_call(context: usize, handle: u32) -> usize {
   let result = unsafe { LOOKUP.wait()(context, handle) };
   let _ = SCOPE.try_with(|cell| {
      let mut scope = cell.get();
      if let Some(ref mut f) = scope.frame {
         // Match the exact subsequent native load and addition. No object
         // dereference here beyond reading the live returned pointer slot.
         let object = read(result, 8).and_then(|b| word(&b, 0))
            .filter(|&p| p >= 0x1_0000)
            .and_then(|p| p.checked_add(0x40))
            .filter(|&p| p < 0x8000_0000_0000);
         f.lookup_result(object);
         cell.set(scope);
      }
   });
   result
}
pub(crate) fn observe_update(object: usize, gain: f32) {
   if !ready() { return; }
   let bound = SCOPE.try_with(|cell| {
      let mut scope = cell.get();
      let Some(ref mut f) = scope.frame else { return false };
      f.update_call(object, gain);
      cell.set(scope);
      true
   }).unwrap_or(false);
   if !bound {
      if let Ok(mut state) = RUN.lock() {
         if let Some(r) = state.as_mut() { r.report.unbound = r.report.unbound.saturating_add(1); }
      }
   }
}
pub(crate) fn observe_replay() {
   if !ready() { return; }
   if let Ok(mut state) = RUN.lock() {
      if let Some(r) = state.as_mut() { r.report.replay = r.report.replay.saturating_add(1); }
   }
}

#[cfg(test)]
mod volume_scope_tests {
   use super::*;
   #[test]
   fn exact_match() {
      let mut f = Frame::new(0, 1.25);
      f.lookup_result(Some(0x10040));
      f.update_call(0x10040, 1.25);
      assert!(f.matches(true));
      assert!(!f.matches(false));
   }
   #[test]
   fn wrong_object_or_gain_rejected() {
      for (object, gain) in [(0x20040,1.25),(0x10040,1.0),(0x10040,f32::NAN)] {
         let mut f = Frame::new(1,1.25);
         f.lookup_result(Some(0x10040));
         f.update_call(object,gain);
         assert!(!f.matches(true));
      }
   }
   #[test]
   fn missing_null_and_duplicate_rejected() {
      let mut f = Frame::new(0,1.0);
      assert!(!f.matches(true));
      f.lookup_result(None);
      f.update_call(0,1.0);
      assert!(!f.matches(true));
      let mut f = Frame::new(0,1.0);
      f.lookup_result(Some(0x10040));
      f.lookup_result(Some(0x10040));
      f.update_call(0x10040,1.0);
      assert!(!f.matches(true));
      let mut f = Frame::new(0,1.0);
      f.lookup_result(Some(0x10040));
      f.update_call(0x10040,1.0);
      f.update_call(0x10040,1.0);
      assert!(!f.matches(true));
   }
   #[test]
   fn update_before_lookup_rejected() {
      let mut f = Frame::new(0,1.0);
      f.update_call(0x10040,1.0);
      f.lookup_result(Some(0x10040));
      assert!(!f.matches(true));
   }
   #[test]
   fn nested_scope_cannot_reuse_outer_frame() {
      let root = Scope { depth: 0, frame: None };
      let (_, outer) = enter_scope(root,Some(Frame::new(0,1.0)));
      let (saved, inner) = enter_scope(outer,Some(Frame::new(1,1.0)));
      assert_eq!(inner.depth,2);
      assert!(inner.frame.is_none());
      assert!(saved.frame.unwrap().nested);
      let (_, deeper) = enter_scope(inner,Some(Frame::new(1,1.0)));
      assert!(deeper.frame.is_none());
   }
   #[test]
   fn canonical_ids() {
      assert_eq!(canonical_id(b"18446744073709551615"),Some(u64::MAX));
      for bad in ["","0","01","-1","1.0","18446744073709551616"] {
         assert!(canonical_id(bad.as_bytes()).is_none());
      }
   }
}
