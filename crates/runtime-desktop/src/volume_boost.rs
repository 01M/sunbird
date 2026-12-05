//! Opt-in, local experiment, not a plugin API. Install before Phoenix threads.

use std::{
   collections::VecDeque,
   sync::{Mutex, OnceLock, atomic::{AtomicBool, AtomicU64, Ordering}},
   time::{Duration, Instant},
};
use phoenix_hook::image::Image;

const LIMIT: f32 = 400.0;
const STOCK: f32 = 200.0;
type Inverse = unsafe extern "C" fn(f32) -> f32;
type InverseMath = unsafe extern "C" fn(f64, f64) -> f64;
type Slider = unsafe extern "C" fn(*mut u8, f32, f32, f32) -> *mut u8;

static INVERSE: OnceLock<Inverse> = OnceLock::new();
static MATH: OnceLock<InverseMath> = OnceLock::new();
static SLIDER: OnceLock<Slider> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn install(image: &Image<'static>) {
   // Cargo tracks option_env!. Normal builds install no experimental hooks.
   if option_env!("SUNBIRD_VOLUME_BOOST_TEST") != Some("1") { return; }
   if crate::volume_scope::mode() && !minimal_mode() {
      return log::warn!("volume scope requires minimal mode");
   }
   if minimal_mode() {
      install_minimal(image, image);
      return;
   }
   let found = match phoenix_sigs::locate::volume_boost::locate(image) {
      Ok(found) => found,
      Err(err) => return log::warn!("volume boost: {err}"),
   };
   // SAFETY: locator verified the wrapper calls this two-f64 function, with
   // the original f64 limit. These hooks run before Phoenix threads.
   let math = unsafe { std::mem::transmute::<usize, InverseMath>(found.inverse_math) };
   let _ = MATH.set(math);
   let inverse = unsafe { crate::hook_call::<Inverse>(image, found.inverse_call, inverse as *const () as usize, "volume boost inverse") };
   let Some(inverse) = inverse else { return; };
   let _ = INVERSE.set(inverse);
   let slider = unsafe { crate::hook_call::<Slider>(image, found.slider_call, slider as *const () as usize, "volume boost slider") };
   let Some(slider) = slider else { return; };
   let _ = SLIDER.set(slider);
   install_diagnostics(image, image);
   install_user_diagnostics(image, image);
   install_audio_probe(image, image);
   install_receiver_clamp(image, image);
   install_gain_conversion(image, image);
   install_participant_cap(image, image);
   log::info!("volume boost test: ready (disabled; max {LIMIT})");
}

fn ready() -> bool {
   INVERSE.get().is_some() && MATH.get().is_some() && SLIDER.get().is_some()
}

// Only the trusted developer console calls this. Reset boosted users to
// <=200 before disabling. This prototype does not implement persistence.
pub fn set_test(enabled: bool) -> String {
    if minimal_mode() { return minimal_report(enabled); }
    if !ready() {
        return "unavailable: test build or both hooks not ready".to_owned();
    }
    if !enabled {
        ENABLED.store(false, Ordering::Release);
        *PROBE.lock().unwrap_or_else(|e| e.into_inner()) = Probe::Idle;
        return "disabled: stock range restored; reopen menu".to_owned();
    }
    let mut trace = TRACE.lock().unwrap_or_else(|e| e.into_inner());
    if !ENABLED.swap(true, Ordering::AcqRel) {
        trace.clear();
    }
    let mut report = format!(
        "enabled: max {LIMIT}; reopen menu\nforward trace: {}\nstream operation trace: {}\n",
        FORWARD.get().is_some(), STREAM_OP.get().is_some()
    );
    report.push_str(&format!(
        "user operation trace: {}\n",
        USER_OP.get().is_some()
    ));
    report.push_str(&format!("audio command probe: {} ({})\n", AUDIO_COMMAND.get().is_some(), probe_status()));
    report.push_str(&format!("receiver cap 400: {}\n", RECEIVER_CAP_READY.load(Ordering::Acquire)));
    report.push_str(&format!("receiver input trace: {}\nreceiver post-clamp trace: {}\n", RECEIVER_INPUT.get().is_some(), RECEIVER_POST.get().is_some()));
    report.push_str(&format!("gain conversion trace: {}\n", GAIN_CONVERSION.get().is_some()));
    report.push_str(&format!("gain command trace: {}\n", GAIN_COMMAND.get().is_some()));
    report.push_str(&format!("participant cap 4x: {}\n", PARTICIPANT_CAP_READY.load(Ordering::Acquire)));
    for t in trace.iter() {
        match t.output {
            Some(out) => report.push_str(&format!("#{:04} {}: {:.4} -> {:.4}\n", t.seq, t.stage, t.input, out)),
            None => report.push_str(&format!("#{:04} {}: {:.4}\n", t.seq, t.stage, t.input)),
        }
    }
    report
}

extern "C" fn inverse(value: f32) -> f32 {
    let original = INVERSE.wait();
    if ENABLED.load(Ordering::Acquire) && ready() {
        let out = unsafe {
            MATH.wait()(f64::from(value), f64::from(LIMIT)) as f32
        };
        record("inverse", value, Some(out));
        out
    } else {
        unsafe { original(value) }
    }
}

