//! `phoenix.native.load` and `call`: a plugin's own native library.
//!
//! The library runs with everything Sunbird reaches, so a plugin declaring
//! `native` gets it only after the user accepts it in a dialog, and keeps it
//! until it is uninstalled or installed again.
//!
//! A library exports `sunbird_native_init(*const Api) -> i32` (0 on success),
//! optionally `sunbird_native_unload()`, and the functions `call` names as
//! [`Call`]. Libraries stay mapped once loaded (a thread may still run their
//! code), so a reload calls `init` again on the same image.

use std::{
   collections::{
      BTreeSet,
      HashMap,
   },
   ffi::{
      CString,
      c_void,
   },
   path::{
      Path,
      PathBuf,
   },
   sync::{
      Mutex,
      PoisonError,
   },
};

use rquickjs::{
   Ctx,
   Exception,
   Function,
   Object,
};
use sha2::Digest;

use crate::{
   ChoiceSpec,
   js::background::{
      Settlement,
      in_background,
   },
   permissions::{
      Permission,
      Permissions,
   },
};

/// Bumped when [`Api`] changes in a way an older library would misread.
pub const ABI_VERSION: u32 = 1;

/// What `sunbird_native_init` receives. `context` goes back into `hook` and
/// `unhook`, so Sunbird knows which plugin's library hooked what.
#[repr(C)]
pub struct Api {
   pub version: u32,
   pub context: usize,
   /// Logs `text` (UTF-8, `len` bytes) as the plugin: 0 error, 1 warn, 2 info,
   /// 3 debug.
   pub log:     unsafe extern "C" fn(context: usize, level: u32, text: *const u8, len: usize),
   /// Hooks `target` with Sunbird's own `ShadowHook`, which refuses a second
   /// hook on one function. The original's entry lands in `original` before
   /// the jump is written, so `original` stays valid while hooked. Returns 0
   /// on success. Every hook comes off when the plugin unloads.
   pub hook: unsafe extern "C" fn(
      context: usize,
      target: *mut c_void,
      detour: *mut c_void,
      original: *mut *mut c_void,
   ) -> i32,
   /// Removes the hook on `target`. Returns 0 on success.
   pub unhook:  unsafe extern "C" fn(context: usize, target: *mut c_void) -> i32,
}

/// A function `phoenix.native.call` runs: it reads `len` bytes of `arg` and may
/// answer once through `reply(slot, bytes, len)`, which copies them.
pub type Call = unsafe extern "C" fn(
   arg: *const u8,
   len: usize,
   reply: unsafe extern "C" fn(slot: *mut c_void, bytes: *const u8, len: usize),
   slot: *mut c_void,
);

type Init = unsafe extern "C" fn(api: *const Api) -> i32;
type Unload = unsafe extern "C" fn();

struct Library {
   owner:  String,
   handle: usize,
   live:   bool,
   hooks:  Vec<Hooked>,
}

#[cfg(any(
   all(
      target_os = "android",
      any(target_arch = "aarch64", target_arch = "arm")
   ),
   x86_desktop,
   arm64_desktop,
))]
type Hooked = (usize, phoenix_hook::Inline);
#[cfg(not(any(
   all(
      target_os = "android",
      any(target_arch = "aarch64", target_arch = "arm")
   ),
   x86_desktop,
   arm64_desktop,
)))]
type Hooked = (usize, ());

/// Every library loaded, by the id `load` resolved to.
static LIBRARIES: Mutex<Vec<Library>> = Mutex::new(Vec::new());
/// Bumped each time a plugin unloads, so a load that finishes after it
/// undoes itself.
static GENERATIONS: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);
/// Plugins asked this run, so a reload or a "Not now" doesn't ask again.
static ASKED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

fn generation(owner: &str) -> u64 {
   GENERATIONS
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get_or_insert_default()
      .get(owner)
      .copied()
      .unwrap_or(0)
}

fn consent_path() -> Option<PathBuf> {
   crate::state().map(|state| state.home.join("native.json"))
}

fn accepted() -> BTreeSet<String> {
   consent_path()
      .and_then(|path| std::fs::read(path).ok())
      .and_then(|bytes| serde_json::from_slice(&bytes).ok())
      .unwrap_or_default()
}

