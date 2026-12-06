//! Pure, voice-only candidate policy for the stock-state + local overlay
//! design. Test-only until the command/reapply and identity gates pass.
//! No native calls, live account state, persistence, audio samples or hooks.
//! The mathematical stock curve is a reference, not a substitute for
//! native rounding, snap-to-reference, mute or synchronization behavior.

const STOCK_UI_MAX: f64 = 200.0;
const STOCK_RAW_MAX: f64 = 200.0;
const EXTENDED_UI_MAX: f64 = 400.0;
const MAX_OUTPUT_GAIN: f32 = 4.0;
const STOCK_MAX_WINDOW: std::ops::RangeInclusive<f32> = 1.99..=2.0;

/// The UI coordinate and raw native volume are distinct units.
#[derive(Clone, Copy, Debug, PartialEq)]
struct UiVolume(f64);

impl UiVolume {
   fn new(value: f64) -> Option<Self> {
      (0.0..=EXTENDED_UI_MAX).contains(&value)
         .then_some(Self(if value == 0.0 { 0.0 } else { value }))
   }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct StockRaw(f32);

impl StockRaw {
   fn new(value: f32) -> Option<Self> {
      (0.0..=STOCK_RAW_MAX as f32).contains(&value)
         .then_some(Self(if value == 0.0 { 0.0 } else { value }))
   }