extern "C" fn slider(out: *mut u8, min: f32, max: f32, value: f32) -> *mut u8 {
   let original = SLIDER.wait();
   let max = if ENABLED.load(Ordering::Acquire) && ready() && min == 0.0 && max == STOCK {
      LIMIT
   } else { max };
   // SAFETY: forward the original pointer and positional Win64 arguments.
   unsafe { original(out, min, max, value) }
}


type Forward = unsafe extern "C" fn(f32) -> f32;
type StreamOp = unsafe extern "C" fn(*mut u8, *const u8) -> usize;

static FORWARD: OnceLock<Forward> = OnceLock::new();
static STREAM_OP: OnceLock<StreamOp> = OnceLock::new();

#[derive(Clone, Copy)]
struct Trace {
    seq: u64,
    stage: &'static str,
    input: f32,
    output: Option<f32>,
}

static TRACE: Mutex<VecDeque<Trace>> = Mutex::new(VecDeque::new());
static NEXT_SEQ: AtomicU64 = AtomicU64::new(1);

fn record(stage: &'static str, input: f32, output: Option<f32>) {
    if !ENABLED.load(Ordering::Acquire) { return; }

    let mut trace = TRACE.lock().unwrap_or_else(|e| e.into_inner());
    if !ENABLED.load(Ordering::Acquire) { return; }

    let seq = NEXT_SEQ.fetch_add(1, Ordering::Relaxed);

    if trace.len() >= 256 { trace.pop_front(); }

    trace.push_back(Trace {
        seq, stage, input, output
    });
}

fn install_diagnostics(image: &Image<'static>, index_image: &Image<'_>) {
    match phoenix_sigs::locate::volume_boost::locate_forward_trace(index_image) {
        Ok(site) => {
            if let Some(original) = unsafe {
                crate::hook_call::<Forward>(
                    image, site, forward_trace as *const () as usize,
                    "volume boost forward trace"
                )
            } {
                let _ = FORWARD.set(original);
            }
        }
        Err(err) => log::warn!("volume boost forward trace: {err}"),
    }

    match phoenix_sigs::locate::volume_boost::locate_stream_trace(index_image) {
        Ok(site) => {
            if let Some(original) = unsafe {
                crate::hook_call::<StreamOp>(
                    image, site, stream_trace as *const () as usize,
                    "volume boost stream trace"
                )
            } {
                let _ = STREAM_OP.set(original);
            }
        }
        Err(err) => log::warn!("volume boost stream trace: {err}"),
    }
}

extern "C" fn forward_trace(value: f32) -> f32 {
    let out = unsafe { FORWARD.wait()(value) };
    record("forward", value, Some(out));
    out
}

extern "C" fn stream_trace(context: *mut u8, args: *const u8) -> usize {
    if ENABLED.load(Ordering::Acquire) && !args.is_null() {
        let value = unsafe { args.add(0x10).cast::<f32>().read_unaligned() };
        record("stream operation", value, None);
    }
    unsafe { STREAM_OP.wait()(context, args) }
}


type UserOp = unsafe extern "C" fn(
    *mut u8, *mut u8, *const u8, usize
) -> *mut u8;

static USER_OP: OnceLock<UserOp> = OnceLock::new();

fn install_user_diagnostics(
    image: &Image<'static>,
    index_image: &Image<'_>,
) {
    match phoenix_sigs::locate::volume_boost::locate_user_trace(index_image) {
        Ok(site) => {
            if let Some(original) = unsafe {
                crate::hook_call::<UserOp>(
                    image,
                    site,
                    user_trace as *const () as usize,
                    "volume boost user trace"
                )
            } {
                let _ = USER_OP.set(original);
            }
        }
        Err(err) => log::warn!("volume boost user trace: {err}"),
    }
}

extern "C" fn user_trace(
    out: *mut u8,
    context: *mut u8,
    args: *const u8,
    location: usize,
) -> *mut u8 {
    if ENABLED.load(Ordering::Acquire) && !args.is_null() {
        let value = unsafe {
            args.add(0x10).cast::<f32>().read_unaligned()
        };
        record("user operation", value, None);
    }

    unsafe {
        USER_OP.wait()(out, context, args, location)
    }
}


// Bounded research probe; does not change native map writes or sync code.
// This is NOT identity-scoped. Only use in an isolated single-target test.
type AudioCommand = unsafe extern "C" fn(*mut u8, *mut u8, *mut u8) -> *mut u8;
static AUDIO_COMMAND: OnceLock<AudioCommand> = OnceLock::new();
const PROBE_VOLUME: f32 = 400.0;
// Distinct experimental token in the receiver's boosted range. Native
// conversion would return 2.0 for either token.
const HALF_PROBE_VOLUME: f32 = 350.0;
static RECEIVER_CAP_READY: AtomicBool = AtomicBool::new(false);

