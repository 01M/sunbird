//! In-memory candidate preference policy, voice only.
//! No native account lookup, disk storage, audio state or command execution.
//! A requested overlay is not evidence that it is currently applied.

use std::{collections::BTreeMap, num::NonZeroU64};

use super::{STOCK_UI_MAX, UiVolume, VolumePlan};

/// Provisional total bound across all accounts. No implicit eviction.
const MAX_OVERRIDES: usize = 4096;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct AccountId(NonZeroU64);

fn canonical_id(text: &str) -> Option<NonZeroU64> {
   let id = NonZeroU64::new(text.parse().ok()?)?;
   (id.to_string() == text).then_some(id)
}

impl AccountId {
   fn new(text: &str) -> Option<Self> {
      canonical_id(text).map(Self)
   }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
struct VoiceKey {
   account: AccountId,
   user: NonZeroU64,
}

impl VoiceKey {
   fn new(account: AccountId, user: &str) -> Option<Self> {
      let user = canonical_id(user)?;
      (account.0 != user).then_some(Self { account, user })
   }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum OverlayChange {
   Unchanged,
   Set,
   Removed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SelectionError {
   InvalidCoordinate,
   Capacity,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Selection {
   // Desired stock/overlay plan, not a command or applied state.
   plan: VolumePlan,
   change: OverlayChange,
}

#[derive(Default)]
struct Preferences {
   // Only extended UI coordinates. Native stock settings stay in Phoenix.
   entries: BTreeMap<VoiceKey, UiVolume>,
}

impl Preferences {
   /// Explicit user selection only. Never invoke this for a native mute,
   /// incoming sync event, getter readback, account switch or reconnect.
   /// Capacity/validation errors leave all preferences unchanged.
   fn select(&mut self, key: VoiceKey, coordinate: f64) -> Result<Selection, SelectionError> {
      let ui = UiVolume::new(coordinate).ok_or(SelectionError::InvalidCoordinate)?;
      let change = if ui.0 <= STOCK_UI_MAX {
         if self.entries.remove(&key).is_some() {
            OverlayChange::Removed
         } else {
            OverlayChange::Unchanged
         }
      } else if self.entries.get(&key) == Some(&ui) {
         OverlayChange::Unchanged
      } else {
         if !self.entries.contains_key(&key) && self.entries.len() >= MAX_OVERRIDES {
            return Err(SelectionError::Capacity);
         }
         self.entries.insert(key, ui);
         OverlayChange::Set
      };
      Ok(Selection { plan: VolumePlan::from_ui(ui), change })
   }

   fn stored(&self, key: VoiceKey) -> Option<UiVolume> {
      self.entries.get(&key).copied()
   }

   /// Desired overlay only, with no inference about current native state.
   /// Disabled preferences are dormant, not deleted. A future executor
   /// must separately prove identity, mute/stock state and rollback.
   fn desired_overlay(&self, key: VoiceKey, enabled: bool) -> Option<VolumePlan> {
      if !enabled {
         return None;
      }
      self.stored(key).map(VolumePlan::from_ui)
   }

   /// Explicit reset of one account. No other account's entries touched.
   /// This does NOT restore any live gain; executor must handle that.
   fn reset_account(&mut self, account: AccountId) -> usize {
      let before = self.entries.len();
      self.entries.retain(|key, _| key.account != account);
      before - self.entries.len()
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn account(id: &str) -> AccountId {
      AccountId::new(id).unwrap()
   }

   fn key(owner: &str, user: &str) -> VoiceKey {
      VoiceKey::new(account(owner), user).unwrap()
   }

   #[test]
   fn canonical_keys_reject_invalid_self_and_precision_loss() {
      for bad in ["", "0", "01", "+1", "-1", " 1", "1 ", "1.0", "18446744073709551616"] {
         assert!(AccountId::new(bad).is_none());
         assert!(VoiceKey::new(account("1"), bad).is_none());
      }
      assert!(VoiceKey::new(account("1"), "1").is_none());
      assert_ne!(key("1", "9007199254740992"), key("1", "9007199254740993"));
      assert!(AccountId::new("18446744073709551615").is_some());
   }

   #[test]
   fn same_user_in_different_accounts_is_independent() {
      let mut prefs = Preferences::default();
      let a = key("1", "3");
      let b = key("2", "3");
      prefs.select(a, 250.0).unwrap();
      assert_eq!(prefs.stored(b), None);
      prefs.select(b, 400.0).unwrap();
      assert_eq!(prefs.stored(a), UiVolume::new(250.0));
      assert_eq!(prefs.stored(b), UiVolume::new(400.0));
      prefs.select(a, 100.0).unwrap();
      assert_eq!(prefs.stored(a), None);
      assert_eq!(prefs.stored(b), UiVolume::new(400.0));
   }

   #[test]
   fn two_participants_have_independent_overlay_preferences() {
      let mut prefs = Preferences::default();
      let a = key("1", "2");
      let b = key("1", "3");
      prefs.select(a, 400.0).unwrap();
      prefs.select(b, 250.0).unwrap();
      assert_eq!(prefs.select(a, 300.0).unwrap().change, OverlayChange::Set);
      assert_eq!(prefs.stored(a), UiVolume::new(300.0));
      assert_eq!(prefs.stored(b), UiVolume::new(250.0));
   }

   #[test]
   fn stock_selection_removes_only_overlay_and_returns_stock_plan() {
      let mut prefs = Preferences::default();
      let a = key("1", "2");
      for stock in [0.0, 50.0, 100.0, 199.0, 200.0] {
         prefs.select(a, 400.0).unwrap();
         let result = prefs.select(a, stock).unwrap();
         assert_eq!(result.change, OverlayChange::Removed);
         assert_eq!(result.plan.stock_ui, UiVolume::new(stock).unwrap());
         assert_eq!(result.plan.extra_multiplier, None);
         assert_eq!(prefs.stored(a), None);
         // No overlay change does not mean the stock producer can skip.
         assert_eq!(prefs.select(a, stock).unwrap().change, OverlayChange::Unchanged);
      }
   }

   #[test]
   fn repeated_selection_and_distinct_extended_edits() {
      let mut prefs = Preferences::default();
      let a = key("1", "2");
      let first = prefs.select(a, 250.0).unwrap();
      assert_eq!(first.change, OverlayChange::Set);
      assert_eq!(prefs.select(a, 250.0).unwrap().change, OverlayChange::Unchanged);
      let second = prefs.select(a, 300.0).unwrap();
      assert_eq!(second.change, OverlayChange::Set);
      assert_eq!(first.plan.stock_ui, second.plan.stock_ui);
      assert_ne!(first.plan.extra_multiplier, second.plan.extra_multiplier);
   }

   #[test]
   fn disable_and_reenable_are_dormant_projection_only() {
      let mut prefs = Preferences::default();
      let a = key("1", "2");
      prefs.select(a, 350.0).unwrap();
      assert_eq!(prefs.desired_overlay(a, false), None);
      assert_eq!(prefs.stored(a), UiVolume::new(350.0));
      assert_eq!(prefs.desired_overlay(a, true), Some(VolumePlan::from_ui(UiVolume::new(350.0).unwrap())));
      assert_eq!(prefs.desired_overlay(key("2", "3"), true), None);
   }

   #[test]
   fn invalid_edits_do_not_mutate_existing_preferences() {
      let mut prefs = Preferences::default();
      let a = key("1", "2");
      prefs.select(a, 250.0).unwrap();
      for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, 401.0] {
         assert_eq!(prefs.select(a, invalid), Err(SelectionError::InvalidCoordinate));
         assert_eq!(prefs.stored(a), UiVolume::new(250.0));
      }
   }

   #[test]
   fn account_reset_is_explicit_and_scoped() {
      let mut prefs = Preferences::default();
      prefs.select(key("1", "2"), 250.0).unwrap();
      prefs.select(key("1", "3"), 300.0).unwrap();
      prefs.select(key("2", "3"), 400.0).unwrap();
      assert_eq!(prefs.reset_account(account("1")), 2);
      assert_eq!(prefs.reset_account(account("1")), 0);
      assert_eq!(prefs.stored(key("2", "3")), UiVolume::new(400.0));
   }

   #[test]
   fn capacity_rejects_new_entries_without_eviction_or_blocking_existing_edits() {
      let mut prefs = Preferences::default();
      let owner = account("1");
      for user in 2..=(MAX_OVERRIDES as u64 + 1) {
         prefs.select(VoiceKey::new(owner, &user.to_string()).unwrap(), 250.0).unwrap();
      }
      let existing = key("1", "2");
      let new = VoiceKey::new(owner, &(MAX_OVERRIDES as u64 + 2).to_string()).unwrap();
      assert_eq!(prefs.select(new, 300.0), Err(SelectionError::Capacity));
      assert_eq!(prefs.entries.len(), MAX_OVERRIDES);
      assert_eq!(prefs.stored(existing), UiVolume::new(250.0));
      assert_eq!(prefs.select(existing, 400.0).unwrap().change, OverlayChange::Set);
      assert_eq!(prefs.select(existing, 200.0).unwrap().change, OverlayChange::Removed);
      assert_eq!(prefs.select(new, 300.0).unwrap().change, OverlayChange::Set);
      assert_eq!(prefs.entries.len(), MAX_OVERRIDES);
   }
}

#[cfg(test)]
#[path = "volume_transaction.rs"]
mod transaction;

#[cfg(test)]
#[path = "volume_storage.rs"]
mod storage;
