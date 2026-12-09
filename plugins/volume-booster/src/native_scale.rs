//! Pure Native First voice-scale policy, shared by the plugin and offline checks.
//! This module does not access a client, apply gain, or own participant state.
//! The caller supplies the maximum gain; the product maximum is not decided.

pub const STOCK_PERCENT: f32 = 200.0;
pub const STOCK_ENDPOINT_RAW: f32 = 199.526_23;
pub const STOCK_RAW_CAP: f32 = 200.0;
pub const MAX_PERCENT: f32 = 400.0;
pub const RAW_PER_GAIN: f32 = 100.0;

/// Extended integer slider steps, joined to the observed stock endpoint.
#[derive(Clone, Copy, Debug)]
pub struct NativeVoiceScale {
   max_raw: f32,
}

impl NativeVoiceScale {
   /// Reject a maximum that cannot distinguish the first extended step from
   /// the full stock raw range. This is a representability check, not a
   /// declaration that an arbitrary gain is safe or supported by the host.
   #[must_use]
   pub fn new(max_gain: f32) -> Option<Self> {
      let scale = Self { max_raw: max_gain * RAW_PER_GAIN };
      scale.encode_extended(201.0)?;
      Some(scale)
   }

   #[must_use]
   pub const fn max_raw(&self) -> f32 {
      self.max_raw
   }

   /// Encode an integer UI step above stock. None is returned for stock
   /// values, fractional steps and invalid input; the stock path is unchanged.
   #[must_use]
   pub fn encode_extended(&self, percent: f32) -> Option<f32> {
      if !(201.0..=MAX_PERCENT).contains(&percent)
         || percent.fract() != 0.0
         || !self.max_raw.is_finite()
      {
         return None;
      }
      let fraction = (percent - STOCK_PERCENT) / (MAX_PERCENT - STOCK_PERCENT);
      let raw = (self.max_raw - STOCK_ENDPOINT_RAW).mul_add(fraction, STOCK_ENDPOINT_RAW);
      (raw > STOCK_RAW_CAP).then_some(raw.min(self.max_raw))
   }

   /// Invert the extended coordinate, leaving all stock coordinates to the
   /// original conversion. Round the result to the native whole-percent step
   /// only at the UI boundary.
   #[must_use]
   pub fn decode_extended(&self, raw: f32) -> Option<f32> {
      if !(STOCK_RAW_CAP..=self.max_raw).contains(&raw) || raw <= STOCK_RAW_CAP {
         return None;
      }
      let fraction = (raw - STOCK_ENDPOINT_RAW) / (self.max_raw - STOCK_ENDPOINT_RAW);
      Some((MAX_PERCENT - STOCK_PERCENT).mul_add(fraction, STOCK_PERCENT))
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   const TRIAL_GAIN: f32 = 3.990_524_5;

   #[test]
   fn extended_mapping_reserves_the_entire_stock_raw_range() {
      let scale = NativeVoiceScale::new(TRIAL_GAIN).unwrap();
      for raw in [0.0, STOCK_ENDPOINT_RAW, STOCK_RAW_CAP, f32::NAN, f32::INFINITY] {
         assert_eq!(scale.decode_extended(raw), None);
      }
      assert_eq!(scale.encode_extended(200.0), None);
      assert!(scale.encode_extended(201.0).unwrap() > STOCK_RAW_CAP);
      let endpoint = scale.encode_extended(MAX_PERCENT).unwrap();
      assert_eq!(scale.decode_extended(endpoint), Some(MAX_PERCENT));
      assert!(NativeVoiceScale::new(2.0).is_none());
      assert!(NativeVoiceScale::new(f32::INFINITY).is_none());
   }

   #[test]
   fn whole_steps_round_trip_at_both_reference_maxima() {
      for max_gain in [TRIAL_GAIN, 7.943_282] {
         let scale = NativeVoiceScale::new(max_gain).unwrap();
         let mut previous = STOCK_RAW_CAP;
         for step in 201_u16..=400 {
            let percent = f32::from(step);
            let raw = scale.encode_extended(percent).unwrap();
            let readback = scale.decode_extended(raw).unwrap();
            assert!(raw > previous && raw <= scale.max_raw());
            assert!((readback - percent).abs() < 0.001);
            assert_eq!(readback.round().to_bits(), percent.to_bits());
            previous = raw;
         }
         assert_eq!(previous.to_bits(), scale.max_raw().to_bits());
      }
   }

   #[test]
   fn invalid_or_fractional_inputs_are_not_extended_values() {
      let scale = NativeVoiceScale::new(TRIAL_GAIN).unwrap();
      for percent in [-1.0, 0.0, 199.0, 200.5, 201.5, 400.01, f32::NAN, f32::INFINITY] {
         assert_eq!(scale.encode_extended(percent), None);
      }
      for raw in [-1.0, scale.max_raw() + 1.0, f32::NEG_INFINITY] {
         assert_eq!(scale.decode_extended(raw), None);
      }
      for gain in [f32::NAN, f32::NEG_INFINITY, f32::MAX, 0.0, -1.0] {
         assert!(NativeVoiceScale::new(gain).is_none());
      }
   }
}
