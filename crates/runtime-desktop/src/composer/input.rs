//! Edits run while the active window renders the selected channel's message
//! box.

use std::{
   cell::Cell,
   ffi::c_void,
   ptr,
   sync::{
      Arc,
      Mutex,
      OnceLock,
      PoisonError,
      mpsc,
   },
   thread::{
      self,
      ThreadId,
   },
   time::Duration,
};

use phoenix_runtime::{
   Platform,
   UiRefusal,
};
use phoenix_sigs::locate::gpui::composer_input::ComposerInput;

use crate::{
   Desktop,
   located,
};

thread_local! {
   pub(super) static FIELD_DRAWN: Cell<bool> = const { Cell::new(false) };
}

static INPUT: OnceLock<ComposerInput> = OnceLock::new();
static UI_THREAD: OnceLock<ThreadId> = OnceLock::new();
static PENDING: Mutex<Vec<Edit>> = Mutex::new(Vec::new());

struct Edit {
   channel: u64,
   text:    Arc<String>,
   done:    mpsc::Sender<()>,
}

pub(super) fn install(ix: &located::LazyIndex<'_>) {
   match located::COMPOSER_INPUT.get(ix) {
      Ok(input) => {
         let _ = INPUT.set(input);
      },
      Err(err) => log::warn!("composer insertion: {err}"),
   }
}

pub fn insert(desktop: &Desktop, text: &str) -> Result<(), UiRefusal> {
   INPUT.get().ok_or(UiRefusal::NotFoundInThisBuild)?;
   if UI_THREAD
      .get()
      .is_none_or(|id| *id == thread::current().id())
   {
      return Err(UiRefusal::Failed);
   }
   let channel = desktop
      .here()
      .channel
      .and_then(|id| id.parse().ok())
      .ok_or(UiRefusal::Failed)?;
   request(
      channel,
      text,
      Duration::from_secs(1),
      super::buttons::invalidate_composers,
   )
}

fn request(
   channel: u64,
   text: &str,
   timeout: Duration,
   redraw: impl FnOnce(),
) -> Result<(), UiRefusal> {
   let (done, reply) = mpsc::channel();
   let text = Arc::new(text.to_owned());
   PENDING
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(Edit {
         channel,
         text: Arc::clone(&text),
         done,
      });
   redraw();
   if reply.recv_timeout(timeout).is_ok() {
      return Ok(());
   }
   let mut pending = PENDING.lock().unwrap_or_else(PoisonError::into_inner);
   if let Some(index) = pending
      .iter()
      .position(|edit| Arc::ptr_eq(&edit.text, &text))
   {
      pending.remove(index);
      return Err(UiRefusal::Failed);
   }
   // The render already claimed this edit. Report its actual outcome, so
   // retrying a timeout can never insert the same text twice.
   drop(pending);
   reply.recv().map_err(|_| UiRefusal::Failed)
}

/// The host borrows its String and synchronously copies the selected bytes.
#[repr(C)]
struct BorrowedString {
   capacity: usize,
   bytes:    *const u8,
   len:      usize,
}

type Insert = unsafe extern "C" fn(*const u8, *mut c_void, *const BorrowedString);

/// # Safety
///
/// Called after the message box was drawn, with this render's pane, channel,
/// Window and Context still live on GPUI's thread.
pub(super) unsafe fn apply(pane: usize, channel: usize, window: usize, cx: usize) {
   let Some(input) = INPUT.get() else { return };
   UI_THREAD.get_or_init(|| thread::current().id());
   let mut pending = PENDING.lock().unwrap_or_else(PoisonError::into_inner);
   if !pending.iter().any(|edit| edit.channel == channel as u64) {
      return;
   }
   let window = ptr::with_exposed_provenance::<*const usize>(window);
   let pane = ptr::with_exposed_provenance::<u8>(pane);
   let cx = ptr::with_exposed_provenance::<*mut c_void>(cx);
   // SAFETY: the located Rc is owned by the live Window. Its two reference
   // counts precede the activation byte, read on the only thread that sets it.
   let active = unsafe {
      let cell = window.byte_add(input.active).read();
      cell.add(2).cast::<u8>().read()
   };
   if active != 1 {
      return;
   }
   let edits: Vec<_> = pending
      .extract_if(.., |edit| edit.channel == channel as u64)
      .collect();
   drop(pending);
   // SAFETY: the pane owns this editor entity. Its render has returned and
   // released its child leases. The Context still borrows the App.
   let (editor, app, insert) = unsafe {
      (
         pane.add(input.editor),
         cx.read(),
         std::mem::transmute::<usize, Insert>(input.insert),
      )
   };
   for edit in edits {
      let string = BorrowedString {
         capacity: edit.text.capacity(),
         bytes:    edit.text.as_ptr(),
         len:      edit.text.len(),
      };
      // SAFETY: the located helper borrows the buffer for this call, updates
      // the editor through GPUI and drops its own Context before returning.
      unsafe { insert(editor, app, &raw const string) };
      let _ = edit.done.send(());
   }
}