fn store(names: &BTreeSet<String>) {
   let Some(path) = consent_path() else {
      return;
   };
   let written = serde_json::to_vec(names)
      .map_err(std::io::Error::other)
      .and_then(|json| crate::atomic_file::replace(&path, &json));
   if let Err(err) = written {
      log::error!("{}: {err}", path.display());
   }
}

/// Forgets that the user let `plugin` run native code, for an uninstall or a
/// new copy installed by hand.
pub fn forget(plugin: &str) {
   let mut names = accepted();
   if names.remove(plugin) {
      store(&names);
   }
   ASKED
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .remove(plugin);
}

/// `permissions` without `native` until the user accepts it for `plugin`,
/// asking once per run in the meantime. Accepting reloads the plugin.
#[must_use]
pub fn grant(plugin: &str, permissions: Permissions) -> Permissions {
   let Permissions::Declared(mut declared) = permissions else {
      return permissions;
   };
   if declared.contains(&Permission::Native) && !accepted().contains(plugin) {
      declared.remove(&Permission::Native);
      ask(plugin);
   }
   Permissions::Declared(declared)
}

/// Asks on its own thread, since the dialog blocks and the engine is held.
fn ask(plugin: &str) {
   if !ASKED
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .insert(plugin.to_owned())
   {
      return;
   }
   let plugin = plugin.to_owned();
   std::thread::spawn(move || {
      let Some(platform) = crate::platform() else {
         return;
      };
      let message = format!(
         "{plugin} wants to run its own native code inside Discord. Native code can do anything \
          Discord can: read your messages and token, act as you, and run programs on this device. \
          Sunbird cannot check or limit it. Allow it only if you trust whoever made {plugin}."
      );
      let option = |label: &str, danger| {
         ChoiceSpec {
            label: label.to_owned(),
            icon: None,
            danger,
         }
      };
      let picked = platform.choose(
         Some(&format!("Let {plugin} run native code?")),
         Some(&message),
         &[option("Allow Native Code", true), option("Not Now", false)],
      );
      log::info!("{plugin} asks to run native code: {picked:?}");
      if matches!(picked, Ok(Some(0))) {
         let mut names = accepted();
         names.insert(plugin.clone());
         store(&names);
         crate::reload(&plugin);
      }
   });
}

/// Unhooks and unloads every library `owner` loaded.
pub fn unload(owner: &str) {
   *GENERATIONS
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get_or_insert_default()
      .entry(owner.to_owned())
      .or_default() += 1;
   let mut libraries = LIBRARIES.lock().unwrap_or_else(PoisonError::into_inner);
   let mine = libraries
      .iter_mut()
      .filter(|library| library.owner == owner && library.live)
      .map(|library| {
         library.live = false;
         (library.handle, std::mem::take(&mut library.hooks))
      })
      .collect::<Vec<_>>();
   drop(libraries);
   for (handle, hooks) in mine {
      // SAFETY: `handle` is a library `open` loaded and never closed, and the
      // export has the documented signature.
      if let Some(unload) = unsafe { symbol::<Unload>(handle, "sunbird_native_unload") } {
         // SAFETY: as above.
         unsafe { unload() };
      }
      for (target, hook) in hooks {
         detach(target, hook);
      }
   }
}

#[cfg(any(
   all(
      target_os = "android",
      any(target_arch = "aarch64", target_arch = "arm")
   ),
   x86_desktop,
   arm64_desktop,
))]
fn detach(target: usize, hook: phoenix_hook::Inline) {
   use phoenix_hook::Hook as _;
   // SAFETY: the library's unload ran, so nothing should call into its
   // detours; the library stays mapped for any thread still inside one.
   if let Err(err) = unsafe { hook.detach() } {
      log::error!("native: unhooking {target:#x}: {err}");
   }
}

#[cfg(not(any(
   all(
      target_os = "android",
      any(target_arch = "aarch64", target_arch = "arm")
   ),
   x86_desktop,
   arm64_desktop,
)))]
const fn detach(_: usize, (): ()) {}

