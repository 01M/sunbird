//! `phoenix.native`, for reversing Discord from the debug console: pattern
//! scans, string and code cross references, disassembly, fault-free memory
//! reads, and live hooks that log each call's arguments to `/events`.
//!
//! Only the console's `phoenix` gets it, never a plugin's. Addresses inside
//! Discord.exe print as RVAs like `+0x6fc5220`, the same numbers `sigscan`
//! prints at the file's base, and either form is accepted back.

use phoenix_hook::{
   image::Image,
   pattern::Pattern,
   x86,
};
use rquickjs::{
   Ctx,
   Exception,
   Function,
   Object,
   Value,
   function::Opt,
};
use serde::Serialize;

use crate::{
   X86_CODE,
   os::{
      DesktopOs,
      Os,
   },
};

const MAX_LIST: usize = 64;

fn image() -> Option<&'static Image<'static>> {
   phoenix_runtime::state().map(|state| &state.image)
}

fn base() -> usize {
   image().map_or(0, Os::image_base)
}

/// `+rva` inside Discord.exe, else the absolute address.
fn place(addr: usize) -> String {
   let inside =
      image().is_some_and(|image| image.segments.iter().any(|segment| segment.contains(addr)));
   if inside {
      format!("+{:#x}", addr - base())
   } else {
      format!("{addr:#x}")
   }
}

/// Reads `+rva`, an absolute hex address, or a number. Hex below the image
/// base is an RVA too.
fn parse(ctx: &Ctx<'_>, value: &Value<'_>) -> rquickjs::Result<usize> {
   let bad = || Exception::throw_type(ctx, "an address is a number, \"0x…\" or \"+0x…\" (an RVA)");
   if let Some(number) = value.as_number() {
      #[expect(
         clippy::cast_possible_truncation,
         clippy::cast_sign_loss,
         reason = "user-space addresses fit in 47 bits, which f64 holds exactly"
      )]
      return if number >= 0.0 {
         Ok(number as usize)
      } else {
         Err(bad())
      };
   }
   let text = value.as_string().ok_or_else(bad)?.to_string()?;
   let (rva, digits) = text
      .strip_prefix('+')
      .map_or((false, text.as_str()), |rest| (true, rest));
   let digits = digits.trim_start_matches("0x");
   let value = usize::from_str_radix(digits, 16).map_err(|_| bad())?;
   let base = base();
   Ok(if rva || value < base {
      base + value
   } else {
      value
   })
}

fn json<'js>(ctx: &Ctx<'js>, value: &impl Serialize) -> rquickjs::Result<Value<'js>> {
   let text = serde_json::to_string(value)
      .map_err(|err| Exception::throw_internal(ctx, &err.to_string()))?;
   ctx.json_parse(text)
}

fn hex(bytes: &[u8]) -> String {
   bytes
      .iter()
      .map(|byte| format!("{byte:02x}"))
      .collect::<Vec<_>>()
      .join(" ")
}

#[derive(Serialize)]
struct Site {
   at:   String,
   #[serde(rename = "fn")]
   func: String,
   text: String,
}

impl From<&x86::CodeRef> for Site {
   fn from(site: &x86::CodeRef) -> Self {
      Self {
         at:   place(site.line.addr),
         func: place(site.function),
         text: site.line.text.clone(),
      }
   }
}

/// Code references targeting `addr`, using x86-64 or arm64 decoding.
fn code_refs(image: &Image<'_>, addr: usize, literal: bool) -> Vec<Site> {
   if X86_CODE {
      let refs = if literal {
         x86::literal_loads(image, addr)
      } else {
         x86::code_refs(image, addr..addr + 1)
      };
      return refs.iter().take(MAX_LIST).map(Site::from).collect();
   }
   let range = addr..addr + 1;
   phoenix_hook::arm64::code_refs(image, std::slice::from_ref(&range))
      .into_iter()
      .take(MAX_LIST)
      .map(|(site, _)| {
         let func = image.function_containing(site).unwrap_or(site);
         let text = image
            .read(site, 4)
            .and_then(|bytes| phoenix_hook::arm64::disasm(bytes, site, 1).into_iter().next())
            .map_or_else(String::new, |(_, text)| text);
         Site {
            at:   place(site),
            func: place(func),
            text,
         }
      })
      .collect()
}

