//! Offline commit/reject at an already classified synthetic settings candidate.

use super::{OWNED_BYTES_VTABLE, RawBody, RawBytes, make_owned_bytes, read_bytes};
use crate::volume_route_origin::volume_final_body::{contain_owned_body, extended};
use std::{
   mem::{ManuallyDrop, swap},
   ptr,
   sync::{
      Arc,
      Weak,
      atomic::{AtomicPtr, Ordering},
   },
};

struct LocalBody(RawBody);

#[derive(Debug, PartialEq, Eq)]
enum Rejection {
   UnsupportedBody,
   InvalidCandidate,
   PreCommit,
}

impl LocalBody {
   fn owned(data: Vec<u8>) -> Self {
      Self(RawBody { tag: 1, bytes: make_owned_bytes(data), _rest: [0; 2] })
   }

   const fn opaque(tag: u64) -> Self {
      Self(RawBody {
         tag,
         bytes: RawBytes {
            vtable: ptr::null(),
            ptr:    ptr::null(),
            len:    0,
            data:   AtomicPtr::new(ptr::null_mut()),
         },
         _rest: [0; 2],
      })
   }

   fn bytes(&self) -> Option<&[u8]> {
      if self.0.tag != 1 || self.0.bytes.vtable != &raw const OWNED_BYTES_VTABLE {
         return None;
      }
      // SAFETY: this slot owns its local Arc and the borrow cannot outlive the slot.
      Some(unsafe { read_bytes(&self.0.bytes) })
   }

   fn finish(
      mut self,
      sink: &mut Option<Self>,
      before_commit: impl FnOnce(Option<&Self>) -> bool,
   ) -> Result<(), (Rejection, Self)> {
      let Some(bytes) = self.bytes() else {
         return Err((Rejection::UnsupportedBody, self));
      };
      let Ok(replacement) = contain_owned_body(bytes) else {
         return Err((Rejection::InvalidCandidate, self));
      };
      let prepared = replacement.map(Self::owned);
      if !before_commit(prepared.as_ref()) {
         return Err((Rejection::PreCommit, self));
      }
      if let Some(mut prepared) = prepared {
         swap(&mut self.0.bytes, &mut prepared.0.bytes);
      }
      *sink = Some(self);
      Ok(())
   }

   fn allocation(&self) -> Weak<Vec<u8>> {
      assert!(self.bytes().is_some());
      let data = self.0.bytes.data.load(Ordering::Relaxed);
      // SAFETY: the live slot holds this Arc count; the temporary view never releases it.
      let arc = ManuallyDrop::new(unsafe { Arc::from_raw(data.cast::<Vec<u8>>()) });
      Arc::downgrade(&arc)
   }
}

impl Drop for LocalBody {
   fn drop(&mut self) {
      let raw = &self.0.bytes;
      if raw.vtable == &raw const OWNED_BYTES_VTABLE {
         // SAFETY: the slot owns exactly one count made by the local constructor or clone.
         unsafe { (OWNED_BYTES_VTABLE.drop)(raw.data.load(Ordering::Relaxed), raw.ptr, raw.len) };
      }
   }
}

#[test]
fn stock_transfers_the_original_allocation_and_bytes() {
   let (_, stock) = extended();
   let original = LocalBody::owned(stock.clone());
   let allocation = original.allocation();
   let mut sink = None;
   assert!(original.finish(&mut sink, |prepared| prepared.is_none()).is_ok());
   assert_eq!(sink.as_ref().unwrap().bytes(), Some(stock.as_slice()));
   assert!(allocation.ptr_eq(&sink.as_ref().unwrap().allocation()));
   assert_eq!(allocation.strong_count(), 1);
   drop(sink);
   assert_eq!(allocation.strong_count(), 0);
}

