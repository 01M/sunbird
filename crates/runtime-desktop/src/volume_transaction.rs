//! Pure transaction model for one account-scoped voice target.
//! Neither a command executor nor a hook. The caller must independently
//! establish live generation, exact identity, command correlation and
//! a complete final setter observation. No native pointers are stored.

use super::{VoiceKey, VolumePlan};
use super::super::STOCK_MAX_WINDOW;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Status {
   Stock,
   Applied(VolumePlan),
   RecoveryRequired,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Intent {
   Apply(VolumePlan),
   // Bounded research policy: restore at the verified stock maximum.
   // General stock-slider restoration is deliberately not yet modeled.
   Restore,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Ticket {
   key: VoiceKey,
   generation: u64,
   sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Pending {
   ticket: Ticket,
   intent: Intent,
   acknowledged: bool,
   observed: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Refusal {
   Busy,
   RecoveryRequired,
   InvalidPlan,
   AlreadyStock,
   SequenceExhausted,
   Stale,
   EvidenceMismatch,
}

struct Transaction {
   key: VoiceKey,
   generation: u64,
   sequence: u64,
   status: Status,
   pending: Option<Pending>,
}

impl Transaction {
   /// Only for an independently established clean live generation.
   /// Creating another transaction must not discard an existing ledger.
   fn new(key: VoiceKey, generation: u64) -> Option<Self> {
      (generation != 0).then_some(Self {
         key, generation, sequence: 0, status: Status::Stock, pending: None,
      })
   }

   fn begin(&mut self, intent: Intent) -> Result<Ticket, Refusal> {
      if self.pending.is_some() {
         return Err(Refusal::Busy);
      }
      match intent {
         Intent::Apply(plan) => {
            if self.status == Status::RecoveryRequired {
               return Err(Refusal::RecoveryRequired);
            }
            if plan.replacement_for_verified_stock(2.0).is_none() {
               return Err(Refusal::InvalidPlan);
            }
         },
         Intent::Restore if self.status == Status::Stock => return Err(Refusal::AlreadyStock),
         Intent::Restore => {},
      }
      let sequence = self.sequence.checked_add(1).ok_or(Refusal::SequenceExhausted)?;
      let ticket = Ticket { key: self.key, generation: self.generation, sequence };
      self.sequence = sequence;
      // Record the obligation BEFORE any external side effect can happen.
      self.status = Status::RecoveryRequired;
      self.pending = Some(Pending { ticket, intent, acknowledged: false, observed: false });
      Ok(ticket)
   }

   fn pending_for(&self, ticket: Ticket) -> Result<Pending, Refusal> {
      self.pending.filter(|p| p.ticket == ticket).ok_or(Refusal::Stale)
   }

   fn complete_if_ready(&mut self, pending: Pending) {
      if pending.acknowledged && pending.observed {
         self.status = match pending.intent {
            Intent::Apply(plan) => Status::Applied(plan),
            Intent::Restore => Status::Stock,
         };
         self.pending = None;
      } else {
         self.pending = Some(pending);
      }
   }

   /// A successful command reply is necessary, never sufficient.
   fn acknowledge(&mut self, ticket: Ticket) -> Result<(), Refusal> {
      let mut pending = self.pending_for(ticket)?;
      pending.acknowledged = true;
      self.complete_if_ready(pending);
      Ok(())
   }

   /// Only accept a final, clean, externally correlated observation.
   /// Caller must reject overlapping/inflight frames and replay paths;
   /// this model cannot certify that evidence by itself.
   fn observe_final(&mut self, ticket: Ticket, stock: f32, output: f32) -> Result<(), Refusal> {
      let mut pending = self.pending_for(ticket)?;
      let expected = match pending.intent {
         Intent::Apply(plan) => plan.replacement_for_verified_stock(stock),
         Intent::Restore => STOCK_MAX_WINDOW.contains(&stock).then_some(stock),
      };
      if !expected.is_some_and(|gain| gain.to_bits() == output.to_bits()) {
         self.pending = None;
         self.status = Status::RecoveryRequired;
         return Err(Refusal::EvidenceMismatch);
      }
      pending.observed = true;
      self.complete_if_ready(pending);
      Ok(())
   }

   /// Timeout, rejected command, cancellation or ambiguous evidence.
   /// Cannot retract side effects or infer stock from silence.
   fn fail(&mut self, ticket: Ticket) -> Result<(), Refusal> {
      self.pending_for(ticket)?;
      self.pending = None;
      self.status = Status::RecoveryRequired;
      Ok(())
   }

   /// Connection loss alone does NOT prove teardown. Preserve the
   /// obligation, invalidate outstanding tickets, require recovery.
   fn connection_lost(&mut self) {
      self.pending = None;
      if self.status != Status::Stock {
         self.status = Status::RecoveryRequired;
      }
   }

   /// Only after external proof that all old audio objects and queued
   /// commands are retired AND the new generation is independently stock.
   /// Never call just because a disconnect/reconnect notification arrived.
   fn verified_retirement_and_clean_generation(&mut self, generation: u64) -> Result<(), Refusal> {
      if self.pending.is_some() {
         return Err(Refusal::Busy);
      }
      if generation <= self.generation {
         return Err(Refusal::Stale);
      }
      self.generation = generation;
      self.status = Status::Stock;
      // Do not reset the sequence, even across a generation boundary.
      Ok(())
   }
}

#[cfg(test)]
mod tests {
   use super::*;
   use super::super::{AccountId, VoiceKey};
   use super::super::super::UiVolume;

   const MAX: f32 = 1.9952623;

   fn key(owner: &str, user: &str) -> VoiceKey {
      VoiceKey::new(AccountId::new(owner).unwrap(), user).unwrap()
   }

   fn transaction() -> Transaction {
      Transaction::new(key("1", "2"), 1).unwrap()
   }

   fn plan(ui: f64) -> VolumePlan {
      VolumePlan::from_ui(UiVolume::new(ui).unwrap())
   }

   fn apply(t: &mut Transaction, ui: f64) -> Ticket {
      let plan = plan(ui);
      let ticket = t.begin(Intent::Apply(plan)).unwrap();
      t.acknowledge(ticket).unwrap();
      t.observe_final(ticket, MAX, plan.replacement_for_verified_stock(MAX).unwrap()).unwrap();
      ticket
   }

   #[test]
   fn reply_alone_cannot_mark_apply_complete() {
      let mut t = transaction();
      let ticket = t.begin(Intent::Apply(plan(400.0))).unwrap();
      assert_eq!(t.status, Status::RecoveryRequired);
      t.acknowledge(ticket).unwrap();
      assert_eq!(t.status, Status::RecoveryRequired);
      assert_eq!(t.begin(Intent::Restore), Err(Refusal::Busy));
      t.observe_final(ticket, MAX, MAX * 2.0).unwrap();
      assert_eq!(t.status, Status::Applied(plan(400.0)));
      assert_eq!(t.pending, None);
   }

   #[test]
   fn observation_before_reply_is_not_completion() {
      let mut t = transaction();
      let ticket = t.begin(Intent::Apply(plan(400.0))).unwrap();
      t.observe_final(ticket, MAX, MAX * 2.0).unwrap();
      assert_eq!(t.status, Status::RecoveryRequired);
      t.acknowledge(ticket).unwrap();
      assert_eq!(t.status, Status::Applied(plan(400.0)));
   }

   #[test]
   fn multiplier_reduction_requires_new_correlated_application() {
      let mut t = transaction();
      let old = apply(&mut t, 400.0);
      let ticket = t.begin(Intent::Apply(plan(300.0))).unwrap();
      assert_ne!(old, ticket);
      assert_eq!(t.acknowledge(old), Err(Refusal::Stale));
      t.acknowledge(ticket).unwrap();
      t.observe_final(ticket, MAX, MAX * 1.5).unwrap();
      assert_eq!(t.status, Status::Applied(plan(300.0)));
   }

   #[test]
   fn disable_restore_needs_ack_and_exact_stock_max_observation() {
      let mut t = transaction();
      apply(&mut t, 400.0);
      let ticket = t.begin(Intent::Restore).unwrap();
      t.acknowledge(ticket).unwrap();
      assert_eq!(t.status, Status::RecoveryRequired);
      t.observe_final(ticket, MAX, MAX).unwrap();
      assert_eq!(t.status, Status::Stock);
      assert_eq!(t.begin(Intent::Restore), Err(Refusal::AlreadyStock));
   }

   #[test]
   fn mute_or_low_stock_does_not_clear_restore_obligation() {
      for gain in [0.0, 0.14358729, f32::NAN] {
         let mut t = transaction();
         apply(&mut t, 400.0);
         let ticket = t.begin(Intent::Restore).unwrap();
         t.acknowledge(ticket).unwrap();
         assert_eq!(t.observe_final(ticket, gain, gain), Err(Refusal::EvidenceMismatch));
         assert_eq!(t.status, Status::RecoveryRequired);
         assert!(t.pending.is_none());
      }
   }

   #[test]
   fn timeout_blocks_new_boost_but_permits_explicit_recovery() {
      let mut t = transaction();
      let ticket = t.begin(Intent::Apply(plan(400.0))).unwrap();
      t.fail(ticket).unwrap();
      assert_eq!(t.status, Status::RecoveryRequired);
      assert_eq!(t.begin(Intent::Apply(plan(250.0))), Err(Refusal::RecoveryRequired));
      let restore = t.begin(Intent::Restore).unwrap();
      assert_eq!(t.observe_final(ticket, MAX, MAX * 2.0), Err(Refusal::Stale));
      t.acknowledge(restore).unwrap();
      t.observe_final(restore, MAX, MAX).unwrap();
      assert_eq!(t.status, Status::Stock);
   }

   #[test]
   fn wrong_output_is_not_confirmed_even_after_ack() {
      let mut t = transaction();
      let ticket = t.begin(Intent::Apply(plan(400.0))).unwrap();
      t.acknowledge(ticket).unwrap();
      assert_eq!(t.observe_final(ticket, MAX, MAX), Err(Refusal::EvidenceMismatch));
      assert_eq!(t.status, Status::RecoveryRequired);
      assert!(t.pending.is_none());
   }

   #[test]
   fn wrong_target_account_or_generation_cannot_complete() {
      let mut t = transaction();
      let ticket = t.begin(Intent::Apply(plan(400.0))).unwrap();
      for wrong in [
         Ticket { key: key("1", "3"), ..ticket },
         Ticket { key: key("3", "2"), ..ticket },
         Ticket { generation: 2, ..ticket },
      ] {
         assert_eq!(t.acknowledge(wrong), Err(Refusal::Stale));
         assert_eq!(t.observe_final(wrong, MAX, MAX * 2.0), Err(Refusal::Stale));
      }
      assert_eq!(t.status, Status::RecoveryRequired);
      assert_eq!(t.pending.unwrap().ticket, ticket);
   }

   #[test]
   fn reconnect_is_not_proof_of_restore() {
      let mut t = transaction();
      let ticket = apply(&mut t, 400.0);
      t.connection_lost();
      assert_eq!(t.status, Status::RecoveryRequired);
      assert_eq!(t.begin(Intent::Apply(plan(400.0))), Err(Refusal::RecoveryRequired));
      assert_eq!(t.verified_retirement_and_clean_generation(1), Err(Refusal::Stale));
      t.verified_retirement_and_clean_generation(2).unwrap();
      assert_eq!(t.status, Status::Stock);
      let next = t.begin(Intent::Apply(plan(250.0))).unwrap();
      assert_ne!(next, ticket);
      assert_eq!(next.generation, 2);
      assert!(next.sequence > ticket.sequence);
   }

   #[test]
   fn invalid_plan_and_sequence_exhaustion_do_not_mutate() {
      let mut t = transaction();
      assert_eq!(t.begin(Intent::Apply(plan(200.0))), Err(Refusal::InvalidPlan));
      assert_eq!(t.status, Status::Stock);
      t.sequence = u64::MAX;
      assert_eq!(t.begin(Intent::Apply(plan(400.0))), Err(Refusal::SequenceExhausted));
      assert_eq!(t.status, Status::Stock);
      assert!(t.pending.is_none());
      assert!(Transaction::new(key("1", "2"), 0).is_none());
   }

   #[test]
   fn disconnect_during_pending_invalidates_old_completion() {
      let mut t = transaction();
      let ticket = t.begin(Intent::Apply(plan(400.0))).unwrap();
      assert_eq!(t.verified_retirement_and_clean_generation(2), Err(Refusal::Busy));
      t.connection_lost();
      assert_eq!(t.acknowledge(ticket), Err(Refusal::Stale));
      assert_eq!(t.status, Status::RecoveryRequired);
      assert!(t.pending.is_none());
   }
}

#[cfg(test)]
#[path = "volume_coordinator.rs"]
mod coordinator;