/// The console's `phoenix.native`.
#[expect(clippy::too_many_lines, reason = "one setter per method, each short")]
pub fn object<'js>(ctx: &Ctx<'js>) -> rquickjs::Result<Object<'js>> {
   let native = Object::new(ctx.clone())?;
   native.set("base", format!("{:#x}", base()))?;
   #[cfg(all(windows, target_arch = "x86_64"))]
   native.set("volumeBoostTest", Function::new(ctx.clone(), crate::volume_boost::set_test)?)?;
   #[cfg(all(windows, target_arch = "x86_64"))]
   native.set("volumeBoostProbe", Function::new(ctx.clone(), crate::volume_boost::audio_probe)?)?;
   native.set(
      "scan",
      Function::new(ctx.clone(), |ctx: Ctx<'js>, pattern: String| {
         let image = image().ok_or_else(|| Exception::throw_internal(&ctx, "not started"))?;
         let pattern = Pattern::leak(pattern).ok_or_else(|| {
            Exception::throw_type(&ctx, "pattern tokens are two hex digits or ??")
         })?;
         Ok::<_, rquickjs::Error>(
            image
               .scan(pattern)
               .into_iter()
               .take(MAX_LIST)
               .map(place)
               .collect::<Vec<_>>(),
         )
      })?,
   )?;
   native.set(
      "strings",
      Function::new(ctx.clone(), |ctx: Ctx<'js>, text: String| {
         #[derive(Serialize)]
         struct Found {
            at:    String,
            loads: Vec<Site>,
         }
         let image = image().ok_or_else(|| Exception::throw_internal(&ctx, "not started"))?;
         let found = image
            .find_bytes(text.as_bytes())
            .into_iter()
            .take(16)
            .map(|at| {
               Found {
                  at:    place(at),
                  loads: code_refs(image, at, true),
               }
            })
            .collect::<Vec<_>>();
         json(&ctx, &found)
      })?,
   )?;
   native.set(
      "refs",
      Function::new(ctx.clone(), |ctx: Ctx<'js>, addr: Value<'js>| {
         #[derive(Serialize)]
         struct Refs {
            code:     Vec<Site>,
            pointers: Vec<String>,
         }
         let image = image().ok_or_else(|| Exception::throw_internal(&ctx, "not started"))?;
         let addr = parse(&ctx, &addr)?;
         let refs = Refs {
            code:     code_refs(image, addr, false),
            pointers: image
               .pointers_to(addr)
               .into_iter()
               .take(MAX_LIST)
               .map(place)
               .collect(),
         };
         json(&ctx, &refs)
      })?,
   )?;
   native.set(
      "fn",
      Function::new(ctx.clone(), |ctx: Ctx<'js>, addr: Value<'js>| {
         let image = image().ok_or_else(|| Exception::throw_internal(&ctx, "not started"))?;
         let addr = parse(&ctx, &addr)?;
         Ok::<_, rquickjs::Error>(
            image
               .function_bounds(addr)
               .map(|(start, end)| vec![place(start), place(end)]),
         )
      })?,
   )?;
   native.set(
      "dis",
      Function::new(
         ctx.clone(),
         |ctx: Ctx<'js>, addr: Value<'js>, count: Opt<usize>| {
            let addr = parse(&ctx, &addr)?;
            let count = count.0.unwrap_or(20).min(500);
            if !X86_CODE {
               let code = Os::read_memory(addr, count * 4).unwrap_or_default();
               return Ok::<_, rquickjs::Error>(
                  phoenix_hook::arm64::disasm(&code, addr, count)
                     .into_iter()
                     .map(|(at, text)| format!("{}  {text}", place(at)))
                     .collect::<Vec<_>>(),
               );
            }
            let code = Os::read_memory(addr, count * 16).unwrap_or_default();
            Ok::<_, rquickjs::Error>(
               x86::disasm(&code, addr, count)
                  .into_iter()
                  .map(|line| format!("{}  {}", place(line.addr), line.text))
                  .collect::<Vec<_>>(),
            )
         },
      )?,
   )?;
   native.set(
      "read",
      Function::new(
         ctx.clone(),
         |ctx: Ctx<'js>, addr: Value<'js>, len: Opt<usize>| {
            let addr = parse(&ctx, &addr)?;
            Ok::<_, rquickjs::Error>(
               Os::read_memory(addr, len.0.unwrap_or(64).min(4096)).map(|bytes| hex(&bytes)),
            )
         },
      )?,
   )?;
   native.set(
      "readU64",
      Function::new(ctx.clone(), |ctx: Ctx<'js>, addr: Value<'js>| {
         let addr = parse(&ctx, &addr)?;
         Ok::<_, rquickjs::Error>(
            Os::read_memory(addr, 8)
               .and_then(|bytes| Some(u64::from_le_bytes(bytes.try_into().ok()?)))
               .map(|value| format!("{value:#x}")),
         )
      })?,
   )?;
   native.set(
      "readStr",
      Function::new(
         ctx.clone(),
         |ctx: Ctx<'js>, addr: Value<'js>, len: usize| {
            let addr = parse(&ctx, &addr)?;
            Ok::<_, rquickjs::Error>(
               Os::read_memory(addr, len.min(1 << 16))
                  .map(|bytes| String::from_utf8_lossy(&bytes).into_owned()),
            )
         },
      )?,
   )?;
   native.set(
      "hook",
      Function::new(
         ctx.clone(),
         |ctx: Ctx<'js>, addr: Value<'js>, limit: Opt<u64>| {
            let image = image().ok_or_else(|| Exception::throw_internal(&ctx, "not started"))?;
            let addr = parse(&ctx, &addr)?;
            observe::hook(image, addr, limit.0.unwrap_or(50))
               .map_err(|err| Exception::throw_message(&ctx, &err))
         },
      )?,
   )?;
   #[cfg(all(windows, target_arch = "x86_64"))]
   if option_env!("SUNBIRD_VOLUME_IDENTITY_TRACE") == Some("1") {
      native.set("volumeIdentityRevision", 3)?;
      native.set(
         "volumeIdentityExpect",
         Function::new(ctx.clone(), |ctx: Ctx<'js>, a: String, b: String| {
            observe::identity_expect(&a, &b)
               .map_err(|err| Exception::throw_type(&ctx, err))
         })?,
      )?;
      native.set(
         "volumeIdentityHook",
         Function::new(ctx.clone(), |ctx: Ctx<'js>, addr: Value<'js>, limit: u64, stage: String| {
            let image = image().ok_or_else(|| Exception::throw_internal(&ctx, "not started"))?;
            let addr = parse(&ctx, &addr)?;
            let mode = match stage.as_str() {
               "map" => 1,
               "constructor" => 2,
               "dispatch" => 3,
               "lookup" => 4,
               _ => return Err(Exception::throw_type(&ctx, "expected map, constructor, dispatch or lookup")),
            };
            observe::hook_identity(image, addr, limit.min(64), mode)
               .map_err(|err| Exception::throw_message(&ctx, &err))
         })?,
      )?;
   }
   #[cfg(all(windows, target_arch = "x86_64"))]
   if crate::volume_scope::mode() {
      native.set("volumeScopeRevision", 1)?;
      if crate::volume_scope::shadow_2498_mode() {
         native.set("volumeScope2498ShadowRevision", 1)?;
         native.set("volumeScope2498ShadowReady", Function::new(ctx.clone(), || {
            crate::volume_scope::shadow_2498_ready()
         })?)?;
      }
      if crate::volume_scope::lifecycle_mode() {
         native.set("volumeScopeLifecycleRevision", 1)?;
         native.set("volumeScopeLifecycleReady", Function::new(ctx.clone(), || {
            crate::volume_scope::lifecycle_ready()
         })?)?;
      }
      if crate::volume_scope::active_mode() {
         native.set("volumeScopeActiveRevision", 1)?;
         if crate::volume_scope::active_2498_mode() {
            native.set("volumeScope2498ActiveRevision", 1)?;
         }
         native.set("volumeScopeSnapshotRevision", 1)?;
         native.set("volumeScopeSnapshot", Function::new(ctx.clone(), |ctx: Ctx<'js>| {
            crate::volume_scope::snapshot().map_err(|err| Exception::throw_type(&ctx,err))
         })?)?;
         native.set("volumeScopeStartPhase", Function::new(ctx.clone(), |ctx: Ctx<'js>, a: String, b: String, phase: String| {
            crate::volume_scope::start_phase(&a,&b,&phase).map_err(|err| Exception::throw_type(&ctx,err))
         })?)?;
      }
      native.set("volumeScopeStart", Function::new(ctx.clone(), |ctx: Ctx<'js>, a: String, b: String| {
         crate::volume_scope::start(&a,&b).map_err(|err| Exception::throw_type(&ctx,err))
      })?)?;
      native.set("volumeScopeFinish", Function::new(ctx.clone(), |ctx: Ctx<'js>| {
         crate::volume_scope::finish().map_err(|err| Exception::throw_type(&ctx,err))
      })?)?;
      native.set("volumeScopeCancel", Function::new(ctx.clone(), |ctx: Ctx<'js>| {
         crate::volume_scope::cancel().map_err(|err| Exception::throw_type(&ctx,err))
      })?)?;
   }
   #[cfg(all(windows, target_arch = "x86_64"))]
   if option_env!("SUNBIRD_VOLUME_COMMAND_READ_PROBE") == Some("1")
      && crate::volume_scope::shadow_2498_mode()
      && !crate::volume_scope::active_mode()
      && !crate::volume_scope::lifecycle_mode() {
      native.set("volumeCommandReadRevision", 1)?;
      native.set("volumeCommandRead", Function::new(ctx.clone(), |ctx: Ctx<'js>, account: String, user: String| {
         if !crate::volume_scope::shadow_2498_ready() {
            return Err(Exception::throw_type(&ctx, "2498 shadow not ready"));
         }
         crate::client_commands::volume_read_probe(&account, &user)
            .map_err(|err| Exception::throw_type(&ctx, err))
      })?)?;
   }
   native.set(
      "unhook",
      Function::new(ctx.clone(), |ctx: Ctx<'js>, id: usize| {
         observe::unhook(id).map_err(|err| Exception::throw_message(&ctx, &err))
      })?,
   )?;
   native.set(
      "hooks",
      Function::new(ctx.clone(), |ctx: Ctx<'js>| json(&ctx, &observe::list()))?,
   )?;
   Ok(native)
}