#[test]
fn extended_prepares_then_transfers_replacement_and_releases_old_owner() {
   let (extended, stock) = extended();
   let original = LocalBody::owned(extended);
   let retired = original.allocation();
   let mut replacement = Weak::new();
   let mut sink = None;
   assert!(original.finish(&mut sink, |prepared| {
      assert_eq!(retired.strong_count(), 1);
      let prepared = prepared.unwrap();
      assert_eq!(prepared.bytes(), Some(stock.as_slice()));
      replacement = prepared.allocation();
      true
   }).is_ok());
   assert_eq!(sink.as_ref().unwrap().bytes(), Some(stock.as_slice()));
   assert_eq!(retired.strong_count(), 0);
   assert!(replacement.ptr_eq(&sink.as_ref().unwrap().allocation()));
   assert_eq!(replacement.strong_count(), 1);
   drop(sink);
   assert_eq!(replacement.strong_count(), 0);
}

#[test]
fn unsupported_slots_never_prepare_or_record() {
   let mut sink = None;
   for tag in [0, 1, 2] {
      let Err((reason, original)) = LocalBody::opaque(tag).finish(&mut sink, |_| unreachable!())
      else {
         panic!("unsupported slot accepted");
      };
      assert_eq!(reason, Rejection::UnsupportedBody);
      assert_eq!(original.0.tag, tag);
      assert!(original.0.bytes.vtable.is_null());
   }
   assert!(sink.is_none());
}

#[test]
fn invalid_candidate_keeps_original_until_rejection_cleanup() {
   let bytes = b"invalid envelope";
   let original = LocalBody::owned(bytes.to_vec());
   let allocation = original.allocation();
   let mut sink = None;
   let Err((reason, original)) = original.finish(&mut sink, |_| unreachable!()) else {
      panic!("invalid candidate accepted");
   };
   assert_eq!(reason, Rejection::InvalidCandidate);
   assert!(sink.is_none());
   assert_eq!(original.bytes(), Some(bytes.as_slice()));
   assert!(allocation.ptr_eq(&original.allocation()));
   drop(original);
   assert_eq!(allocation.strong_count(), 0);
}

#[test]
fn pre_commit_refusal_discards_prepared_owner_and_keeps_original() {
   let (extended, _) = extended();
   let original = LocalBody::owned(extended.clone());
   let allocation = original.allocation();
   let mut replacement = Weak::new();
   let mut sink = None;
   let Err((reason, original)) = original.finish(&mut sink, |prepared| {
      replacement = prepared.unwrap().allocation();
      assert_eq!(replacement.strong_count(), 1);
      false
   }) else {
      panic!("pre-commit refusal accepted");
   };
   assert_eq!(reason, Rejection::PreCommit);
   assert!(sink.is_none());
   assert_eq!(replacement.strong_count(), 0);
   assert_eq!(original.bytes(), Some(extended.as_slice()));
   assert!(allocation.ptr_eq(&original.allocation()));
   drop(original);
   assert_eq!(allocation.strong_count(), 0);
}

#[test]
fn clone_survives_replacement_and_cancellation_releases_its_count() {
   let (extended, stock) = extended();
   let original = LocalBody::owned(extended.clone());
   let allocation = original.allocation();
   let raw = &original.0.bytes;
   // SAFETY: original holds a live local payload while its vtable creates a second owner.
   let cloned = unsafe { (OWNED_BYTES_VTABLE.clone)(&raw.data, raw.ptr, raw.len) };
   let cancelled = LocalBody(RawBody { tag: 1, bytes: cloned, _rest: [0; 2] });
   assert_eq!(allocation.strong_count(), 2);

   let mut sink = None;
   assert!(original.finish(&mut sink, |_| true).is_ok());
   assert_eq!(allocation.strong_count(), 1);
   assert_eq!(cancelled.bytes(), Some(extended.as_slice()));
   drop(cancelled);
   assert_eq!(allocation.strong_count(), 0);
   assert_eq!(sink.as_ref().unwrap().bytes(), Some(stock.as_slice()));
}