   /// Mathematical reference only. The native UI owns actual snapping
   /// and display rounding. Raw 200 is a valid stock value but is
   /// slightly above the mathematical endpoint at UI 200.
   fn ui_reference(self) -> UiVolume {
      let gain = f64::from(self.0) / 100.0;
      let ui = if gain <= 1.0 {
         100.0 * gain.powf(1.0 / 2.8)
      } else {
         100.0 * (1.0 + gain.log10() * 20.0 / 6.0)
      };
      UiVolume(ui.clamp(0.0, STOCK_UI_MAX))
   }
}

/// Nominal native raw units, not an instruction to call set_local_volume.
/// The setter's input units and same-value semantics remain runtime gates.
fn stock_reference(ui: UiVolume) -> Option<StockRaw> {
   if ui.0 > STOCK_UI_MAX {
      return None;
   }
   let ratio = ui.0 / 100.0;
   let gain = if ratio <= 1.0 {
      ratio.powf(2.8)
   } else {
      10.0_f64.powf((ratio - 1.0) * 6.0 / 20.0)
   };
   StockRaw::new((100.0 * gain) as f32)
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct VolumePlan {
   /// Only a reference coordinate for the stock producer.
   stock_ui: UiVolume,
   /// Extended preference is absent at or below 200. Do not persist gain.
   extra_multiplier: Option<f64>,
}

impl VolumePlan {
   fn from_ui(ui: UiVolume) -> Self {
      Self {
         stock_ui: UiVolume(ui.0.min(STOCK_UI_MAX)),
         extra_multiplier: (ui.0 > STOCK_UI_MAX).then_some(ui.0 / STOCK_UI_MAX),
      }
   }

   fn ui(self) -> UiVolume {
      UiVolume(self.stock_ui.0 * self.extra_multiplier.unwrap_or(1.0))
   }

   fn raw_reference(self) -> StockRaw {
      // from_ui constructs a bounded stock coordinate.
      stock_reference(self.stock_ui).expect("bounded stock coordinate")
   }

   /// Reference for UI/math tests, NOT an audio measurement.
   fn nominal_gain(self) -> f64 {
      f64::from(self.raw_reference().0) / 100.0 * self.extra_multiplier.unwrap_or(1.0)
   }

   /// Candidate only, assuming an independently validated live voice
   /// identity and eligible ordinary update. This function cannot prove
   /// either and must not be used by a hook until those gates are met.
   /// None means leave the original scalar untouched (including mute).
   /// The near-max window and 4.0 ceiling match the bounded experiment.
   fn replacement_for_verified_stock(self, observed_gain: f32) -> Option<f32> {
      let multiplier = self.extra_multiplier?;
      if !STOCK_MAX_WINDOW.contains(&observed_gain) {
         return None;
      }
      let output = (f64::from(observed_gain) * multiplier) as f32;
      (output > observed_gain && output <= MAX_OUTPUT_GAIN).then_some(output)
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn ui(value: f64) -> UiVolume {
      UiVolume::new(value).unwrap()
   }

   fn plan(value: f64) -> VolumePlan {
      VolumePlan::from_ui(ui(value))
   }

   #[test]
   fn stock_raw_matches_independent_getter_checkpoints() {
      // 2498 91dbb106, previously observed raw f32 values, not generated
      // by the model under test.
      assert_eq!(stock_reference(ui(50.0)).unwrap().0.to_bits(), 14.358729_f32.to_bits());
      assert_eq!(stock_reference(ui(200.0)).unwrap().0.to_bits(), 199.52623_f32.to_bits());
      assert_eq!(stock_reference(ui(0.0)), Some(StockRaw(0.0)));
      assert_eq!(stock_reference(ui(100.0)), Some(StockRaw(100.0)));
   }

   #[test]
   fn invalid_coordinates_and_raw_values_are_rejected() {
      for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.01, 400.01] {
         assert!(UiVolume::new(value).is_none());
      }
      for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.01, 200.01] {
         assert!(StockRaw::new(value).is_none());
      }
      assert_eq!(ui(-0.0).0.to_bits(), 0.0_f64.to_bits());
      assert_eq!(StockRaw::new(-0.0).unwrap().0.to_bits(), 0.0_f32.to_bits());
      assert!(stock_reference(ui(201.0)).is_none());
   }

   #[test]
   fn stock_reference_round_trip_and_raw_cap() {
      for i in 0..=2000 {
         let value = f64::from(i) / 10.0;
         let restored = stock_reference(ui(value)).unwrap().ui_reference().0;
         assert!((value - restored).abs() < 0.0001, "{value} -> {restored}");
      }
      assert_eq!(StockRaw::new(200.0).unwrap().ui_reference(), ui(200.0));
   }

   #[test]
   fn extended_plan_keeps_native_stock_coordinate_bounded() {
      for i in 0..=4000 {
         let value = f64::from(i) / 10.0;
         let p = plan(value);
         assert!((p.ui().0 - value).abs() < 1e-10);
         assert!(p.raw_reference().0 <= 200.0);
         if value <= 200.0 {
            assert_eq!(p.stock_ui, ui(value));
            assert_eq!(p.extra_multiplier, None);
         } else {
            assert_eq!(p.stock_ui, ui(200.0));
            assert_eq!(p.raw_reference(), plan(200.0).raw_reference());
            assert!(p.extra_multiplier.is_some_and(|m| m > 1.0 && m <= 2.0));
         }
      }
   }

   #[test]
   fn extension_is_continuous_monotonic_and_bounded() {
      let mut previous = 0.0;
      for i in 0..=4000 {
         let gain = plan(f64::from(i) / 10.0).nominal_gain();
         assert!(gain >= previous && gain <= 4.0);
         previous = gain;
      }
      let base = plan(200.0).nominal_gain();
      assert!((base - plan(199.999).nominal_gain()).abs() < 0.0001);
      assert!((plan(200.001).nominal_gain() - base).abs() < 0.0001);
      assert!((plan(250.0).nominal_gain() - base * 1.25).abs() < 1e-12);
      assert!((plan(300.0).nominal_gain() - base * 1.5).abs() < 1e-12);
      assert!((plan(400.0).nominal_gain() - base * 2.0).abs() < 1e-12);
   }

   #[test]
   fn ordinary_stock_values_never_substitute_gain() {
      for value in [0.0, 50.0, 100.0, 199.0, 200.0] {
         for gain in [0.0, 0.5, 1.9952623, 2.0] {
            assert_eq!(plan(value).replacement_for_verified_stock(gain), None);
         }
      }
   }

   #[test]
   fn extended_candidate_preserves_mute_and_ineligible_input() {
      for value in [201.0, 250.0, 300.0, 400.0] {
         for gain in [0.0, -0.0, 0.5, 1.98, 2.01, -1.0, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(plan(value).replacement_for_verified_stock(gain), None);
         }
      }
   }

   #[test]
   fn extended_candidate_uses_observed_gain_not_synthetic_stock() {
      let input = 1.9952623_f32;
      for (value, factor) in [(201.0, 1.005), (250.0, 1.25), (300.0, 1.5), (400.0, 2.0)] {
         let actual = plan(value).replacement_for_verified_stock(input).unwrap();
         assert!((f64::from(actual) - f64::from(input) * factor).abs() < 0.000001);
      }
      assert_eq!(plan(400.0).replacement_for_verified_stock(2.0), Some(4.0));
   }
}

// Standalone rustc --test and Cargo lib tests exercise the same model.
#[cfg(test)]
#[path = "volume_preferences.rs"]
mod preferences;