// Only the existing scoped minimal call hooks invoke this diagnostic.
// It never reads or retains the audio object.
#[cfg(all(windows, target_arch = "x86_64"))]
pub(crate) fn volume_identity_gain(context: usize, gain: f32, replay: bool) {
   if option_env!("SUNBIRD_VOLUME_IDENTITY_TRACE") == Some("1") {
      observe::identity_gain(context, gain, replay);
   }
}

/// `phoenix.native.hook`, on `phoenix_hook`'s `observe` stubs, which save the
/// argument registers.
#[cfg(any(x86_desktop, target_os = "macos", all(windows, target_arch = "aarch64")))]
mod observe {
   use std::{
      cell::Cell,
      collections::hash_map::RandomState,
      hash::BuildHasher,
      panic::{
         self,
         AssertUnwindSafe,
      },
      sync::{
         Mutex,
         OnceLock,
         PoisonError,
         atomic::{
            AtomicU64,
            AtomicUsize,
            Ordering,
         },
      },
   };

   #[cfg(target_arch = "aarch64")]
   use phoenix_hook::arm64::{
      Regs,
      observe,
   };
   use phoenix_hook::{
      Observed,
      image::Image,
   };
   #[cfg(x86_desktop)]
   use phoenix_hook::x86::{
      Regs,
      observe,
   };
   use serde::Serialize;