// Win64 positional ABI as observed at the scoped call sites.
// Receiver returns its explicit output pointer; post-clamp call's EAX is
// consumed as a 32-bit result by the original caller.
type ReceiverInput = unsafe extern "C" fn(*mut u8, *mut u8, usize, usize, u8, f32) -> *mut u8;
type ReceiverPost = unsafe extern "C" fn(*mut u8, *mut u8, u32, f32) -> u32;
static RECEIVER_INPUT: OnceLock<ReceiverInput> = OnceLock::new();
static RECEIVER_POST: OnceLock<ReceiverPost> = OnceLock::new();

extern "C" fn receiver_input(out: *mut u8, context: *mut u8, a: usize, b: usize, flag: u8, volume: f32) -> *mut u8 {
   record("receiver input", volume, None);
   unsafe { RECEIVER_INPUT.wait()(out, context, a, b, flag, volume) }
}

extern "C" fn receiver_post(context: *mut u8, key: *mut u8, flag: u32, volume: f32) -> u32 {
   record("receiver post clamp", volume, None);
   unsafe { RECEIVER_POST.wait()(context, key, flag, volume) }
}


// v7 changes one receiver-side RIP-relative displacement before Discord
// threads run. The new cap is effective for this receiver throughout this
// experimental process; the upstream bounded probe remains explicitly armed.
fn install_receiver_clamp(image: &Image<'static>, index_image: &Image<'_>) {
   if AUDIO_COMMAND.get().is_none() { return; }
   let found = match phoenix_sigs::locate::volume_boost::locate_receiver_clamp(index_image) {
      Ok(found) => found,
      Err(err) => return log::warn!("volume boost receiver cap: {err}"),
   };
   if image.read(found.patch.site, 4) != Some(found.patch.shipped.as_slice())
      || image.read(found.old_limit, 4) != Some(STOCK.to_le_bytes().as_slice())
      || image.read(found.new_limit, 4) != Some(PROBE_VOLUME.to_le_bytes().as_slice()) {
      return log::warn!("volume boost receiver cap: live bytes differ; not installed");
   }
   // Hook only the validated call sites. Do not retain or export identity
   // pointers. If either trace cannot be installed, do not enable the cap.
   let Some(input) = (unsafe { crate::hook_call::<ReceiverInput>(
      image, found.receiver_call, receiver_input as *const () as usize, "volume receiver input trace"
   ) }) else { return };
   let _ = RECEIVER_INPUT.set(input);
   let Some(post) = (unsafe { crate::hook_call::<ReceiverPost>(
      image, found.post_clamp_call, receiver_post as *const () as usize, "volume receiver post-clamp trace"
   ) }) else { return };
   let _ = RECEIVER_POST.set(post);
   // SAFETY: startup only, before Discord worker threads execute this site.
   // The instruction opcode, finite check and lower clamp stay unchanged.
   match unsafe { phoenix_sigs::locate::apply_all(image, &[found.patch], true) } {
      Ok(()) => {
         if image.read(found.patch.site, 4) != Some(found.patch.patched.as_slice()) {
            return log::warn!("volume boost receiver cap: post-write verification failed");
         }
         RECEIVER_CAP_READY.store(true, Ordering::Release);
         log::info!("volume boost receiver cap: 200 -> 400 at one validated receiver site");
      }
      Err(err) => log::warn!("volume boost receiver cap: {err}"),
   }
}

// v10: scoped conversion, exact experimental tokens 400 -> 4.0
// and 350 -> 0.5 with original result 2.0. All other inputs pass through.
// A replay of either token while enabled also qualifies. Cancel alone
// does not undo native state: restore normal volume manually.
static GAIN_CONVERSION: OnceLock<Forward> = OnceLock::new();

fn install_gain_conversion(image: &Image<'static>, index_image: &Image<'_>) {
   if !RECEIVER_CAP_READY.load(Ordering::Acquire) { return; }
   let site = match phoenix_sigs::locate::volume_boost::locate_gain_conversion(index_image) {
      Ok(site) => site,
      Err(err) => return log::warn!("volume gain conversion: {err}"),
   };
   // SAFETY: locator verifies the exact scalar f32->f32 leaf, original
   // constants and scoped caller/tail consumer. Startup only.
   if let Some(original) = unsafe {
      crate::hook_call::<Forward>(image, site, gain_conversion as *const () as usize, "volume gain conversion")
   } {
      let _ = GAIN_CONVERSION.set(original);
      install_gain_command(image, index_image, site);
   }
}

// Positional Win64 ABI at the scoped setter handoff. Return is unused by
// this caller. The stack record is live before the native call only.
type GainCommand = unsafe extern "C" fn(*mut u8, *mut u8);
static GAIN_COMMAND: OnceLock<GainCommand> = OnceLock::new();

fn install_gain_command(image: &Image<'static>, index_image: &Image<'_>, conversion_site: usize) {
   let site = match phoenix_sigs::locate::volume_boost::locate_gain_command(index_image, conversion_site) {
      Ok(site) => site,
      Err(err) => return log::warn!("volume gain command: {err}"),
   };
   if let Some(original) = unsafe {
      crate::hook_call::<GainCommand>(image, site, gain_command as *const () as usize, "volume gain command trace")
   } {
      let _ = GAIN_COMMAND.set(original);
   }
}

