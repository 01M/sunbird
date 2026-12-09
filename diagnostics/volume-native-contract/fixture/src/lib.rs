use std::{
   ffi::c_void,
   sync::atomic::{AtomicBool, Ordering},
};

static ACTIVE: AtomicBool = AtomicBool::new(false);
const REQUEST: [u8; 3] = [0x00, 0x7f, 0xff];

type Reply = unsafe extern "C" fn(slot: *mut c_void, bytes: *const u8, len: usize);

/// # Safety
///
/// A non-null API pointer must reference at least the ABI version in Sunbird's
/// documented `#[repr(C)] Api` and be valid for this call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sunbird_native_init(api: *const u32) -> i32 {
   // SAFETY: the caller supplies the version at the front of Api when non-null.
   if unsafe { api.as_ref() } != Some(&1) {
      return 1;
   }
   ACTIVE.store(true, Ordering::Release);
   0
}

#[unsafe(no_mangle)]
pub extern "C" fn sunbird_native_unload() {
   ACTIVE.store(false, Ordering::Release);
}

/// # Safety
///
/// A non-null argument must be readable for `len` bytes. The callback and
/// opaque slot must be valid for a synchronous reply.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fixture_status(arg: *const u8, len: usize, reply: Reply, slot: *mut c_void) {
   if !ACTIVE.load(Ordering::Acquire) || arg.is_null() || len != REQUEST.len() {
      return;
   }
   // SAFETY: the caller supplies a readable buffer, and len is exactly three.
   if unsafe { std::slice::from_raw_parts(arg, len) } == REQUEST {
      // SAFETY: the callback and slot are valid during this synchronous call.
      unsafe { reply(slot, b"ok".as_ptr(), b"ok".len()) };
   }
}