   use super::{
      hex,
      place,
   };
   use crate::os::{
      DesktopOs,
      Os,
   };

   const MAX_HOOKS: usize = 32;
   const PEEK: usize = 16;

   /// A native event for the debug event log.
   #[derive(Serialize)]
   #[serde(tag = "source", rename_all = "camelCase")]
   enum Trace {
      /// A call into a function `phoenix.native.hook` observes.
      Native(Hit),
      VolumeIdentity(IdentityHit),
   }

   // Research-only bounded snapshots. RandomState lives for this process,
   // so equality labels do not disclose the original ID or persist across
   // client restarts. Hash collisions remain possible.
   static IDENTITY_SALT: OnceLock<RandomState> = OnceLock::new();
   static IDENTITY_SEQ: AtomicU64 = AtomicU64::new(1);

   // Diagnostic-only expectation; never exported to the journal.
   type ExpectedIds = (u64, u64, std::time::Instant);
   static IDENTITY_EXPECTED: Mutex<Option<ExpectedIds>> = Mutex::new(None);

   fn canonical_id(bytes: &[u8]) -> Option<u64> {
      if bytes.is_empty() || bytes.len() > 20 || bytes[0] == b'0'
         || !bytes.iter().all(u8::is_ascii_digit) {
         return None;
      }
      std::str::from_utf8(bytes).ok()?.parse::<u64>().ok()
   }