extern "C" fn gain_command(context: *mut u8, command: *mut u8) {
   if ENABLED.load(Ordering::Acquire) && !command.is_null() {
      // SAFETY: locator verifies constructor and live stack record at
      // this specific call. No ownership or memory reads after handoff.
      unsafe {
         let tag = command.cast::<u64>().read_unaligned();
         let inner = command.add(8).cast::<u64>().read_unaligned();
         if tag == 0x8000000000000002 && inner == 0x0b {
            let gain = command.add(0x28).cast::<f32>().read_unaligned();
            record("gain command", gain, None);
         }
      }
   }
   unsafe { GAIN_COMMAND.wait()(context, command) }
}

// v11: change only the upper bound in the verified SetParticipantGain
// branch. Do not hook the unknown downstream callee until its ABI is read.
static PARTICIPANT_CAP_READY: AtomicBool = AtomicBool::new(false);

fn install_participant_cap(image: &Image<'static>, index_image: &Image<'_>) {
   if GAIN_COMMAND.get().is_none() { return; }
   let found = match phoenix_sigs::locate::volume_boost::locate_participant_cap(index_image) {
      Ok(found) => found,
      Err(err) => return log::warn!("volume participant cap: {err}"),
   };
   if image.read(found.patch.site,4) != Some(found.patch.shipped.as_slice())
      || image.read(found.old_limit,4) != Some(2.0_f32.to_le_bytes().as_slice())
      || image.read(found.new_limit,4) != Some(4.0_f32.to_le_bytes().as_slice()) {
      return log::warn!("volume participant cap: live bytes differ; not installed");
   }
   match unsafe { phoenix_sigs::locate::apply_all(image, &[found.patch], true) } {
      Ok(()) => {
         if image.read(found.patch.site,4) != Some(found.patch.patched.as_slice()) {
            return log::warn!("volume participant cap: verification failed");
         }
         PARTICIPANT_CAP_READY.store(true, Ordering::Release);
         log::info!("volume participant cap: 2 -> 4 at verified participant branch");
      }
      Err(err) => log::warn!("volume participant cap: {err}"),
   }
}

fn experimental_gain(input: f32, stock: f32, enabled: bool) -> f32 {
   if enabled && stock == 2.0 {
      if input == PROBE_VOLUME { return 4.0; }
      if input == HALF_PROBE_VOLUME { return 0.5; }
   }
   stock
}

extern "C" fn gain_conversion(input: f32) -> f32 {
   let stock = unsafe { GAIN_CONVERSION.wait()(input) };
   let out = experimental_gain(input, stock, ENABLED.load(Ordering::Acquire));
   record("gain stock", input, Some(stock));
   record("gain sent", input, Some(out));
   out
}

const ARM_WINDOW: Duration = Duration::from_secs(15);
const BURST_WINDOW: Duration = Duration::from_secs(2);
const MAX_COMMANDS: u8 = 16;

#[derive(Clone, Copy, Debug)]
enum Probe {
   Idle,
   Armed { until: Instant, output: f32 },
   Burst { until: Instant, count: u8, output: f32 },
   Done { count: u8, reason: &'static str },
}

static PROBE: Mutex<Probe> = Mutex::new(Probe::Idle);

impl Probe {
   fn expire(&mut self, now: Instant) {
      match *self {
         Self::Armed { until, .. } if now >= until => {
            *self = Self::Done { count: 0, reason: "arm timeout" };
         }
         Self::Burst { until, count, .. } if now >= until => {
            *self = Self::Done { count, reason: "burst timeout" };
         }
         _ => {}
      }
   }

   fn apply(&mut self, now: Instant, input: f32) -> Option<f32> {
      self.expire(now);
      match *self {
         Self::Armed { output, .. } if input == STOCK => {
            *self = Self::Burst { until: now + BURST_WINDOW, count: 1, output };
            Some(output)
         }
         Self::Burst { until, count, output } if input == STOCK => {
            let count = count + 1;
            *self = if count >= MAX_COMMANDS {
               Self::Done { count, reason: "command limit" }
            } else {
               Self::Burst { until, count, output }
            };
            Some(output)
         }
         Self::Burst { count, .. } => {
            // A different value may represent a subsequent intentional
            // adjustment. Pass it through and end the burst.
            *self = Self::Done { count, reason: "non-stock command" };
            None
         }
         _ => None,
      }
   }

