//! Test-only coordinator contract. One verified foreground voice generation,
//! one outstanding operation globally, no native pointers or native calls.
//! The proof-named methods consume assertions from a future executor; they
//! do not establish native identity, queue quiescence or teardown themselves.

use std::collections::BTreeMap;

use super::{Intent, Refusal, Status, Ticket, Transaction, VoiceKey};
use super::super::{AccountId, Preferences, MAX_OVERRIDES};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Session {
   account: AccountId,
   generation: u64,
   connected: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Blocked {
   Disabled,
   NoLiveSession,
   WrongAccount,
   OldGenerationNotRetired,
   Stale,
   Busy,
   QueueNotDrained,
   RecoveryRequired,
   NoPreference,
   Capacity,
   Transaction(Refusal),
}

impl From<Refusal> for Blocked {
   fn from(value: Refusal) -> Self {
      Self::Transaction(value)
   }
}

#[derive(Default)]
struct Coordinator {
   enabled: bool,
   session: Option<Session>,
   last_generation: u64,
   ledger: BTreeMap<VoiceKey, Transaction>,
   inflight: Option<Ticket>,
   // A failed operation may have queued work that has not run yet.
   // Require proof for THIS ticket, not merely the current generation.
   drain: Option<Ticket>,
}

impl Coordinator {
   /// Does not infer stock state from a join event. The executor must
   /// independently prove that this generation is live, clean and bound
   /// to the foreground account. Generations cannot be reused.
   fn open_verified_clean(&mut self, account: AccountId, generation: u64) -> Result<(), Blocked> {
      if self.session.is_some() {
         return Err(Blocked::OldGenerationNotRetired);
      }
      if generation <= self.last_generation {
         return Err(Blocked::Stale);
      }
      self.session = Some(Session { account, generation, connected: true });
      self.last_generation = generation;
      Ok(())
   }

   fn enable(&mut self) -> Result<(), Blocked> {
      if self.enabled {
         return Ok(());
      }
      if !self.disable_settled() {
         return Err(Blocked::RecoveryRequired);
      }
      self.enabled = true;
      Ok(())
   }

   /// Stop issuing new apply intents immediately. Pending work still
   /// needs a correlated completion or explicit failure and recovery.
   fn disable(&mut self) {
      self.enabled = false;
   }

   fn disable_settled(&self) -> bool {
      !self.enabled && self.inflight.is_none() && self.drain.is_none()
         && self.ledger.values().all(|t| t.status == Status::Stock)
   }

   fn restore_candidates(&self) -> Vec<VoiceKey> {
      // Advisory only. A candidate is not permission to issue a command.
      self.ledger.iter().filter_map(|(&key, t)|
         (t.status != Status::Stock && t.pending.is_none()).then_some(key)
      ).collect()
   }

   fn live_for(&self, key: VoiceKey) -> Result<Session, Blocked> {
      let session = self.session.filter(|s| s.connected).ok_or(Blocked::NoLiveSession)?;
      if session.account != key.account {
         return Err(Blocked::WrongAccount);
      }
      Ok(session)
   }

   fn ready_for(&self, key: VoiceKey) -> Result<Session, Blocked> {
      let session = self.live_for(key)?;
      if self.inflight.is_some() {
         return Err(Blocked::Busy);
      }
      if self.drain.is_some() {
         return Err(Blocked::QueueNotDrained);
      }
      Ok(session)
   }

   fn begin_apply(&mut self, prefs: &Preferences, key: VoiceKey) -> Result<Ticket, Blocked> {
      if !self.enabled {
         return Err(Blocked::Disabled);
      }
      let session = self.ready_for(key)?;
      if self.ledger.values().any(|t| t.status == Status::RecoveryRequired) {
         return Err(Blocked::RecoveryRequired);
      }
      let plan = prefs.desired_overlay(key, true).ok_or(Blocked::NoPreference)?;
      let intent = Intent::Apply(plan);
      let ticket = if let Some(t) = self.ledger.get_mut(&key) {
         t.begin(intent)?
      } else {
         // Retain even clean entries for this generation: evicting them
         // would allow sequence reuse and collision with stale tickets.
         if self.ledger.len() >= MAX_OVERRIDES {
            return Err(Blocked::Capacity);
         }
         let mut t = Transaction::new(key, session.generation).expect("verified generation");
         let ticket = t.begin(intent)?;
         self.ledger.insert(key, t);
         ticket
      };
      self.inflight = Some(ticket);
      Ok(ticket)
   }

   fn begin_restore(&mut self, key: VoiceKey) -> Result<Ticket, Blocked> {
      self.ready_for(key)?;
      let t = self.ledger.get_mut(&key).ok_or(Refusal::AlreadyStock)?;
      let ticket = t.begin(Intent::Restore)?;
      self.inflight = Some(ticket);
      Ok(ticket)
   }

   fn event(&mut self, ticket: Ticket,
      update: impl FnOnce(&mut Transaction) -> Result<(), Refusal>,
   ) -> Result<(), Blocked> {
      if self.inflight != Some(ticket) {
         return Err(Blocked::Stale);
      }
      self.live_for(ticket.key)?;
      let t = self.ledger.get_mut(&ticket.key).ok_or(Blocked::Stale)?;
      let result = update(t);
      if t.pending.is_none() {
         self.inflight = None;
         if t.status == Status::RecoveryRequired {
            self.drain = Some(ticket);
         }
      }
      result.map_err(Blocked::from)
   }

   fn acknowledge(&mut self, ticket: Ticket) -> Result<(), Blocked> {
      self.event(ticket, |t| t.acknowledge(ticket))
   }

   fn observe_final(&mut self, ticket: Ticket, stock: f32, output: f32) -> Result<(), Blocked> {
      self.event(ticket, |t| t.observe_final(ticket, stock, output))
   }

   fn fail(&mut self, ticket: Ticket) -> Result<(), Blocked> {
      self.event(ticket, |t| t.fail(ticket))
   }

   /// External executor must prove no queued work from this failed
   /// operation can later modify the active generation. This does not
   /// prove stock gain; it only permits a new restore transaction.
   fn verified_queue_drained(&mut self, ticket: Ticket) -> Result<(), Blocked> {
      if self.drain != Some(ticket) {
         return Err(Blocked::Stale);
      }
      self.live_for(ticket.key)?;
      self.drain = None;
      Ok(())
   }

   /// Also use on foreground-account loss. No further commands may be
   /// sent against this session, even for restoration.
   fn connection_lost(&mut self, generation: u64) -> Result<(), Blocked> {
      let session = self.session.as_mut().filter(|s| s.generation == generation)
         .ok_or(Blocked::Stale)?;
      session.connected = false;
      self.enabled = false;
      if let Some(ticket) = self.inflight.take() {
         self.drain = Some(ticket);
      }
      for t in self.ledger.values_mut() {
         t.connection_lost();
      }
      Ok(())
   }

   /// External proof that ALL old objects and queued work are retired.
   /// Not synonymous with disconnect, account change or elapsed time.
   fn verified_retired(&mut self, generation: u64) -> Result<(), Blocked> {
      let session = self.session.filter(|s| s.generation == generation)
         .ok_or(Blocked::Stale)?;
      if session.connected || self.inflight.is_some() {
         return Err(Blocked::OldGenerationNotRetired);
      }
      self.ledger.clear();
      self.drain = None;
      self.session = None;
      Ok(())
   }
}

#[cfg(test)]
mod tests {
   use super::*;
   use super::super::super::super::UiVolume;
   use super::super::super::VolumePlan;

   const MAX: f32 = 1.9952623;

   fn account(id: &str) -> AccountId {
      AccountId::new(id).unwrap()
   }

   fn key(owner: &str, user: &str) -> VoiceKey {
      VoiceKey::new(account(owner), user).unwrap()
   }

   fn setup() -> (Coordinator, Preferences, VoiceKey, VoiceKey) {
      let mut c = Coordinator::default();
      c.open_verified_clean(account("1"), 1).unwrap();
      c.enable().unwrap();
      let mut p = Preferences::default();
      let a = key("1", "2");
      let b = key("1", "3");
      p.select(a, 400.0).unwrap();
      p.select(b, 250.0).unwrap();
      (c, p, a, b)
   }

   fn complete_apply(c: &mut Coordinator, p: &Preferences, key: VoiceKey) -> Ticket {
      let plan = p.desired_overlay(key, true).unwrap();
      let ticket = c.begin_apply(p, key).unwrap();
      c.acknowledge(ticket).unwrap();
      c.observe_final(ticket, MAX, plan.replacement_for_verified_stock(MAX).unwrap()).unwrap();
      ticket
   }

   fn complete_restore(c: &mut Coordinator, key: VoiceKey) -> Ticket {
      let ticket = c.begin_restore(key).unwrap();
      c.observe_final(ticket, MAX, MAX).unwrap();
      c.acknowledge(ticket).unwrap();
      ticket
   }

   #[test]
   fn initial_state_is_disabled_and_needs_live_generation() {
      let mut c = Coordinator::default();
      let p = Preferences::default();
      let a = key("1", "2");
      assert!(c.disable_settled());
      assert_eq!(c.begin_apply(&p, a), Err(Blocked::Disabled));
      c.enable().unwrap();
      assert_eq!(c.begin_apply(&p, a), Err(Blocked::NoLiveSession));
      assert_eq!(c.open_verified_clean(account("1"), 0), Err(Blocked::Stale));
   }

   #[test]
   fn operations_are_serialized_across_participants() {
      let (mut c, p, a, b) = setup();
      let ticket = c.begin_apply(&p, a).unwrap();
      assert_eq!(c.begin_apply(&p, b), Err(Blocked::Busy));
      c.acknowledge(ticket).unwrap();
      assert_eq!(c.begin_apply(&p, b), Err(Blocked::Busy));
      c.observe_final(ticket, MAX, MAX * 2.0).unwrap();
      complete_apply(&mut c, &p, b);
      assert_eq!(c.restore_candidates(), vec![a, b]);
   }

   #[test]
   fn disable_drains_all_targets_before_settled() {
      let (mut c, p, a, b) = setup();
      complete_apply(&mut c, &p, a);
      complete_apply(&mut c, &p, b);
      c.disable();
      assert!(!c.disable_settled());
      assert_eq!(c.begin_apply(&p, a), Err(Blocked::Disabled));
      assert_eq!(c.enable(), Err(Blocked::RecoveryRequired));
      complete_restore(&mut c, a);
      assert!(!c.disable_settled());
      assert_eq!(c.restore_candidates(), vec![b]);
      complete_restore(&mut c, b);
      assert!(c.disable_settled());
      assert!(p.stored(a).is_some());
      c.enable().unwrap();
      complete_apply(&mut c, &p, a);
   }

   #[test]
   fn disable_during_inflight_does_not_discard_obligation() {
      let (mut c, p, a, _) = setup();
      let ticket = c.begin_apply(&p, a).unwrap();
      c.disable();
      assert!(!c.disable_settled());
      assert_eq!(c.begin_restore(a), Err(Blocked::Busy));
      c.observe_final(ticket, MAX, MAX * 2.0).unwrap();
      c.acknowledge(ticket).unwrap();
      assert_eq!(c.restore_candidates(), vec![a]);
      complete_restore(&mut c, a);
      assert!(c.disable_settled());
   }

   #[test]
   fn timeout_needs_exact_queue_drain_then_recovery() {
      let (mut c, p, a, b) = setup();
      let first = c.begin_apply(&p, a).unwrap();
      c.fail(first).unwrap();
      assert_eq!(c.begin_restore(a), Err(Blocked::QueueNotDrained));
      assert_eq!(c.begin_apply(&p, b), Err(Blocked::QueueNotDrained));
      c.verified_queue_drained(first).unwrap();
      assert_eq!(c.begin_apply(&p, b), Err(Blocked::RecoveryRequired));
      let restore = c.begin_restore(a).unwrap();
      c.fail(restore).unwrap();
      assert_eq!(c.verified_queue_drained(first), Err(Blocked::Stale));
      assert_eq!(c.begin_restore(a), Err(Blocked::QueueNotDrained));
      c.verified_queue_drained(restore).unwrap();
      complete_restore(&mut c, a);
      complete_apply(&mut c, &p, b);
   }

   #[test]
   fn mismatched_final_evidence_also_requires_drain() {
      let (mut c, p, a, _) = setup();
      let ticket = c.begin_apply(&p, a).unwrap();
      c.acknowledge(ticket).unwrap();
      assert_eq!(c.observe_final(ticket, MAX, MAX), Err(Blocked::Transaction(Refusal::EvidenceMismatch)));
      assert_eq!(c.begin_restore(a), Err(Blocked::QueueNotDrained));
      c.verified_queue_drained(ticket).unwrap();
      complete_restore(&mut c, a);
   }

   #[test]
   fn stale_ticket_cannot_change_other_inflight_operation() {
      let (mut c, p, a, b) = setup();
      let old = complete_apply(&mut c, &p, a);
      let ticket = c.begin_apply(&p, b).unwrap();
      assert_eq!(c.acknowledge(old), Err(Blocked::Stale));
      assert_eq!(c.observe_final(old, MAX, MAX * 2.0), Err(Blocked::Stale));
      assert_eq!(c.fail(old), Err(Blocked::Stale));
      assert_eq!(c.inflight, Some(ticket));
      assert!(c.drain.is_none());
   }

   #[test]
   fn account_switch_requires_retirement_and_new_generation() {
      let (mut c, mut p, a, _) = setup();
      let other = key("4", "2");
      p.select(other, 300.0).unwrap();
      complete_apply(&mut c, &p, a);
      assert_eq!(c.begin_apply(&p, other), Err(Blocked::WrongAccount));
      assert_eq!(c.open_verified_clean(account("4"), 2), Err(Blocked::OldGenerationNotRetired));
      assert_eq!(c.verified_retired(1), Err(Blocked::OldGenerationNotRetired));
      c.connection_lost(1).unwrap();
      assert!(!c.disable_settled());
      assert_eq!(c.begin_restore(a), Err(Blocked::NoLiveSession));
      assert_eq!(c.open_verified_clean(account("4"), 2), Err(Blocked::OldGenerationNotRetired));
      c.verified_retired(1).unwrap();
      assert!(c.disable_settled());
      assert_eq!(c.open_verified_clean(account("4"), 1), Err(Blocked::Stale));
      c.open_verified_clean(account("4"), 2).unwrap();
      c.enable().unwrap();
      assert_eq!(c.begin_apply(&p, a), Err(Blocked::WrongAccount));
      complete_apply(&mut c, &p, other);
   }

   #[test]
   fn old_generation_notifications_cannot_retire_current_session() {
      let (mut c, p, a, _) = setup();
      let old = c.begin_apply(&p, a).unwrap();
      c.connection_lost(1).unwrap();
      assert_eq!(c.acknowledge(old), Err(Blocked::Stale));
      assert_eq!(c.verified_queue_drained(old), Err(Blocked::NoLiveSession));
      c.verified_retired(1).unwrap();
      c.open_verified_clean(account("1"), 2).unwrap();
      c.enable().unwrap();
      let new = c.begin_apply(&p, a).unwrap();
      assert_ne!(old, new);
      assert_eq!(c.connection_lost(1), Err(Blocked::Stale));
      assert_eq!(c.verified_retired(1), Err(Blocked::Stale));
      assert_eq!(c.inflight, Some(new));
   }

   #[test]
   fn preference_change_is_not_applied_state() {
      let (mut c, mut p, a, _) = setup();
      complete_apply(&mut c, &p, a);
      p.select(a, 300.0).unwrap();
      assert_eq!(c.ledger[&a].status, Status::Applied(VolumePlan::from_ui(UiVolume::new(400.0).unwrap())));
      complete_apply(&mut c, &p, a);
      assert_eq!(c.ledger[&a].status, Status::Applied(VolumePlan::from_ui(UiVolume::new(300.0).unwrap())));
      p.select(a, 200.0).unwrap();
      assert_eq!(c.begin_apply(&p, a), Err(Blocked::NoPreference));
      assert_eq!(c.restore_candidates(), vec![a]);
      complete_restore(&mut c, a);
   }

   #[test]
   fn stock_ledger_retains_sequence_and_rejects_stale_completions() {
      let (mut c, p, a, _) = setup();
      let old = complete_apply(&mut c, &p, a);
      let restored = complete_restore(&mut c, a);
      let next = c.begin_apply(&p, a).unwrap();
      assert!(next.sequence > restored.sequence && restored.sequence > old.sequence);
      assert_eq!(c.acknowledge(old), Err(Blocked::Stale));
      assert_eq!(c.acknowledge(restored), Err(Blocked::Stale));
   }

   #[test]
   fn ledger_capacity_never_evicts_clean_ticket_history() {
      let (mut c, mut p, a, _) = setup();
      p.reset_account(account("1"));
      for user in 2..=(MAX_OVERRIDES as u64 + 1) {
         let k = VoiceKey::new(account("1"), &user.to_string()).unwrap();
         p.select(k, 400.0).unwrap();
         complete_apply(&mut c, &p, k);
         complete_restore(&mut c, k);
         p.select(k, 200.0).unwrap();
      }
      let next = VoiceKey::new(account("1"), &(MAX_OVERRIDES as u64 + 2).to_string()).unwrap();
      p.select(next, 400.0).unwrap();
      assert_eq!(c.begin_apply(&p, next), Err(Blocked::Capacity));
      assert_eq!(c.ledger.len(), MAX_OVERRIDES);
      p.select(a, 300.0).unwrap();
      complete_apply(&mut c, &p, a);
   }
}
