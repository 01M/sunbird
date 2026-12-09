//! Shared UI/gain policy for the Windows voice booster.
//! No native calls or account state. The host must supply the participant's
//! verified stock gain and own application, mute and restoration.

pub const STOCK_MAX: f32 = 200.0;
pub const EXTENDED_MAX: f32 = 400.0;
const MAX_GAIN: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volume(f32);

impl Volume {
   /// Reject invalid input instead of silently turning it into a boost.
   #[must_use]
   pub fn new(percent: f32) -> Option<Self> {
      (0.0..=EXTENDED_MAX)
         .contains(&percent)
         .then_some(Self(percent.max(0.0)))
   }

   #[must_use]
   pub fn percent(self) -> f32 {
      self.0
   }

   /// Below 200, leave the client's volume coordinate untouched.
   /// Extended values retain the ordinary stock maximum.
   #[must_use]
   pub fn stock_percent(self) -> f32 {
      self.0.min(STOCK_MAX)
   }

   /// The extra local multiplier; 300% means 1.5x the stock endpoint.
   #[must_use]
   pub fn extra_multiplier(self) -> f32 {
      (self.0 / STOCK_MAX).max(1.0)
   }

   /// Candidate local gain for the verified stock endpoint only.
   ///
   /// The historical Phoenix trials observed approximately 1.9953 at
   /// stock 200. Do not extrapolate the native UI curve beyond its range.
   /// None means leave the original gain alone, including mute and all
   /// below-stock values. This does not perform an audio operation.
   #[must_use]
   pub fn boosted_gain(self, stock_gain: f32, muted: bool) -> Option<f32> {
      if muted || self.0 <= STOCK_MAX || !(1.99..=2.0).contains(&stock_gain) {
         return None;
      }

      Some((stock_gain * self.extra_multiplier()).min(MAX_GAIN))
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn volume(percent: f32) -> Volume {
      Volume::new(percent).unwrap()
   }

   #[test]
   fn stock_is_unchanged() {
      for percent in 0..=200 {
         let percent = percent as f32;
         let value = volume(percent);
         assert_eq!(value.stock_percent(), percent);
         assert_eq!(value.extra_multiplier(), 1.0);
         assert_eq!(value.boosted_gain(1.9953, false), None);
      }
   }

   #[test]
   fn extended_range_is_bounded_and_monotonic() {
      let mut previous = 1.9953;
      for percent in 201..=400 {
         let value = volume(percent as f32);
         assert_eq!(value.stock_percent(), STOCK_MAX);
         let gain = value.boosted_gain(1.9953, false).unwrap();
         assert!(gain >= previous && gain <= MAX_GAIN);
         previous = gain;
      }
   }

   #[test]
   fn known_endpoints_and_midpoint() {
      assert_eq!(volume(300.0).percent(), 300.0);
      assert_eq!(volume(300.0).boosted_gain(2.0, false), Some(3.0));
      assert_eq!(volume(400.0).boosted_gain(2.0, false), Some(4.0));
      assert!((volume(400.0).boosted_gain(1.9953, false).unwrap() - 3.9906).abs() < 0.00001);
   }

   #[test]
   fn muted_or_non_endpoint_gain_never_boosts() {
      let value = volume(400.0);
      assert_eq!(value.boosted_gain(2.0, true), None);
      for gain in [0.0, 0.5, 1.98, 2.01, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
         assert_eq!(value.boosted_gain(gain, false), None);
      }
   }

   #[test]
   fn invalid_percent_is_rejected() {
      for percent in [-1.0, 400.01, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
         assert!(Volume::new(percent).is_none());
      }
      assert_eq!(volume(-0.0).percent().to_bits(), 0.0_f32.to_bits());
   }
}