   fn describe(&self) -> String {
      match *self {
         Self::Idle => "idle".to_owned(),
         Self::Armed { output, .. } => format!("armed; waiting for first 200 command; replacement {output}"),
         Self::Burst { count, .. } => format!("burst; modified {count}/{MAX_COMMANDS}"),
         Self::Done { count, reason } => format!("done; modified {count}; {reason}"),
      }
   }
}

fn probe_status() -> String {
   let mut probe = PROBE.lock().unwrap_or_else(|e| e.into_inner());
   probe.expire(Instant::now());
   probe.describe()
}

pub fn audio_probe(action: String) -> String {
   if minimal_mode() { return minimal_action(action); }
   if AUDIO_COMMAND.get().is_none() {
      return "unavailable: audio command locator/hook not ready".to_owned();
   }
   let mut probe = PROBE.lock().unwrap_or_else(|e| e.into_inner());
   let now = Instant::now();
   probe.expire(now);
   match action.as_str() {
      "status" => format!("audio probe: {}", probe.describe()),
      "cancel" => {
         let previous = probe.describe();
         *probe = Probe::Idle;
         format!("audio probe: cancelled ({previous}); restore stock volume manually")
      }
      "arm" | "arm-zero" | "arm-half" if !RECEIVER_CAP_READY.load(Ordering::Acquire) || RECEIVER_INPUT.get().is_none() || RECEIVER_POST.get().is_none() || GAIN_CONVERSION.get().is_none() || GAIN_COMMAND.get().is_none() || !PARTICIPANT_CAP_READY.load(Ordering::Acquire) =>
         "unavailable: v11 receiver/gain/participant cap not ready".to_owned(),
      "arm" | "arm-zero" | "arm-half" if ENABLED.load(Ordering::Acquire) && ready() => {
         if matches!(*probe, Probe::Armed { .. } | Probe::Burst { .. }) {
            return format!("audio probe: {}; cancel before rearming", probe.describe());
         }
         let output = match action.as_str() { "arm-zero" => 0.0, "arm-half" => HALF_PROBE_VOLUME, _ => PROBE_VOLUME };
         *probe = Probe::Armed { until: now + ARM_WINDOW, output };
         format!("audio probe v11: armed for {}s; 200 -> {output}, {}s burst, max {MAX_COMMANDS} commands; single-target test only", ARM_WINDOW.as_secs(), BURST_WINDOW.as_secs())
      }
      "arm" | "arm-zero" | "arm-half" => "unavailable: enable volumeBoostTest first".to_owned(),
      "clear" if !matches!(*probe, Probe::Armed { .. } | Probe::Burst { .. }) => {
         // Avoid acquiring TRACE while holding PROBE (set_test uses reverse order).
         drop(probe);
         TRACE.lock().unwrap_or_else(|e| e.into_inner()).clear();
         "audio probe: trace cleared".to_owned()
      }
      _ => "use arm, arm-zero, arm-half, cancel, clear or status".to_owned(),
   }
}

fn install_audio_probe(image: &Image<'static>, index_image: &Image<'_>) {
   match phoenix_sigs::locate::volume_boost::locate_audio_probe(index_image) {
      Ok(site) => {
         // SAFETY: locator validates the scoped caller, command constructor
         // and callee copying the 88-byte stack input. The output pointer is
         // the first Win64 argument and is returned in RAX, as observed.
         if let Some(original) = unsafe {
            crate::hook_call::<AudioCommand>(
               image, site, audio_command as *const () as usize,
               "volume boost audio command probe"
            )
         } {
            let _ = AUDIO_COMMAND.set(original);
         }
      }
      Err(err) => log::warn!("volume boost audio command probe: {err}"),
   }
}

extern "C" fn audio_command(
   out: *mut u8, context: *mut u8, command: *mut u8,
) -> *mut u8 {
   if ENABLED.load(Ordering::Acquire) && ready() && !command.is_null() {
      // SAFETY: the validated caller supplies a writable, live stack copy.
      // Byte 0 is the tag and tag 0x27 carries a binary32 at +4.
      // Do not touch other fields or retain any pointer.
      unsafe {
         if command.read() == 0x27 {
            let field = command.add(4).cast::<f32>();
            let input = field.read_unaligned();
            // Release the probe mutex before logging or calling native code.
            // set_test/status take the trace and probe locks in that order.
            let (boosted, sent) = {
               let mut probe = PROBE.lock().unwrap_or_else(|e| e.into_inner());
               let replacement = if ENABLED.load(Ordering::Acquire) {
                  probe.apply(Instant::now(), input)
               } else { None };
               if let Some(value) = replacement { field.write_unaligned(value); }
               (replacement.is_some(), replacement.unwrap_or(input))
            };
            if input.is_finite() {
               record(
                  if boosted { "audio probe" } else { "audio command" },
                  input, Some(sent)
               );
            }
         }
      }
   }
   // SAFETY: forward original positional arguments. Do not read or restore
   // the input after the original may have consumed it.
   unsafe { AUDIO_COMMAND.wait()(out, context, command) }
}


#[cfg(test)]
mod probe_tests {
   use super::*;

