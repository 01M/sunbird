//! Build 2383 opt-in scoped experiment. Shadow stays stock-only; the
//! separately compiled active mode has bounded manual restoration. No persistent participant pointers. The dispatcher ABI is inferred from the archived
//! complete caller/callee disassembly; this is not a production hook.
use std::{
   cell::Cell,
   sync::{Mutex, OnceLock},
   time::{Duration, Instant},
};
use phoenix_hook::image::Image;
use phoenix_sigs::locate::volume_boost::{locate_scope_evidence_2498, ScopeEvidence2498};
use serde::Serialize;
use crate::os::{DesktopOs, Os};

type Dispatch = unsafe extern "C-unwind" fn(usize, usize, usize, usize, usize, usize, u32) -> usize;
// The verified 2498 call site consumes the output structure, not RAX.
type Dispatch2498 = unsafe extern "C-unwind" fn(usize, usize, usize, usize, usize, usize, u32);
static DISPATCH_2498: OnceLock<Dispatch2498> = OnceLock::new();
type Lookup = unsafe extern "C-unwind" fn(usize, u32) -> usize;
static DISPATCH: OnceLock<Dispatch> = OnceLock::new();
static LOOKUP: OnceLock<Lookup> = OnceLock::new();
static REPLAY_LOOKUP: OnceLock<Lookup> = OnceLock::new();

pub(crate) fn shadow_2498_mode() -> bool {
   option_env!("SUNBIRD_VOLUME_SCOPE_2498_SHADOW") == Some("1")
}
fn active_2498_requested() -> bool {
   option_env!("SUNBIRD_VOLUME_SCOPE_2498_ACTIVE") == Some("1")
}
pub(crate) fn lifecycle_mode() -> bool {
   option_env!("SUNBIRD_VOLUME_SCOPE_LIFECYCLE") == Some("1")
}