unsafe extern "C" fn log_from(context: usize, level: u32, text: *const u8, len: usize) {
   if text.is_null() {
      return;
   }
   // SAFETY: the library passes `len` readable bytes.
   let text = String::from_utf8_lossy(unsafe { std::slice::from_raw_parts(text, len) });
   let owner = LIBRARIES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(context)
      .map_or_else(String::new, |library| library.owner.clone());
   match level {
      0 => log::error!("[{owner}] {text}"),
      1 => log::warn!("[{owner}] {text}"),
      2 => log::info!("[{owner}] {text}"),
      _ => log::debug!("[{owner}] {text}"),
   }
}

#[cfg(any(
   all(
      target_os = "android",
      any(target_arch = "aarch64", target_arch = "arm")
   ),
   x86_desktop,
   arm64_desktop,
))]
unsafe extern "C" fn hook_from(
   context: usize,
   target: *mut c_void,
   detour: *mut c_void,
   original: *mut *mut c_void,
) -> i32 {
   use std::{
      ptr::NonNull,
      sync::atomic::AtomicPtr,
   };

   let (Some(target), Some(detour)) = (NonNull::new(target), NonNull::new(detour)) else {
      return -1;
   };
   if original.is_null() || !original.is_aligned() {
      return -1;
   }
   let owner = LIBRARIES
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .get(context)
      .map(|library| library.owner.clone());
   let Some(owner) = owner else {
      return -1;
   };
   // SAFETY: the user accepted this plugin's native code, which vouches for
   // `target` and `detour` as `Hook::attach` requires, and for `original`, an
   // aligned pointer slot that stays valid while hooked (`AtomicPtr` has the
   // layout of `*mut c_void`).
   let hooked = unsafe {
      phoenix_hook::Inline::attach_into(target, detour, &*original.cast::<AtomicPtr<c_void>>())
   };
   match hooked {
      Ok(hook) => {
         let addr = target.addr().get();
         let stray = {
            let mut libraries = LIBRARIES.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some(library) = libraries.get_mut(context).filter(|library| library.live) {
               library.hooks.push((addr, hook));
               None
            } else {
               Some(hook)
            }
         };
         // The plugin unloaded while this hooked, so it comes off again.
         stray.map_or(0, |hook| {
            detach(addr, hook);
            -1
         })
      },
      Err(err) => {
         log::error!("[{owner}] native hook: {err}");
         -1
      },
   }
}

#[cfg(not(any(
   all(
      target_os = "android",
      any(target_arch = "aarch64", target_arch = "arm")
   ),
   x86_desktop,
   arm64_desktop,
)))]
unsafe extern "C" fn hook_from(
   _: usize,
   _: *mut c_void,
   _: *mut c_void,
   _: *mut *mut c_void,
) -> i32 {
   -1
}

unsafe extern "C" fn unhook_from(context: usize, target: *mut c_void) -> i32 {
   let mut libraries = LIBRARIES.lock().unwrap_or_else(PoisonError::into_inner);
   let Some(library) = libraries.get_mut(context) else {
      return -1;
   };
   let Some(at) = library
      .hooks
      .iter()
      .position(|(hooked, _)| *hooked == target.addr())
   else {
      return -1;
   };
   let (target, hook) = library.hooks.swap_remove(at);
   drop(libraries);
   detach(target, hook);
   0
}

/// The library's file name in `home/native`, by its hash.
fn file_name(sha256: &str) -> String {
   let extension = if cfg!(windows) {
      "dll"
   } else if cfg!(target_os = "macos") {
      "dylib"
   } else {
      "so"
   };
   format!("{sha256}.{extension}")
}

fn digest(bytes: &[u8]) -> String {
   crate::hex(&sha2::Sha256::digest(bytes))
}