   #[test]
   fn stock_burst_has_fixed_deadline_and_command_limit() {
      let now = Instant::now();
      let mut probe = Probe::Armed { until: now + ARM_WINDOW, output: PROBE_VOLUME };
      assert!(probe.apply(now, 181.134).is_none());
      assert_eq!(probe.apply(now, STOCK), Some(PROBE_VOLUME));
      for _ in 1..MAX_COMMANDS {
         assert_eq!(probe.apply(now + Duration::from_millis(100), STOCK), Some(PROBE_VOLUME));
      }
      assert!(probe.apply(now + Duration::from_millis(100), STOCK).is_none());
      assert!(matches!(probe, Probe::Done { count: MAX_COMMANDS, .. }));

      let mut probe = Probe::Armed { until: now + ARM_WINDOW, output: PROBE_VOLUME };
      assert_eq!(probe.apply(now, STOCK), Some(PROBE_VOLUME));
      assert_eq!(probe.apply(now + BURST_WINDOW - Duration::from_millis(1), STOCK), Some(PROBE_VOLUME));
      assert!(probe.apply(now + BURST_WINDOW, STOCK).is_none());
      assert!(matches!(probe, Probe::Done { count: 2, .. }));
   }

   #[test]
   fn gain_override_only_for_exact_probe_value() {
      assert_eq!(experimental_gain(400.0, 2.0, true), 4.0);
      assert_eq!(experimental_gain(400.0, 2.0, false), 2.0);
      assert_eq!(experimental_gain(400.0, 1.5, true), 1.5);
      assert_eq!(experimental_gain(200.0, 2.0, true), 2.0);
      assert_eq!(experimental_gain(399.0, 2.0, true), 2.0);
      assert_eq!(experimental_gain(350.0, 2.0, true), 0.5);
      assert_eq!(experimental_gain(350.0, 2.0, false), 2.0);
      assert_eq!(experimental_gain(350.0, 1.5, true), 1.5);
      assert_eq!(experimental_gain(0.0, 0.0, true), 0.0);
      assert_eq!(experimental_gain(f32::NAN, 1.0, true), 1.0);
      assert_eq!(experimental_gain(f32::INFINITY, 1.0, true), 1.0);
   }

   #[test]
   fn zero_control_uses_same_bounded_state_machine() {
      let now = Instant::now();
      let mut probe = Probe::Armed { until: now + ARM_WINDOW, output: 0.0 };
      assert_eq!(probe.apply(now, STOCK), Some(0.0));
      assert_eq!(probe.apply(now, STOCK), Some(0.0));
      assert!(probe.apply(now, 100.0).is_none());
      assert!(probe.apply(now, STOCK).is_none());
   }

   #[test]
   fn arm_timeout_and_non_stock_end_probe() {
      let now = Instant::now();
      let mut probe = Probe::Armed { until: now + ARM_WINDOW, output: PROBE_VOLUME };
      assert!(probe.apply(now + ARM_WINDOW, STOCK).is_none());
      assert!(matches!(probe, Probe::Done { count: 0, .. }));

      let mut probe = Probe::Armed { until: now + ARM_WINDOW, output: PROBE_VOLUME };
      assert_eq!(probe.apply(now, STOCK), Some(PROBE_VOLUME));
      assert!(probe.apply(now, 100.0).is_none());
      assert!(probe.apply(now, STOCK).is_none());
      assert!(matches!(probe, Probe::Done { count: 1, .. }));

      let mut probe = Probe::Idle;
      assert!(probe.apply(now, STOCK).is_none());
   }
}

// v12: independent build mode. No slider hooks, cap patches or upstream
// command substitutions. Both known call sites forward the original ABI.
// Only the explicit SetParticipantGain update can be substituted.
fn minimal_mode() -> bool {
   option_env!("SUNBIRD_VOLUME_BOOST_MINIMAL") == Some("1")
}

type ParticipantGain = unsafe extern "C" fn(*mut u8, f32);
static MINIMAL_UPDATE: OnceLock<ParticipantGain> = OnceLock::new();
static MINIMAL_REPLAY: OnceLock<ParticipantGain> = OnceLock::new();

#[derive(Clone, Copy, Debug, PartialEq)]
enum MinimalMode {
   Stock,
   Boost,
   Half,
   Zero,
}

impl MinimalMode {
   fn name(self) -> &'static str {
      match self {
         Self::Stock => "stock",
         Self::Boost => "boost",
         Self::Half => "half",
         Self::Zero => "zero",
      }
   }

   fn replacement(self) -> Option<f32> {
      match self {
         Self::Stock => None,
         Self::Boost => Some(4.0),
         Self::Half => Some(0.5),
         Self::Zero => Some(0.0),
      }
   }
}

struct MinimalState {
   mode: MinimalMode,
   modified: u64,
   // Ephemeral address equality only. Never dereference a retained address
   // or export it. Not a stable identity; controlled single-target test.
   target: Option<usize>,
}
static MINIMAL: Mutex<MinimalState> = Mutex::new(MinimalState {
   mode: MinimalMode::Stock, modified: 0, target: None,
});

fn minimal_ready() -> bool {
   MINIMAL_UPDATE.get().is_some() && MINIMAL_REPLAY.get().is_some()
}