pub(crate) fn mode() -> bool {
   option_env!("SUNBIRD_VOLUME_SCOPE_SHADOW") == Some("1")
      || option_env!("SUNBIRD_VOLUME_SCOPE_ACTIVE") == Some("1")
      || lifecycle_mode() || shadow_2498_mode() || active_2498_requested()
}
// Require explicit matching build opt-in; accidental combinations are
// rejected, not silently redirected to a different experiment.
fn active_flags(shadow: bool, active: bool, lifecycle: bool, family2498: bool, active2498: bool) -> bool {
   shadow && active && !lifecycle && (family2498 == active2498)
}
pub(crate) fn active_mode() -> bool {
   active_flags(option_env!("SUNBIRD_VOLUME_SCOPE_SHADOW") == Some("1"),
      option_env!("SUNBIRD_VOLUME_SCOPE_ACTIVE") == Some("1"),
      lifecycle_mode(), shadow_2498_mode(), active_2498_requested())
}
pub(crate) fn active_2498_mode() -> bool {
   shadow_2498_mode() && active_mode()
}
fn ready() -> bool {
   let dispatch_ready = if shadow_2498_mode() { DISPATCH_2498.get().is_some() }
      else { DISPATCH.get().is_some() };
   dispatch_ready && LOOKUP.get().is_some()
      && (!lifecycle_mode() || REPLAY_LOOKUP.get().is_some())
}
pub(crate) fn shadow_2498_ready() -> bool {
   shadow_2498_mode() && ready()
}
pub(crate) fn lifecycle_ready() -> bool {
   lifecycle_mode() && ready()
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

// Tag 9 is a candidate participant initialization/reapply branch, not yet
// a verified runtime semantic. Check its table entry and exact dataflow at
// the second lookup before installing an additional stock-only call hook.
fn validated_replay_lookup(image: &Image<'_>) -> Option<usize> {
   let base = Os::image_base(image);
   let at = |rva: usize| base.checked_add(rva);
   let check = |rva, bytes: &[u8]| at(rva).and_then(|p| image.read(p, bytes.len())) == Some(bytes);
   let table = at(0x1705c378)?;
   let entry = image.read(table.checked_add(5 * 4)?,4)?;
   let delta = i32::from_le_bytes(entry.try_into().ok()?);
   if table.checked_add_signed(delta as isize) != at(0xfae882a) { return None; }
   // The dispatcher indexes the table with tag-4; tag 9 selects index 5.
   // First 64 payload bytes are copied into four stack vectors.
   if !check(0xfae7279, &[0x49,0x8b,0x00,0x48,0x83,0xe8,0x04])
      || !check(0xfae882a, &[0x41,0x0f,0x10,0x40,0x08,0x41,0x0f,0x10,0x48,0x18])
      || !check(0xfae8834, &[0xf3,0x41,0x0f,0x6f,0x50,0x28,0xf3,0x41,0x0f,0x6f,0x58,0x38])
      || !check(0xfaeaf1d, &[0x48,0x8b,0x0b])
      || !check(0xfaeaf2c, &[0x48,0x83,0xc1,0x40])
      || !check(0xfaeaf15, &[0xf3,0x0f,0x5f,0x85,0x84,0x02,0,0])
      || !check(0xfaeaefb, &[0x8b,0x97,0xa8,0,0,0]) {
      return None;
   }
   let site = at(0xfaeaf04)?;
   if image.function_bounds(site) != Some((at(0xfae7210)?,at(0xfaec07c)?))
      || call_target(image,site) != at(0xfbfb830) { return None; }
   Some(site)
}

// All structural checks run BEFORE any CALL instructions are redirected.
// Keep an exact reference-build allowlist during shadow.
pub(crate) fn evidence_2498(image: &Image<'_>) -> Option<ScopeEvidence2498> {
   if !shadow_2498_mode() || option_env!("SUNBIRD_VOLUME_SCOPE_SHADOW") != Some("1")
      || lifecycle_mode()
      || (option_env!("SUNBIRD_VOLUME_SCOPE_ACTIVE") == Some("1")) != active_2498_requested() {
      log::warn!("volume 2498: inconsistent experiment flags");
      return None;
   }
   let found = match locate_scope_evidence_2498(image) {
      Ok(found) => found,
      Err(err) => { log::warn!("volume 2498: {err}"); return None; }
   };
   let base=Os::image_base(image);
   if base==0 || [
      (found.dispatcher,0xcda4590), (found.dispatcher_call,0xcd3f6f2),
      (found.lookup,0xcda71d4), (found.lookup_fn,0xfc9faf0),
      (found.update,0xcda71e9), (found.replay_lookup,0xcda8dda),
      (found.replay,0xcda8e06), (found.leaf,0xfc47640),
      (found.table,0x17c2d7f8), (found.tag11_branch,0xcda566a),
      (found.tag9_branch,0xcda5e5a), (found.update_cap,0x12ae7ea0)
   ].iter().any(|&(address,rva)| base.checked_add(rva)!=Some(address)) {
      log::warn!("volume 2498: not the reference shadow build");
      return None;
   }
   Some(found)
}
pub(crate) fn install_2498(image: &Image<'static>, found: ScopeEvidence2498) {
   if !shadow_2498_mode() || lifecycle_mode()
      || (active_2498_requested() && !active_2498_mode())
      || call_target(image,found.lookup)!=Some(found.lookup_fn)
      || call_target(image,found.dispatcher_call)!=Some(found.dispatcher) {
      return log::warn!("volume 2498: remaining call edges differ");
   }
   let Some(original) = (unsafe { crate::hook_call::<Lookup>(
      image, found.lookup, lookup_call as *const () as usize, "volume 2498 shadow lookup"
   ) }) else { return };
   let _ = LOOKUP.set(original);
   let Some(original) = (unsafe { crate::hook_call::<Dispatch2498>(
      image, found.dispatcher_call, dispatch_call_2498 as *const () as usize, "volume 2498 shadow dispatch"
   ) }) else { return };
   let _ = DISPATCH_2498.set(original);
   log::info!("volume 2498: scoped hooks ready; active={}", active_2498_mode());
}

pub(crate) fn install(image: &Image<'static>, update: usize, replay: usize, leaf: usize) {
   if !mode() || shadow_2498_mode() || active_2498_requested() { return; }
   if option_env!("SUNBIRD_VOLUME_SCOPE_SHADOW") != Some("1") {
      return log::warn!("volume scope: extra modes require shadow flag");
   }
   if lifecycle_mode() && option_env!("SUNBIRD_VOLUME_SCOPE_ACTIVE") == Some("1") {
      return log::warn!("volume scope: lifecycle and active flags are mutually exclusive");
   }
   let Some((dispatch, lookup)) = validated_sites(image, update, replay, leaf) else {
      return log::warn!("volume scope: ABI evidence differs; shadow not installed");
   };
   if lifecycle_mode() {
      let Some(site) = validated_replay_lookup(image) else {
         return log::warn!("volume lifecycle: replay lookup evidence differs");
      };
      let Some(original) = (unsafe { crate::hook_call::<Lookup>(
         image, site, replay_lookup_call as *const () as usize, "volume lifecycle replay lookup"
      ) }) else { return };
      let _ = REPLAY_LOOKUP.set(original);
   }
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
   log::info!("volume scope: ready; active experiment compiled={}", active_mode());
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
   modified: u64,
   max_stock: u64,
   zero_stock: u64,
   low_stock: u64,
   last_input: Option<f32>,
   last_output: Option<f32>,
}
#[derive(Clone, Default, Serialize)]
struct Report {
   // Index 0=A, 1=B, 2=other. No raw identifiers or addresses.
   labels: [Counts; 3],
   invalid: u64,
   unbound: u64,
   replay: u64,
   // Separate stock-only observations: tag 9 is not the tag 11 update.
   replay_labels: [Counts; 3],
   replay_unbound: u64,
   tags: [u64; 32],
   other_tags: u64,
   expired: bool,
   blocked: bool,
   overlap: u64,
   pending_restore: bool,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase { Stock, Boost(usize), Restore(usize) }

impl Phase {
   fn parse(value: &str) -> Option<Self> {
      Some(match value {
         "stock" => Self::Stock,
         "boostA" => Self::Boost(0),
         "boostB" => Self::Boost(1),
         "restoreA" => Self::Restore(0),
         "restoreB" => Self::Restore(1),
         _ => return None,
      })
   }
   fn allowed(self, pending: Option<u64>, ids: [u64; 2]) -> bool {
      match self {
         Self::Stock | Self::Boost(_) => pending.is_none(),
         Self::Restore(i) => pending.is_some() && ids.get(i).copied() == pending,
      }
   }
}
struct Run {
   a: u64,
   b: u64,
   expires: Instant,
   inflight: u64,
   phase: Phase,
   report: Report,
}
static RUN: Mutex<Option<Run>> = Mutex::new(None);
// Semantic ID only; never a pointer. Lock order RUN -> PENDING. A stop,
// expiry or failed report cannot clear the need for manual restoration.
static PENDING: Mutex<Option<u64>> = Mutex::new(None);

fn canonical_id(bytes: &[u8]) -> Option<u64> {
   if bytes.is_empty() || bytes.len() > 20 || bytes[0] == b'0'
      || !bytes.iter().all(u8::is_ascii_digit) { return None; }
   std::str::from_utf8(bytes).ok()?.parse().ok()
}
pub(crate) fn start(a: &str, b: &str) -> Result<bool, &'static str> {
   start_phase(a,b,"stock")
}
pub(crate) fn start_phase(a: &str, b: &str, phase: &str) -> Result<bool, &'static str> {
   if !mode() || !ready() { return Err("scoped hooks unavailable"); }
   let phase = Phase::parse(phase).ok_or("invalid phase")?;
   if phase != Phase::Stock && !active_mode() { return Err("shadow build is stock only"); }
   let a = canonical_id(a.as_bytes()).ok_or("invalid ID A")?;
   let b = canonical_id(b.as_bytes()).ok_or("invalid ID B")?;
   if a == b { return Err("IDs must differ"); }
   let mut state = RUN.lock().map_err(|_| "scope state poisoned")?;
   if state.is_some() { return Err("finish or cancel existing scope run"); }
   let pending = PENDING.lock().map_err(|_| "restore state poisoned")?;
   if !phase.allowed(*pending,[a,b]) {
      return Err("restore the previously modified ID before starting another run");
   }
   *state = Some(Run { a, b, expires: Instant::now()+Duration::from_secs(180),
      inflight: 0, phase, report: Report::default() });
   Ok(true)
}
fn clean(r: &Report) -> bool {
   !r.expired && !r.blocked && r.invalid == 0 && r.unbound == 0
      && r.replay == 0 && r.overlap == 0
      && r.labels.iter().all(|c| c.rejected == 0 && c.dispatch == c.matched
         && c.dispatch == c.lookup && c.dispatch == c.update)
}
fn restore_verified(r: &Run, i: usize) -> bool {
   let c = &r.report.labels[i];
   clean(&r.report) && c.dispatch > 0 && c.modified == 0 && c.max_stock > 0
      && c.last_input.is_some_and(|g| (1.99..=2.0).contains(&g))
      && c.last_input == c.last_output
      && r.report.labels.iter().enumerate().all(|(j,c)| j == i || c.dispatch == 0)
}
// A snapshot is observational: it neither consumes the run nor authorizes
// restoration. The existing finish/cancel gates remain the only transitions.
fn snapshot_report(r: &Run, pending: Option<u64>, now: Instant) -> Result<Report, &'static str> {
   if r.inflight != 0 { return Err("dispatcher still in flight; retry snapshot"); }
   let mut report = r.report.clone();
   report.expired |= now >= r.expires;
   report.pending_restore = pending.is_some();
   Ok(report)
}
pub(crate) fn snapshot() -> Result<String, &'static str> {
   if !active_mode() { return Err("active scope snapshot unavailable"); }
   let state = RUN.lock().map_err(|_| "scope state poisoned")?;
   let r = state.as_ref().ok_or("no scope run")?;
   let pending = PENDING.lock().map_err(|_| "restore state poisoned")?;
   let report = snapshot_report(r, *pending, Instant::now())?;
   serde_json::to_string(&report).map_err(|_| "serialize scope snapshot")
}
pub(crate) fn finish() -> Result<String, &'static str> {
   let mut state = RUN.lock().map_err(|_| "scope state poisoned")?;
   let r = state.as_ref().ok_or("no scope run")?;
   if r.inflight != 0 { return Err("dispatcher still in flight; retry finish"); }
   let mut pending = PENDING.lock().map_err(|_| "restore state poisoned")?;
   let mut r = state.take().ok_or("no scope run")?;
   r.report.expired |= Instant::now() >= r.expires;
   if let Phase::Restore(i) = r.phase {
      if *pending == Some([r.a,r.b][i]) && restore_verified(&r,i) {
         *pending = None;
      }
   }
   r.report.pending_restore = pending.is_some();
   serde_json::to_string(&r.report).map_err(|_| "serialize scope report")
}
pub(crate) fn cancel() -> Result<bool, &'static str> {
   let mut state = RUN.lock().map_err(|_| "scope state poisoned")?;
   if let Some(r) = state.as_mut() {
      r.report.blocked = true;
      if r.inflight != 0 { return Err("future substitutions blocked; dispatcher still in flight; retry cancel"); }
   }
   *state = None;
   // Pending ID intentionally survives cancel.
   Ok(true)
}
fn read(addr: usize, len: usize) -> Option<Vec<u8>> {
   if !(1..=72).contains(&len) || addr < 0x1_0000
      || addr.checked_add(len)? > 0x8000_0000_0000 { return None; }
   let data = Os::read_memory(addr, len)?;
   (data.len() == len).then_some(data)
}
fn word(bytes: &[u8], offset: usize) -> Option<usize> {
   Some(usize::from_le_bytes(bytes.get(offset..offset+8)?.try_into().ok()?))
}
fn command_gain(data: &[u8], replay_path: bool) -> Option<f32> {
   let offset = if replay_path { 0x3c } else { 0x20 };
   let tag = if replay_path { 9 } else { 11 };
   if word(data,0)? != tag { return None; }
   let gain = f32::from_le_bytes(data.get(offset..offset+4)?.try_into().ok()?);
   // Replay clamps before its leaf; do not infer a nonfinite input.
   if !gain.is_finite() { return None; }
   if replay_path { Some(gain.clamp(0.0,2.0)) }
   else { (0.0..=2.0).contains(&gain).then_some(gain) }
}
fn decode(record: usize, replay_path: bool) -> Option<(u64, f32)> {
   let data = read(record, if replay_path { 72 } else { 40 })?;
   let gain = command_gain(&data,replay_path)?;
   let cap = word(&data, 8)?;
   let ptr = word(&data, 16)?;
   let len = word(&data, 24)?;
   if !(1..=20).contains(&len) || cap < len { return None; }
   let id = canonical_id(&read(ptr, len)?)?;
   Some((id,gain))
}

