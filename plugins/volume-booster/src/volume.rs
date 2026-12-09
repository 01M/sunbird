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

// The archived native UI forward conversion uses raw = 100 * gain, not
// the displayed slider percentage. These are the observed 2383/2498
// stock endpoint and 2383 extended endpoint, not new runtime evidence.
const STOCK_UI_RAW: f32 = 199.52623;
const EXTENDED_UI_RAW: f32 = 794.3282;
const RAW_TOLERANCE: f32 = 0.001;

/// Split a value from the verified native UI forward path into the
/// unchanged stock coordinate and a local-only extended selection.
/// Do not use this on generic engine or synchronized settings values:
/// those do not establish that the user moved the extended UI slider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NativeSelection {
   raw: f32,
   extended: Option<Volume>,
}

impl NativeSelection {
   #[must_use]
   pub fn from_ui_raw(raw: f32) -> Option<Self> {
      if !(0.0..=EXTENDED_UI_RAW + RAW_TOLERANCE).contains(&raw) {
         return None;
      }
      if raw <= STOCK_UI_RAW + RAW_TOLERANCE {
         return Some(Self { raw: raw.max(0.0), extended: None });
      }

      // Historical forward curve above 100%:
      // raw = 100 * 10^((percent / 100 - 1) * 6 / 20).
      let percent = 100.0 * (1.0 + (raw / 100.0).log10() * (20.0 / 6.0));
      let volume = Volume::new(percent.min(EXTENDED_MAX))?;
      if volume.percent() <= STOCK_MAX {
         return None;
      }

      Some(Self {
         raw: raw.min(EXTENDED_UI_RAW),
         extended: Some(volume),
      })
   }

   /// Only this value may be passed to the normal volume-state path.
   /// Extended selections retain the observed stock UI endpoint.
   #[must_use]
   pub fn stock_raw(self) -> f32 {
      if self.extended.is_some() {
         STOCK_UI_RAW
      } else {
         self.raw
      }
   }

   /// Extended readback is for the local UI only.
   #[must_use]
   pub fn extended(self) -> Option<Volume> {
      self.extended
   }

   /// The original extended UI coordinate for local menu readback.
   #[must_use]
   pub fn display_raw(self) -> f32 {
      self.raw
   }

   /// Feed the existing gain policy only the verified stock scalar.
   /// The host still owns participant/session identity and restoration.
   #[must_use]
   pub fn boosted_gain(self, stock_gain: f32, muted: bool) -> Option<f32> {
      self.extended?.boosted_gain(stock_gain, muted)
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

   #[test]
   fn native_ui_stock_raw_passes_unchanged() {
      for raw in [0.0, 14.358729, 100.0, STOCK_UI_RAW] {
         let selection = NativeSelection::from_ui_raw(raw).unwrap();
         assert_eq!(selection.stock_raw(), raw);
         assert_eq!(selection.display_raw(), raw);
         assert_eq!(selection.extended(), None);
         assert_eq!(selection.boosted_gain(1.9952623, false), None);
      }
   }

   #[test]
   fn native_ui_curve_maps_to_continuous_local_gain() {
      let mut previous = 1.9952623;
      for percent in 201..=400 {
         let percent = percent as f32;
         let raw = 100.0 * 10.0_f32.powf((percent / 100.0 - 1.0) * 6.0 / 20.0);
         let selection = NativeSelection::from_ui_raw(raw).unwrap();
         let restored = selection.extended().unwrap();
         assert!((restored.percent() - percent).abs() < 0.001);
         assert_eq!(selection.stock_raw(), STOCK_UI_RAW);
         assert!((selection.display_raw() - raw).abs() < RAW_TOLERANCE);
         let gain = selection.boosted_gain(1.9952623, false).unwrap();
         assert!(gain > previous && gain <= 4.0);
         assert!((gain - 1.9952623 * percent / 200.0).abs() < 0.00001);
         assert_eq!(selection.boosted_gain(1.9952623, true), None);
         previous = gain;
      }
      assert!((previous - 3.9905245).abs() < 0.00001);
   }

   #[test]
   fn native_ui_observed_max_and_invalid_raw() {
      let selection = NativeSelection::from_ui_raw(794.3282).unwrap();
      assert!((selection.extended().unwrap().percent() - 400.0).abs() < 0.001);
      assert_eq!(selection.stock_raw(), STOCK_UI_RAW);
      for raw in [-1.0, 795.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
         assert_eq!(NativeSelection::from_ui_raw(raw), None);
      }
      assert_eq!(selection.boosted_gain(0.0, false), None);
      assert_eq!(selection.boosted_gain(1.0, false), None);
   }

}