fn install_minimal(image: &Image<'static>, index_image: &Image<'_>) {
   let evidence_2498 = if crate::volume_scope::shadow_2498_mode() {
      let Some(found) = crate::volume_scope::evidence_2498(image) else { return; };
      Some(found)
   } else { None };
   let found = if let Some(found) = evidence_2498 {
      phoenix_sigs::locate::volume_boost::ParticipantGainCalls {
         update: found.update, replay: found.replay, leaf: found.leaf
      }
   } else {
      match phoenix_sigs::locate::volume_boost::locate_participant_gain_calls(index_image) {
         Ok(found) => found,
         Err(err) => return log::warn!("volume minimal: {err}"),
      }
   };
   for (at, len) in [(found.leaf,32), (found.update,5), (found.replay,5)] {
      if image.read(at,len).is_none() || image.read(at,len) != index_image.read(at,len) {
         return log::warn!("volume minimal: live bytes differ; not installed");
      }
   }
   // SAFETY: locator verifies exact leaf and both scoped calls. The leaf
   // consumes RCX and XMM1, returns no used value, owns no resources.
   let Some(update) = (unsafe { crate::hook_call::<ParticipantGain>(
      image, found.update, minimal_update as *const () as usize, "volume minimal update"
   ) }) else { return };
   let _ = MINIMAL_UPDATE.set(update);
   let Some(replay) = (unsafe { crate::hook_call::<ParticipantGain>(
      image, found.replay, minimal_replay as *const () as usize, "volume minimal replay"
   ) }) else { return };
   let _ = MINIMAL_REPLAY.set(replay);
   if let Some(evidence) = evidence_2498 {
      crate::volume_scope::install_2498(image,evidence);
   } else {
      crate::volume_scope::install(image, found.update, found.replay, found.leaf);
   }
   log::info!("volume minimal: ready; stock UI and caps retained");
}

fn minimal_replacement(state: &mut MinimalState, context: usize, input: f32) -> f32 {
   // No timer. Only near-stock maximum updates may select a context.
   // Preserve all lower values, mute, invalid inputs and other contexts.
   let Some(output) = state.mode.replacement() else { return input };
   if context == 0 || !(1.99..=2.0).contains(&input) { return input; }
   if state.target.is_none() { state.target = Some(context); }
   if state.target != Some(context) { return input; }
   state.modified = state.modified.saturating_add(1);
   output
}

fn minimal_status(state: &MinimalState) -> String {
   format!("mode: {}; target: {}; modified: {}; no timeout",
      state.mode.name(),
      if state.target.is_some() { "selected" } else { "not selected" },
      state.modified)
}

extern "C" fn minimal_update(context: *mut u8, input: f32) {
   let original = MINIMAL_UPDATE.wait();
   if crate::volume_scope::mode() {
      let sent = crate::volume_scope::observe_update(context as usize, input);
      unsafe { original(context,sent) };
      return;
   }
   if !ENABLED.load(Ordering::Acquire) || !minimal_ready() || context.is_null() {
      unsafe { original(context,input) };
      return;
   }
   let sent = {
      let mut state = MINIMAL.lock().unwrap_or_else(|e| e.into_inner());
      if ENABLED.load(Ordering::Acquire) {
         minimal_replacement(&mut state,context as usize,input)
      } else { input }
   };
   record("participant update",input,Some(sent));
   crate::js::native::volume_identity_gain(context as usize, sent, false);
   // SAFETY: scoped native caller provides the live object; leaf simply
   // stores two f32s and returns. Read only the scalar fields already
   // accessed by that leaf during this same call, never a retained pointer.
   unsafe { original(context,sent) };
   // No extra native memory reads: static leaf establishes the store,
   // but the second multiplier and actual PCM result remain unknown.
}

extern "C" fn minimal_replay(context: *mut u8, input: f32) {
   if crate::volume_scope::mode() {
      crate::volume_scope::observe_replay(context as usize,input);
      unsafe { MINIMAL_REPLAY.wait()(context,input) };
      return;
   }
   if ENABLED.load(Ordering::Acquire) && minimal_ready() {
      let same = {
         let state = MINIMAL.lock().unwrap_or_else(|e| e.into_inner());
         state.target == Some(context as usize)
      };
      record(if same {"participant replay selected"} else {"participant replay other"},input,None);
      crate::js::native::volume_identity_gain(context as usize, input, true);
   }
   unsafe { MINIMAL_REPLAY.wait()(context,input) };
}

fn minimal_report(enabled: bool) -> String {
   if crate::volume_scope::active_mode() {
      if !enabled {
         return match crate::volume_scope::cancel() {
            Ok(_) => "scope stopped; manual restoration may still be required".to_owned(),
            Err(err) => err.to_owned(),
         };
      }
      return "scope experiment: use volumeScopeStartPhase and volumeScopeFinish".to_owned();
   }
   if !minimal_ready() { return "unavailable: minimal participant call locators/hooks not ready".to_owned(); }
   if !enabled {
      ENABLED.store(false,Ordering::Release);
      let mut state = MINIMAL.lock().unwrap_or_else(|e| e.into_inner());
      state.mode = MinimalMode::Stock;
      state.target = None;
      state.modified = 0;
      return "minimal disabled; reapply ordinary slider value to restore gain".to_owned();
   }
   let mut trace = TRACE.lock().unwrap_or_else(|e| e.into_inner());
   if !ENABLED.swap(true,Ordering::AcqRel) { trace.clear(); }
   let status = {
      let state = MINIMAL.lock().unwrap_or_else(|e| e.into_inner());
      minimal_status(&state)
   };
   let mut report = format!("minimal v13: stock UI 200; no cap patches\nparticipant update trace: true\nparticipant replay trace: true\nparticipant {status}\n");
   for t in trace.iter() {
      match t.output {
         Some(out) => report.push_str(&format!("#{:04} {}: {:.4} -> {:.4}\n",t.seq,t.stage,t.input,out)),
         None => report.push_str(&format!("#{:04} {}: {:.4}\n",t.seq,t.stage,t.input)),
      }
   }
   report
}