#[derive(Clone, Copy)]
struct Frame {
   label: usize,
   replay_path: bool,
   gain_bits: u32,
   lookup: u64,
   update: u64,
   object: Option<usize>,
   wrong_lookup: bool,
   wrong_update: bool,
   nested: bool,
   modified: bool,
   actual_input: Option<f32>,
   sent: Option<f32>,
}
impl Frame {
   fn new(label: usize, gain: f32) -> Self {
      Self { label, replay_path: false, gain_bits: gain.to_bits(), lookup: 0, update: 0,
         object: None, wrong_lookup: false, wrong_update: false, nested: false,
         modified: false, actual_input: None, sent: None }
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
   fn pre_setter_ok(self) -> bool {
      !self.nested && !self.wrong_lookup && !self.wrong_update
         && self.lookup == 1 && self.update == 1 && self.object.is_some()
   }
   fn matches(self, returned: bool) -> bool {
      returned && self.pre_setter_ok()
   }
}
fn candidate(phase: Phase, f: Frame, gain: f32) -> f32 {
   // Authorization uses only the validated facts available before the setter.
   // Return checks are evidence for the next operation, not authorization.
   if f.replay_path || phase != Phase::Boost(f.label) || f.label >= 2 || !f.pre_setter_ok()
      || f.modified || gain.to_bits() != f.gain_bits
      || !(1.99..=2.0).contains(&gain) { return gain; }
   (gain * 2.0).min(4.0)
}

fn begin(record: usize) -> Option<Frame> {
   let mut state = RUN.lock().ok()?;
   let r = state.as_mut()?;
   if Instant::now() >= r.expires { r.report.expired = true; return None; }
   let Some(tag) = read(record, 8).and_then(|b| word(&b, 0)) else {
      r.report.invalid = r.report.invalid.saturating_add(1);
      return None;
   };
   if lifecycle_mode() {
      if let Some(count) = r.report.tags.get_mut(tag) {
         *count = count.saturating_add(1);
      } else {
         r.report.other_tags = r.report.other_tags.saturating_add(1);
      }
   }
   let replay_path = lifecycle_mode() && tag == 9;
   if tag != 11 && !replay_path { return None; }
   let Some((id, gain)) = decode(record,replay_path) else {
      r.report.invalid = r.report.invalid.saturating_add(1);
      return None;
   };
   let label = if id == r.a { 0 } else if id == r.b { 1 } else { 2 };
   if r.inflight != 0 && r.phase != Phase::Stock {
      r.report.overlap = r.report.overlap.saturating_add(1);
      r.report.blocked = true;
   }
   r.inflight = r.inflight.saturating_add(1);
   let counts = if replay_path { &mut r.report.replay_labels } else { &mut r.report.labels };
   counts[label].dispatch = counts[label].dispatch.saturating_add(1);
   let mut frame = Frame::new(label,gain);
   frame.replay_path = replay_path;
   Some(frame)
}
fn complete(f: Frame, returned: bool) {
   let Ok(mut state) = RUN.lock() else { return };
   let Some(r) = state.as_mut() else { return };
   r.inflight = r.inflight.saturating_sub(1);
   r.report.expired |= Instant::now() >= r.expires;
   let c = if f.replay_path { &mut r.report.replay_labels[f.label] }
      else { &mut r.report.labels[f.label] };
   c.lookup = c.lookup.saturating_add(f.lookup);
   c.update = c.update.saturating_add(f.update);
   if f.modified { c.modified = c.modified.saturating_add(1); }
   if f.matches(returned) {
      c.matched = c.matched.saturating_add(1);
      c.last_input = f.actual_input;
      c.last_output = f.sent;
      if let (Some(input),Some(sent)) = (f.actual_input,f.sent) {
         if input.to_bits() == sent.to_bits() {
            if (1.99..=2.0).contains(&input) { c.max_stock = c.max_stock.saturating_add(1); }
            else if input == 0.0 { c.zero_stock = c.zero_stock.saturating_add(1); }
            else if (0.0..1.99).contains(&input) { c.low_stock = c.low_stock.saturating_add(1); }
         }
      }
   } else {
      c.rejected = c.rejected.saturating_add(1);
      if r.phase != Phase::Stock { r.report.blocked = true; }
   }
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

fn output_tag_ok(bytes: &[u8]) -> bool {
   bytes.get(..4)==Some(&2u32.to_le_bytes())
}
extern "C-unwind" fn dispatch_call_2498(out: usize, connection: usize, record: usize,
   a4: usize, a5: usize, a6: usize, a7: u32) {
   let mut guard=Guard::enter(record);
   unsafe { DISPATCH_2498.wait()(out,connection,record,a4,a5,a6,a7) };
   // Only observe the live output slot of a tracked explicit update.
   // Tag 2 alone does not prove gain application; Frame also requires
   // exact lookup/object/gain agreement and one setter invocation.
   let tracked=SCOPE.try_with(|cell| cell.get().frame.is_some()).unwrap_or(false);
   let returned=tracked && read(out,4).is_some_and(|bytes| output_tag_ok(&bytes));
   guard.close(returned);
}

extern "C-unwind" fn lookup_call(context: usize, handle: u32) -> usize {
   let result = unsafe { LOOKUP.wait()(context, handle) };
   record_lookup(result,false);
   result
}
extern "C-unwind" fn replay_lookup_call(context: usize, handle: u32) -> usize {
   let result = unsafe { REPLAY_LOOKUP.wait()(context,handle) };
   record_lookup(result,true);
   result
}
fn record_lookup(result: usize, replay_path: bool) {
   let _ = SCOPE.try_with(|cell| {
      let mut scope = cell.get();
      if let Some(ref mut f) = scope.frame {
         // Match the exact subsequent native load and addition. No object
         // dereference here beyond reading the live returned pointer slot.
         let object = read(result, 8).and_then(|b| word(&b, 0))
            .filter(|&p| p >= 0x1_0000)
            .and_then(|p| p.checked_add(0x40))
            .filter(|&p| p < 0x8000_0000_0000);
         if f.replay_path != replay_path { f.wrong_lookup = true; }
         f.lookup_result(object);
         cell.set(scope);
      }
   });
}
pub(crate) fn observe_update(object: usize, gain: f32) -> f32 {
   if !ready() { return gain; }
   let result = SCOPE.try_with(|cell| {
      let mut scope = cell.get();
      let f = scope.frame.as_mut()?;
      if f.replay_path { f.wrong_update = true; }
      f.update_call(object, gain);
      let mut sent = gain;
      if active_mode() {
         if let Ok(mut state) = RUN.lock() {
            if let Some(r) = state.as_mut() {
               r.report.expired |= Instant::now() >= r.expires;
               if !f.pre_setter_ok() && r.phase != Phase::Stock { r.report.blocked = true; }
               if !r.report.expired && !r.report.blocked && r.inflight == 1
                  && r.report.invalid == 0 && r.report.unbound == 0 && r.report.replay == 0 {
                  let proposed = candidate(r.phase,*f,gain);
                  if proposed.to_bits() != gain.to_bits() {
                     let id = [r.a,r.b][f.label];
                     if let Ok(mut pending) = PENDING.lock() {
                        if pending.is_none() || *pending == Some(id) {
                           *pending = Some(id); // mark BEFORE calling original
                           f.modified = true;
                           sent = proposed;
                        } else { r.report.blocked = true; }
                     } else { r.report.blocked = true; }
                  }
               }
            }
         }
      }
      f.actual_input = gain.is_finite().then_some(gain);
      f.sent = sent.is_finite().then_some(sent);
      cell.set(scope);
      Some(sent)
   }).ok().flatten();
   if let Some(sent) = result { return sent; }
   if let Ok(mut state) = RUN.lock() {
      if let Some(r) = state.as_mut() {
         r.report.unbound = r.report.unbound.saturating_add(1);
         if r.phase != Phase::Stock { r.report.blocked = true; }
      }
   }
   gain
}
pub(crate) fn observe_replay(object: usize, gain: f32) {
   if !ready() { return; }
   let bound = lifecycle_mode() && SCOPE.try_with(|cell| {
      let mut scope = cell.get();
      let Some(ref mut f) = scope.frame else { return false; };
      if !f.replay_path {
         f.wrong_update = true;
         cell.set(scope);
         return false;
      }
      f.update_call(object,gain);
      f.actual_input = gain.is_finite().then_some(gain);
      f.sent = f.actual_input;
      cell.set(scope);
      true
   }).unwrap_or(false);
   if let Ok(mut state) = RUN.lock() {
      if let Some(r) = state.as_mut() {
         r.report.replay = r.report.replay.saturating_add(1);
         if lifecycle_mode() && !bound {
            r.report.replay_unbound = r.report.replay_unbound.saturating_add(1);
         }
         if r.phase != Phase::Stock { r.report.blocked = true; }
      }
   }
}

#[cfg(test)]
mod volume_scope_tests {
   use super::*;
   #[test]
   fn active_flags_require_matching_family_opt_in() {
      for bits in 0u8..32 {
         let shadow=bits&1!=0;
         let active=bits&2!=0;
         let lifecycle=bits&4!=0;
         let family=bits&8!=0;
         let opt=bits&16!=0;
         assert_eq!(active_flags(shadow,active,lifecycle,family,opt), bits==3 || bits==27);
      }
   }
   #[test]
   fn output_tag_2498_requires_complete_tag_two() {
      assert!(output_tag_ok(&2u32.to_le_bytes()));
      assert!(!output_tag_ok(&0u32.to_le_bytes()));
      assert!(!output_tag_ok(&6u32.to_le_bytes()));
      assert!(!output_tag_ok(&[2,0,0]));
      assert!(!output_tag_ok(&[]));
   }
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
   fn selective_pre_setter_gain() {
      for label in 0..3 {
         for gain in [0.0,0.5,1.98,1.995262,2.0] {
            let mut f = Frame::new(label,gain);
            f.lookup_result(Some(0x10040));
            f.update_call(0x10040,gain);
            let want = if label == 0 && gain >= 1.99 { gain * 2.0 } else { gain };
            assert_eq!(candidate(Phase::Boost(0),f,gain),want);
            assert_eq!(candidate(Phase::Stock,f,gain),gain);
            assert_eq!(candidate(Phase::Restore(label),f,gain),gain);
         }
      }
   }
   #[test]
   fn no_substitution_for_bad_or_used_frame() {
      let mut f = Frame::new(0,2.0);
      assert_eq!(candidate(Phase::Boost(0),f,2.0),2.0);
      f.lookup_result(Some(0x10040));
      f.update_call(0x10040,2.0);
      assert_eq!(candidate(Phase::Boost(0),f,2.0),4.0);
      let mut nested=f;
      nested.nested=true;
      assert_eq!(candidate(Phase::Boost(0),nested,2.0),2.0);
      let mut used=f;
      used.modified=true;
      assert_eq!(candidate(Phase::Boost(0),used,2.0),2.0);
      f.update_call(0x10040,2.0);
      assert_eq!(candidate(Phase::Boost(0),f,2.0),2.0);
      let mut wrong=Frame::new(0,2.0);
      wrong.lookup_result(Some(0x10040));
      wrong.update_call(0x20040,2.0);
      assert_eq!(candidate(Phase::Boost(0),wrong,2.0),2.0);
   }
   #[test]
   fn pending_identity_blocks_new_boost_and_wrong_restore() {
      let ids=[11,22];
      assert!(Phase::Boost(0).allowed(None,ids));
      assert!(!Phase::Boost(0).allowed(Some(11),ids));
      assert!(!Phase::Boost(1).allowed(Some(11),ids));
      assert!(!Phase::Stock.allowed(Some(11),ids));
      assert!(!Phase::Restore(1).allowed(Some(11),ids));
      assert!(Phase::Restore(0).allowed(Some(11),ids));
      assert!(Phase::Restore(1).allowed(Some(11),[22,11]));
      assert!(!Phase::Restore(0).allowed(None,ids));
   }
   #[test]
   fn restore_requires_clean_last_stock_max() {
      let mut r=Run{a:11,b:22,expires:Instant::now()+Duration::from_secs(1),
         inflight:0,phase:Phase::Restore(0),report:Report::default()};
      assert!(!restore_verified(&r,0));
      r.report.labels[0]=Counts{dispatch:1,lookup:1,update:1,matched:1,max_stock:1,
         last_input:Some(1.995262),last_output:Some(1.995262),..Counts::default()};
      assert!(restore_verified(&r,0));
      assert!(!restore_verified(&r,1));
      r.report.labels[0].last_output=Some(4.0);
      assert!(!restore_verified(&r,0));
      r.report.labels[0].last_output=Some(1.995262);
      r.report.replay=1;
      assert!(!restore_verified(&r,0));
      r.report.replay=0;
      r.report.blocked=true;
      assert!(!restore_verified(&r,0));
   }
   #[test]
   fn snapshot_is_observational_and_rejects_inflight() {
      let now=Instant::now();
      let mut r=Run{a:11,b:22,expires:now+Duration::from_secs(10),
         inflight:0,phase:Phase::Boost(0),report:Report::default()};
      r.report.labels[0].modified=2;
      let first=snapshot_report(&r,Some(11),now).unwrap();
      assert_eq!(first.labels[0].modified,2);
      assert!(first.pending_restore);
      assert!(!first.expired);
      assert!(!r.report.pending_restore);
      let expired=snapshot_report(&r,Some(11),r.expires).unwrap();
      assert!(expired.expired && expired.pending_restore);
      assert!(!r.report.expired);
      assert_eq!(r.report.labels[0].modified,2);
      assert_eq!(r.phase,Phase::Boost(0));
      r.inflight=1;
      assert!(snapshot_report(&r,Some(11),now).is_err());
   }
   #[test]
   fn tag9_gain_offset_and_clamp() {
      let mut bytes=[0u8;72];
      bytes[..8].copy_from_slice(&9usize.to_le_bytes());
      bytes[0x20..0x24].copy_from_slice(&1.0f32.to_le_bytes());
      bytes[0x3c..0x40].copy_from_slice(&1.25f32.to_le_bytes());
      assert_eq!(command_gain(&bytes,true),Some(1.25));
      assert_eq!(command_gain(&bytes,false),None);
      bytes[0x3c..0x40].copy_from_slice(&3.0f32.to_le_bytes());
      assert_eq!(command_gain(&bytes,true),Some(2.0));
      bytes[0x3c..0x40].copy_from_slice(&(-1.0f32).to_le_bytes());
      assert_eq!(command_gain(&bytes,true),Some(0.0));
      bytes[0x3c..0x40].copy_from_slice(&f32::NAN.to_le_bytes());
      assert_eq!(command_gain(&bytes,true),None);
      assert_eq!(command_gain(&bytes[..40],true),None);
      bytes[..8].copy_from_slice(&11usize.to_le_bytes());
      assert_eq!(command_gain(&bytes,false),Some(1.0));
      assert_eq!(command_gain(&bytes,true),None);
   }
   #[test]
   fn replay_frame_never_authorizes_boost() {
      let mut f=Frame::new(0,2.0);
      f.replay_path=true;
      f.lookup_result(Some(0x10040));
      f.update_call(0x10040,2.0);
      assert!(f.matches(true));
      assert_eq!(candidate(Phase::Boost(0),f,2.0),2.0);
   }
   #[test]
   fn canonical_ids() {
      assert_eq!(canonical_id(b"18446744073709551615"),Some(u64::MAX));
      for bad in ["","0","01","-1","1.0","18446744073709551616"] {
         assert!(canonical_id(bad.as_bytes()).is_none());
      }
   }
}