/// Downloads the library unless a copy with its hash is saved already, loads
/// it and runs its `init`. Returns its id.
fn load(owner: &str, url: &str, sha256: &str) -> Result<usize, String> {
   let started = generation(owner);
   let state = crate::state().ok_or("the runtime is not running")?;
   let path = state.home.join("native").join(file_name(sha256));
   let saved = std::fs::read(&path).is_ok_and(|bytes| digest(&bytes) == sha256);
   if !saved {
      let bytes = crate::fetch::get(url).map_err(|err| err.to_string())?;
      let got = digest(&bytes);
      if got != sha256 {
         return Err(format!("{url} has SHA-256 {got}, not {sha256}"));
      }
      crate::atomic_file::replace(&path, &bytes)
         .map_err(|err| format!("{}: {err}", path.display()))?;
   }
   // SAFETY: the user accepted this plugin's native code, and its hash
   // matched what the plugin pinned.
   let handle = unsafe { open(&path) }?;
   // SAFETY: `handle` is live, and the export has the documented signature.
   let init = unsafe { symbol::<Init>(handle, "sunbird_native_init") }
      .ok_or("the library exports no sunbird_native_init")?;
   let id = {
      let mut libraries = LIBRARIES.lock().unwrap_or_else(PoisonError::into_inner);
      libraries.push(Library {
         owner: owner.to_owned(),
         handle,
         live: true,
         hooks: Vec::new(),
      });
      libraries.len() - 1
   };
   let api = Api {
      version: ABI_VERSION,
      context: id,
      log:     log_from,
      hook:    hook_from,
      unhook:  unhook_from,
   };
   // SAFETY: as above; `api` outlives the call, and the library copies what it
   // keeps.
   let status = unsafe { init(&raw const api) };
   if status != 0 || generation(owner) != started {
      // Its plugin unloaded while it loaded, or it failed: undo its hooks.
      let hooks = {
         let mut libraries = LIBRARIES.lock().unwrap_or_else(PoisonError::into_inner);
         libraries.get_mut(id).map_or_else(Vec::new, |library| {
            library.live = false;
            std::mem::take(&mut library.hooks)
         })
      };
      for (target, hook) in hooks {
         detach(target, hook);
      }
      return Err(if status == 0 {
         "the plugin unloaded while its library loaded".to_owned()
      } else {
         format!("sunbird_native_init returned {status}")
      });
   }
   log::info!("[{owner}] loaded native library {}", path.display());
   Ok(id)
}

#[cfg(windows)]
mod os {
   use std::{
      ffi::c_void,
      os::windows::ffi::OsStrExt as _,
      path::Path,
   };

   #[link(name = "kernel32")]
   unsafe extern "system" {
      fn LoadLibraryW(name: *const u16) -> *mut c_void;
      fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
   }

   /// # Safety
   ///
   /// Runs the library's `DllMain`.
   pub unsafe fn open(path: &Path) -> Result<usize, String> {
      let wide = path
         .as_os_str()
         .encode_wide()
         .chain([0])
         .collect::<Vec<_>>();
      // SAFETY: `wide` is NUL-terminated, and the caller vouches for the code.
      let module = unsafe { LoadLibraryW(wide.as_ptr()) };
      if module.is_null() {
         return Err(format!(
            "{}: {}",
            path.display(),
            std::io::Error::last_os_error()
         ));
      }
      Ok(module.expose_provenance())
   }

   /// # Safety
   ///
   /// `handle` came from [`open`].
   pub unsafe fn find(handle: usize, name: &std::ffi::CStr) -> *mut c_void {
      // SAFETY: forwarded from the caller; `name` is NUL-terminated.
      unsafe {
         GetProcAddress(
            std::ptr::with_exposed_provenance_mut(handle),
            name.as_ptr().cast(),
         )
      }
   }
}

#[cfg(unix)]
mod os {
   use std::{
      ffi::{
         CStr,
         CString,
         c_void,
      },
      os::unix::ffi::OsStrExt as _,
      path::Path,
   };