fn minimal_action(action: String) -> String {
   if !minimal_ready() { return "unavailable: minimal hooks not ready".to_owned(); }
   if crate::volume_scope::active_mode() {
      return if matches!(action.as_str(), "cancel" | "stock") {
         match crate::volume_scope::cancel() {
            Ok(_) => "scope stopped; manual restoration may still be required".to_owned(),
            Err(err) => err.to_owned(),
         }
      } else { "scope experiment: use scope console controls; legacy gain substitutions disabled".to_owned() };
   }
   let mut state = MINIMAL.lock().unwrap_or_else(|e| e.into_inner());
   if crate::volume_scope::mode() && !matches!(action.as_str(), "status" | "stock" | "cancel" | "clear") {
      return "shadow build: gain substitutions disabled".to_owned();
   }
   match action.as_str() {
      "status" => minimal_status(&state),
      "stock" | "cancel" => {
         state.mode = MinimalMode::Stock;
         state.modified = 0;
         if action == "cancel" { state.target = None; }
         format!("{}; reapply 199 -> 200 to restore ordinary gain", minimal_status(&state))
      }
      "clear" => {
         // Clear journal only, not selection or mode. Never take TRACE
         // while holding MINIMAL (minimal_report takes the reverse order).
         drop(state);
         TRACE.lock().unwrap_or_else(|e| e.into_inner()).clear();
         "participant trace cleared; mode unchanged".to_owned()
      }
      "boost" | "half" | "zero" | "arm" | "arm-half" | "arm-zero"
         if ENABLED.load(Ordering::Acquire) => {
         state.mode = match action.as_str() {
            "half" | "arm-half" => MinimalMode::Half,
            "zero" | "arm-zero" => MinimalMode::Zero,
            _ => MinimalMode::Boost,
         };
         state.modified = 0;
         format!("{}; reapply 199 -> 200; single target only; cancel before leaving call",
            minimal_status(&state))
      }
      _ => "enable volumeBoostTest first; use stock, boost, half, zero, cancel, clear or status".to_owned(),
   }
}

#[cfg(test)]
mod minimal_tests {
   use super::*;

   fn state() -> MinimalState {
      MinimalState { mode: MinimalMode::Boost, modified: 0, target: None }
   }

   #[test]
   fn persistent_selected_context_and_stock_values() {
      let mut s = state();
      assert_eq!(minimal_replacement(&mut s,1,1.0),1.0);
      assert_eq!(s.target,None);
      assert_eq!(minimal_replacement(&mut s,1,1.995262),4.0);
      assert_eq!(s.target,Some(1));
      assert_eq!(minimal_replacement(&mut s,2,2.0),2.0);
      for _ in 0..100 {
         assert_eq!(minimal_replacement(&mut s,1,1.9815),1.9815);
         assert_eq!(minimal_replacement(&mut s,1,1.995262),4.0);
      }
      assert_eq!(s.modified,101);
   }

   #[test]
   fn mode_switch_and_reselection() {
      let mut s = state();
      assert_eq!(minimal_replacement(&mut s,1,2.0),4.0);
      s.mode = MinimalMode::Stock;
      assert_eq!(minimal_replacement(&mut s,1,2.0),2.0);
      s.mode = MinimalMode::Half;
      assert_eq!(minimal_replacement(&mut s,1,2.0),0.5);
      s.mode = MinimalMode::Zero;
      assert_eq!(minimal_replacement(&mut s,1,2.0),0.0);
      assert_eq!(minimal_replacement(&mut s,2,2.0),2.0);
      s.target = None;
      s.mode = MinimalMode::Boost;
      assert_eq!(minimal_replacement(&mut s,2,2.0),4.0);
      assert_eq!(minimal_replacement(&mut s,1,2.0),2.0);
   }

   #[test]
   fn invalid_and_null_inputs_pass_through() {
      let mut s = state();
      assert_eq!(minimal_replacement(&mut s,0,2.0),2.0);
      assert!(minimal_replacement(&mut s,1,f32::NAN).is_nan());
      assert_eq!(minimal_replacement(&mut s,1,f32::INFINITY),f32::INFINITY);
      assert_eq!(minimal_replacement(&mut s,1,0.0),0.0);
      assert_eq!(s.target,None);
      assert_eq!(s.modified,0);
   }
}
