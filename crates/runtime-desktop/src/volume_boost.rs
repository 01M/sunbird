//! Opt-in, local experiment, not a plugin API. Install before Phoenix threads.

use std::{collections::VecDeque, sync::{Mutex, OnceLock, atomic::{AtomicBool, AtomicU64, Ordering}}};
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

pub fn install(image: &Image<'static>, ix: &crate::located::LazyIndex<'_>) {
   // Cargo tracks option_env!. Normal builds install no experimental hooks.
   if option_env!("SUNBIRD_VOLUME_BOOST_TEST") != Some("1") { return; }
   let found = match phoenix_sigs::locate::volume_boost::locate(ix.image()) {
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
   install_diagnostics(image, ix.image());
   install_user_diagnostics(image, ix.image());
   log::info!("volume boost test: ready (disabled; max {LIMIT})");
}

fn ready() -> bool {
   INVERSE.get().is_some() && MATH.get().is_some() && SLIDER.get().is_some()
}

// Only the trusted developer console calls this. Reset boosted users to
// <=200 before disabling. This prototype does not implement persistence.
pub fn set_test(enabled: bool) -> String {
    if !ready() {
        return "unavailable: test build or both hooks not ready".to_owned();
    }
    if !enabled {
        ENABLED.store(false, Ordering::Release);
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