   fn compare_id(value: u64, a: u64, b: u64) -> &'static str {
      if value == a { "A" } else if value == b { "B" } else { "other" }
   }

   pub(super) fn identity_expect(a: &str, b: &str) -> Result<bool, &'static str> {
      let mut state = IDENTITY_EXPECTED.lock().map_err(|_| "identity expectation lock poisoned")?;
      *state = None;
      if a.is_empty() && b.is_empty() { return Ok(true); }
      let a = canonical_id(a.as_bytes()).ok_or("invalid expected ID A")?;
      let b = canonical_id(b.as_bytes()).ok_or("invalid expected ID B")?;
      if a == b { return Err("expected IDs must be distinct"); }
      *state = Some((a, b, std::time::Instant::now() + std::time::Duration::from_secs(180)));
      Ok(true)
   }

   fn expected_label(value: u64) -> Option<&'static str> {
      let mut state = IDENTITY_EXPECTED.lock().ok()?;
      let (a, b, expires) = (*state)?;
      if std::time::Instant::now() >= expires {
         *state = None;
         return None;
      }
      Some(compare_id(value, a, b))
   }

   fn number_alias(value: u64) -> String {
      let salt = IDENTITY_SALT.get_or_init(RandomState::new);
      format!("N{:016x}", salt.hash_one(("number", value)))
   }

   #[derive(Serialize)]
   struct KeyShape {
      length: usize,
      decimal: bool,
      bytes_alias: String,
      number_alias: Option<String>,
      expected_match: Option<&'static str>,
   }

   fn key_shape(bytes: &[u8]) -> Option<KeyShape> {
      if bytes.is_empty() || bytes.len() > 128 {
         return None;
      }
      let decimal = bytes.iter().all(u8::is_ascii_digit);
      let number_alias = if decimal {
         std::str::from_utf8(bytes).ok().and_then(|s| s.parse::<u64>().ok()).map(number_alias)
      } else {
         None
      };
      let salt = IDENTITY_SALT.get_or_init(RandomState::new);
      Some(KeyShape {
         length: bytes.len(),
         decimal,
         bytes_alias: format!("B{:016x}", salt.hash_one(("bytes", bytes))),
         number_alias,
         expected_match: canonical_id(bytes).and_then(expected_label),
      })
   }

   fn bounded_read(addr: u64, len: u64) -> Option<Vec<u8>> {
      if !(1..=128).contains(&len) || addr < 0x1_0000
         || addr.checked_add(len)? > 0x8000_0000_0000 {
         return None;
      }
      let len = usize::try_from(len).ok()?;
      let bytes = Os::read_memory(usize::try_from(addr).ok()?, len)?;
      (bytes.len() == len).then_some(bytes)
   }

   fn word_at(bytes: &[u8], offset: usize) -> Option<u64> {
      Some(u64::from_le_bytes(bytes.get(offset..offset + 8)?.try_into().ok()?))
   }

   fn read_key(addr: u64, len: u64) -> Option<KeyShape> {
      key_shape(&bounded_read(addr, len)?)
   }

   fn scoped_alias(domain: &str, value: u64) -> String {
      let salt = IDENTITY_SALT.get_or_init(RandomState::new);
      format!("{:016x}", salt.hash_one((domain, value)))
   }

   fn thread_alias() -> String {
      scoped_alias("thread", u64::from(Os::current_thread_id()))
   }

   // Check the known return address before spending the capture budget.
   // Mode 3 also checks the nested command tag before spending a slot.
   fn identity_caller_matches(mode: usize, rva: Option<usize>) -> bool {
      match (mode, rva) {
         (1, Some(0x59cc243 | 0x59cc957)) => true,
         (2, Some(0x8b2b8c6)) => true,
         (3, Some(0xb5b65eb)) => true,
         (4, Some(0xfae9893)) => true,
         _ => false,
      }
   }

   #[derive(Serialize)]
   struct IdentityHit {
      hook: usize,
      seq: u64,
      at: String,
      caller: String,
      stage: &'static str,
      map_key: Option<String>,
      key: Option<KeyShape>,
      value: Option<f32>,
      thread_alias: String,
      connection_alias: Option<String>,
      handle_alias: Option<String>,
      object_alias: Option<String>,
      expected_match: Option<&'static str>,
   }

   fn identity_hit(id: usize, mode: usize, at: String, regs: &Regs) {
      let caller = usize::try_from(regs.ret).map_or_else(|_| String::new(), place);
      let args = regs.args();
      let mut connection_alias = None;
      let mut handle_alias = None;
      let (stage, map_key, key, value) = match mode {
         1 if matches!(caller.as_str(), "+0x59cc243" | "+0x59cc957") => {
            let value = bounded_read(args[3], 4)
               .and_then(|b| Some(f32::from_le_bytes(b.try_into().ok()?)))
               .filter(|v| v.is_finite());
            (if caller == "+0x59cc243" { "map-default" } else { "map-stream" },
             Some(number_alias(args[1])), None, value)
         },
         2 if caller == "+0x8b2b8c6" => {
            ("constructor", None, read_key(args[1], args[2]), None)
         },
         3 if caller == "+0xb5b65eb" => {
            // Nested tag 0xb, followed by {capacity, pointer, length}, then f32.
            let Some(b) = bounded_read(args[2], 40) else { return };
            if word_at(&b, 0) != Some(11) { return; }
            let key = (|| {
               let cap = word_at(&b, 8)?;
               let ptr = word_at(&b, 16)?;
               let len = word_at(&b, 24)?;
               if cap < len { return None; }
               read_key(ptr, len)
            })();
            let value = b.get(32..36).and_then(|v| Some(f32::from_le_bytes(v.try_into().ok()?)))
               .filter(|v| v.is_finite());
            connection_alias = Some(scoped_alias("connection", args[1]));
            ("participant-dispatch", None, key, value)
         },
         4 if caller == "+0xfae9893" => {
            // The caller loads EDX, so only the low 32 bits are meaningful.
            handle_alias = Some(scoped_alias("media-handle", args[1] & 0xffff_ffff));
            ("audio-lookup", None, None, None)
         },
         _ => return,
      };
      let expected_match = if mode == 1 { expected_label(args[1]) } else {
         key.as_ref().and_then(|k| k.expected_match)
      };
      phoenix_runtime::remote::record(&Trace::VolumeIdentity(IdentityHit {
         hook: id,
         seq: IDENTITY_SEQ.fetch_add(1, Ordering::Relaxed),
         at, caller, stage, map_key, key, value,
         thread_alias: thread_alias(), connection_alias, handle_alias, object_alias: None,
         expected_match,
      }));
   }

   #[cfg(all(windows, target_arch = "x86_64"))]
   pub(super) fn identity_gain(context: usize, gain: f32, replay: bool) {
      // The dispatcher observer controls the diagnostic lifetime. Independent
      // leaf budget avoids consuming a command slot, and no raw address leaves
      // this callback. Same-thread ordering is evidence, not a causal token.
      let _ = panic::catch_unwind(AssertUnwindSafe(|| {
         for (id, slot) in SLOTS.iter().enumerate() {
            if slot.identity.load(Ordering::Relaxed) != 3 { continue; }
            let limit = slot.limit.load(Ordering::Relaxed);
            if limit == 0 || slot.leaf_hits.fetch_add(1, Ordering::Relaxed) >= limit { continue; }
            phoenix_runtime::remote::record(&Trace::VolumeIdentity(IdentityHit {
               hook: id,
               seq: IDENTITY_SEQ.fetch_add(1, Ordering::Relaxed),
               at: if replay { "+0xfaeaf30" } else { "+0xfae98a3" }.to_owned(),
               caller: String::new(),
               stage: if replay { "gain-replay" } else { "gain-update" },
               map_key: None, key: None, value: gain.is_finite().then_some(gain),
               thread_alias: thread_alias(), connection_alias: None, handle_alias: None,
               object_alias: Some(scoped_alias("audio-object", context as u64)),
               expected_match: None,
            }));
            break;
         }
      }));
   }

   #[cfg(test)]
   mod volume_identity_tests {
      use super::*;

      #[test]
      fn decimal_keys_match_numeric_aliases_without_exporting_id() {
         let key = key_shape(b"1234567890123456789").unwrap();
         assert_eq!(key.length, 19);
         assert!(key.decimal);
         assert_eq!(key.number_alias, Some(number_alias(1234567890123456789)));
         assert_ne!(key.bytes_alias, key_shape(b"1234567890123456790").unwrap().bytes_alias);
      }

      #[test]
      fn canonical_decimal_identity_and_exact_comparison() {
         let a = canonical_id(b"1234567890123456789").unwrap();
         let b = canonical_id(b"1234567890123456790").unwrap();
         assert_eq!(compare_id(a, a, b), "A");
         assert_eq!(compare_id(b, a, b), "B");
         assert_eq!(compare_id(1, a, b), "other");
         assert_eq!(canonical_id(b"18446744073709551615"), Some(u64::MAX));
         for bad in ["", "0", "01", "+1", "-1", " 1", "1 ", "18446744073709551616", "1e18"] {
            assert!(canonical_id(bad.as_bytes()).is_none(), "{bad}");
         }
      }

      #[test]
      fn scoped_identity_callers() {
         assert!(identity_caller_matches(1, Some(0x59cc243)));
         assert!(identity_caller_matches(1, Some(0x59cc957)));
         assert!(identity_caller_matches(2, Some(0x8b2b8c6)));
         assert!(identity_caller_matches(3, Some(0xb5b65eb)));
         assert!(identity_caller_matches(4, Some(0xfae9893)));
         assert!(!identity_caller_matches(3, Some(0xfae81cf)));
         assert!(!identity_caller_matches(4, Some(0xfaeaf35)));
         assert!(!identity_caller_matches(3, None));
      }

      #[test]
      fn non_decimal_and_bounds() {
         assert!(key_shape(&[]).is_none());
         assert!(key_shape(&[b'a'; 129]).is_none());
         let key = key_shape(b"voice:sample").unwrap();
         assert!(!key.decimal);
         assert!(key.number_alias.is_none());
         assert!(key_shape(b"999999999999999999999999999999").unwrap().number_alias.is_none());
         assert!(bounded_read(0, 16).is_none());
         assert!(bounded_read(u64::MAX, 8).is_none());
      }
   }

   /// One call into a hooked function, as `/events` shows it.
   #[derive(Serialize)]
   pub struct Hit {
      hook:   usize,
      at:     String,
      /// The first four integer argument registers.
      args:   [String; 4],
      /// The first bytes behind each argument that points at readable memory.
      peek:   [Option<String>; 4],
      caller: String,
      thread: u32,
   }

   #[derive(Serialize)]
   pub struct Listed {
      id:   usize,
      at:   String,
      hits: u64,
      total_hits: u64,
      leaf_hits: u64,
   }

   struct Slot {
      addr:  AtomicUsize,
      hits:  AtomicU64,
      total_hits: AtomicU64,
      leaf_hits: AtomicU64,
      limit: AtomicU64,
      identity: AtomicUsize,
   }

   static SLOTS: [Slot; MAX_HOOKS] = [const {
      Slot {
         addr:  AtomicUsize::new(0),
         hits:  AtomicU64::new(0),
         total_hits: AtomicU64::new(0),
         leaf_hits: AtomicU64::new(0),
         limit: AtomicU64::new(0),
         identity: AtomicUsize::new(0),
      }
   }; MAX_HOOKS];
   static OBSERVED: Mutex<[Option<Observed>; MAX_HOOKS]> = Mutex::new([const { None }; MAX_HOOKS]);

   /// Observes the function at `addr`, logging its first `limit` calls.
   /// Returns the hook's id.
   pub fn hook(image: &Image<'static>, addr: usize, limit: u64) -> Result<usize, String> {
      hook_identity(image, addr, limit, 0)
   }

   // The special modes are build-2383 diagnostic entry points only.
   // The capture script checks the exact executable hash and call edges.
   // Never use these RVAs as a production locator or on another binary.
   pub fn hook_identity(image: &Image<'static>, addr: usize, limit: u64, mode: usize) -> Result<usize, String> {
      if mode != 0 {
         let expected = match mode {
            1 => 0x6067f70,
            2 => 0x86b2a10,
            3 => 0xfae7210,
            4 => 0xfbfb830,
            _ => return Err("unknown identity observation mode".to_owned()),
         };
         if !cfg!(all(windows, target_arch = "x86_64"))
            || option_env!("SUNBIRD_VOLUME_IDENTITY_TRACE") != Some("1")
            || addr.checked_sub(super::base()) != Some(expected)
            || !(1..=64).contains(&limit) {
            return Err("unsupported identity observation site or limit".to_owned());
         }
      }
      let mut observed = OBSERVED.lock().unwrap_or_else(PoisonError::into_inner);
      if let Some(id) = observed
         .iter()
         .position(|hook| hook.as_ref().is_some_and(|hook| hook.addr() == addr))
      {
         return Err(format!("{} is hooked already as {id}", place(addr)));
      }
      let id = observed
         .iter()
         .position(Option::is_none)
         .ok_or_else(|| format!("{MAX_HOOKS} hooks at most, unhook one first"))?;
      let slot = &SLOTS[id];
      slot.addr.store(addr, Ordering::Relaxed);
      slot.hits.store(0, Ordering::Relaxed);
      slot.total_hits.store(0, Ordering::Relaxed);
      slot.leaf_hits.store(0, Ordering::Relaxed);
      slot.identity.store(mode, Ordering::Relaxed);
      slot.limit.store(limit, Ordering::Relaxed);
      // SAFETY: the debug console's user picks a function start. A wrong pick
      // can crash Discord, which a reversing tool accepts.
      let hook = match unsafe { observe(image, addr, on_hit, id) } {
         Ok(hook) => hook,
         Err(err) => {
            slot.limit.store(0, Ordering::Relaxed);
            slot.identity.store(0, Ordering::Relaxed);
            return Err(err.to_string());
         },
      };
      observed[id] = Some(hook);
      drop(observed);
      log::info!("native: hooked {} as {id}", place(addr));
      Ok(id)
   }

   pub fn unhook(id: usize) -> Result<bool, String> {
      let mut observed = OBSERVED.lock().unwrap_or_else(PoisonError::into_inner);
      let Some(hook) = observed.get_mut(id).and_then(Option::take) else {
         return Ok(false);
      };
      drop(observed);
      SLOTS[id].limit.store(0, Ordering::Relaxed);
      // SAFETY: as for `hook`.
      unsafe { hook.remove() }.map_err(|err| err.to_string())?;
      Ok(true)
   }

   pub fn list() -> Vec<Listed> {
      let observed = OBSERVED.lock().unwrap_or_else(PoisonError::into_inner);
      observed
         .iter()
         .enumerate()
         .filter_map(|(id, hook)| {
            let hook = hook.as_ref()?;
            Some(Listed {
               id,
               at: place(hook.addr()),
               hits: SLOTS[id].hits.load(Ordering::Relaxed),
               total_hits: SLOTS[id].total_hits.load(Ordering::Relaxed),
               leaf_hits: SLOTS[id].leaf_hits.load(Ordering::Relaxed),
            })
         })
         .collect()
   }

   extern "C" fn on_hit(id: usize, regs: &Regs) {
      thread_local! {
         static BUSY: Cell<bool> = const { Cell::new(false) };
      }
      // Recording allocates and locks, which can reach the hooked function
      // again.
      if BUSY.try_with(|busy| busy.replace(true)).unwrap_or(true) {
         return;
      }
      let _ = panic::catch_unwind(AssertUnwindSafe(|| record(id, regs)));
      let _ = BUSY.try_with(|busy| busy.set(false));
   }

   fn record(id: usize, regs: &Regs) {
      let Some(slot) = SLOTS.get(id) else {
         return;
      };
      slot.total_hits.fetch_add(1, Ordering::Relaxed);
      let limit = slot.limit.load(Ordering::Relaxed);
      if limit == 0 { return; }
      let mode = slot.identity.load(Ordering::Relaxed);
      if mode != 0 {
         // Once full, skip all additional reads. Only matching events consume
         // the bounded budget, so unrelated traffic cannot starve the trace.
         if slot.hits.load(Ordering::Relaxed) >= limit { return; }
         let caller = usize::try_from(regs.ret).ok().and_then(|ret| ret.checked_sub(super::base()));
         if !identity_caller_matches(mode, caller) { return; }
         if mode == 3 {
            let tag = bounded_read(regs.args()[2], 8).and_then(|b| word_at(&b, 0));
            if tag != Some(11) { return; }
         }
      }
      if slot.hits.fetch_add(1, Ordering::Relaxed) >= limit { return; }
      if mode != 0 {
         identity_hit(id, mode, place(slot.addr.load(Ordering::Relaxed)), regs);
         return;
      }
      let args = regs.args();
      let peek = |value: u64| {
         usize::try_from(value)
            .ok()
            .filter(|addr| (0x1_0000..0x8000_0000_0000).contains(addr))
            .and_then(|addr| Os::read_memory(addr, PEEK))
            .map(|bytes| hex(&bytes))
      };
      phoenix_runtime::remote::record(&Trace::Native(Hit {
         hook:   id,
         at:     place(slot.addr.load(Ordering::Relaxed)),
         args:   args.map(|arg| format!("{arg:#x}")),
         peek:   args.map(peek),
         caller: usize::try_from(regs.ret).map_or_else(|_| format!("{:#x}", regs.ret), place),
         thread: Os::current_thread_id(),
      }));
   }
}

/// `phoenix.native.hook` where `phoenix_hook` has no `observe` stub.
#[cfg(not(any(x86_desktop, target_os = "macos", all(windows, target_arch = "aarch64"))))]
mod observe {
   use phoenix_hook::image::Image;

   pub fn hook(_image: &Image<'static>, _addr: usize, _limit: u64) -> Result<usize, String> {
      Err("phoenix.native.hook is Windows-only for now".to_owned())
   }

   #[expect(clippy::unnecessary_wraps, reason = "matches the Windows signature")]
   pub const fn unhook(_id: usize) -> Result<bool, String> {
      Ok(false)
   }

   pub const fn list() -> [(); 0] {
      []
   }
}