   /// # Safety
   ///
   /// Runs the library's constructors.
   pub unsafe fn open(path: &Path) -> Result<usize, String> {
      let name = CString::new(path.as_os_str().as_bytes()).map_err(|err| err.to_string())?;
      // SAFETY: `name` is NUL-terminated, and the caller vouches for the code.
      let handle = unsafe { libc::dlopen(name.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
      if handle.is_null() {
         // SAFETY: dlerror returns a NUL-terminated string or null.
         let error = unsafe { libc::dlerror() };
         let error = if error.is_null() {
            "dlopen failed".into()
         } else {
            // SAFETY: as above.
            unsafe { CStr::from_ptr(error) }.to_string_lossy()
         };
         return Err(format!("{}: {error}", path.display()));
      }
      Ok(handle.expose_provenance())
   }

   /// # Safety
   ///
   /// `handle` came from [`open`].
   pub unsafe fn find(handle: usize, name: &CStr) -> *mut c_void {
      // SAFETY: forwarded from the caller; `name` is NUL-terminated.
      unsafe { libc::dlsym(std::ptr::with_exposed_provenance_mut(handle), name.as_ptr()) }
   }
}

/// # Safety
///
/// Loads and runs native code the caller vouches for.
unsafe fn open(path: &Path) -> Result<usize, String> {
   // SAFETY: forwarded from the caller.
   unsafe { os::open(path) }
}

/// The export `name` of library `handle` as `F`.
///
/// # Safety
///
/// `handle` came from [`open`], and `F` is a function pointer type matching
/// the export.
unsafe fn symbol<F: Copy>(handle: usize, name: &str) -> Option<F> {
   let name = CString::new(name).ok()?;
   // SAFETY: forwarded from the caller.
   let found = unsafe { os::find(handle, &name) };
   // SAFETY: `F` is a function pointer, as the caller vouches, the size of
   // `*mut c_void`.
   (!found.is_null()).then(|| unsafe { std::mem::transmute_copy::<*mut c_void, F>(&found) })
}

unsafe extern "C" fn take_reply(slot: *mut c_void, bytes: *const u8, len: usize) {
   if slot.is_null() || bytes.is_null() {
      return;
   }
   // SAFETY: `slot` is the `Option<Vec<u8>>` `call` passed, and the library
   // passes `len` readable bytes.
   unsafe {
      *slot.cast::<Option<Vec<u8>>>() = Some(std::slice::from_raw_parts(bytes, len).to_vec());
   }
}

/// Adds `load` and `call` to `native`, the plugin's `phoenix.native`.
pub fn add_api<'js>(ctx: &Ctx<'js>, plugin: &str, native: &Object<'js>) -> rquickjs::Result<()> {
   let owner = plugin.to_owned();
   native.set(
      "load",
      Function::new(
         ctx.clone(),
         move |ctx: Ctx<'js>, url: String, sha256: String| {
            let sha256 = sha256.to_ascii_lowercase();
            if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
               return Err(Exception::throw_type(
                  &ctx,
                  "native.load: sha256 is 64 hex digits",
               ));
            }
            if !url.starts_with("https://") {
               return Err(Exception::throw_type(
                  &ctx,
                  "native.load: the URL must be https",
               ));
            }
            let loader = owner.clone();
            in_background(&ctx, &owner, move || {
               Settlement::Int(
                  load(&loader, &url, &sha256)
                     .and_then(|id| i32::try_from(id).map_err(|err| err.to_string())),
               )
            })
         },
      )?,
   )?;
   let owner = plugin.to_owned();
   native.set(
      "call",
      Function::new(
         ctx.clone(),
         move |ctx: Ctx<'js>, id: i32, name: String, arg: rquickjs::prelude::Opt<String>| {
            let handle = usize::try_from(id).ok().and_then(|id| {
               LIBRARIES
                  .lock()
                  .unwrap_or_else(PoisonError::into_inner)
                  .get(id)
                  .filter(|library| library.owner == owner && library.live)
                  .map(|library| library.handle)
            });
            let Some(handle) = handle else {
               return Err(Exception::throw_type(&ctx, "native.call: no such library"));
            };
            // SAFETY: `handle` is live, and the plugin's library declares
            // `name` as a `Call`.
            let Some(function) = (unsafe { symbol::<Call>(handle, &name) }) else {
               return Err(Exception::throw_type(
                  &ctx,
                  &format!("native.call: the library exports no {name}"),
               ));
            };
            let arg = arg.0.unwrap_or_default();
            let mut reply = None::<Vec<u8>>;
            // SAFETY: as above; `arg` and `reply` outlive the call.
            unsafe {
               function(arg.as_ptr(), arg.len(), take_reply, (&raw mut reply).cast());
            }
            Ok(reply.map(|bytes| String::from_utf8_lossy(&bytes).into_owned()))
         },
      )?,
   )?;
   Ok(())
}
