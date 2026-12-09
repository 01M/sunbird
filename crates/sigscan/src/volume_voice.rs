use misstep::ResultExt;
use phoenix_hook::image::Image;
use phoenix_sigs::locate::volume_boost;

const STOCK_PERCENT: f32 = 200.0;
const STOCK_ENDPOINT_RAW: f32 = 199.52623;
const STOCK_RAW_CAP: f32 = 200.0;
const MAX_PERCENT: f32 = 400.0;
const RAW_PER_GAIN: f32 = 100.0;

struct NativeVoiceScale {
   max_raw: f32,
}

impl NativeVoiceScale {
   fn new(max_gain: f32) -> Option<Self> {
      let scale = Self { max_raw: max_gain * RAW_PER_GAIN };
      // The first extended whole-percent step must be distinguishable from
      // any raw value saved by the stock client.
      scale.encode_extended(201.0)?;
      Some(scale)
   }

   fn encode_extended(&self, percent: f32) -> Option<f32> {
      if !(201.0..=MAX_PERCENT).contains(&percent) || !self.max_raw.is_finite() {
         return None;
      }
      let fraction = (percent - STOCK_PERCENT) / (MAX_PERCENT - STOCK_PERCENT);
      let raw = (self.max_raw - STOCK_ENDPOINT_RAW).mul_add(fraction, STOCK_ENDPOINT_RAW);
      (raw > STOCK_RAW_CAP).then_some(raw.min(self.max_raw))
   }

   fn decode_extended(&self, raw: f32) -> Option<f32> {
      if !(STOCK_RAW_CAP..=self.max_raw).contains(&raw) || raw <= STOCK_RAW_CAP {
         return None;
      }
      let fraction = (raw - STOCK_ENDPOINT_RAW) / (self.max_raw - STOCK_ENDPOINT_RAW);
      Some((MAX_PERCENT - STOCK_PERCENT).mul_add(fraction, STOCK_PERCENT))
   }
}

pub(super) fn check(image: &Image<'_>, gain_arg: &str, base: usize) -> misstep::Result<()> {
   let gain = gain_arg.parse::<f32>().context("invalid trial gain at 400%")?;
   let Some(scale) = NativeVoiceScale::new(gain) else {
      misstep::bail!("trial gain cannot represent 201% above the stock raw range");
   };
   let ui = volume_boost::locate(image).map_err(misstep::Report::msg)?;
   let forward = volume_boost::locate_forward_capture_2498(image, ui)
      .map_err(misstep::Report::msg)?;
   let convert = volume_boost::locate_voice_gain_conversion_2498(image)
      .map_err(misstep::Report::msg)?;
   let scope = volume_boost::locate_scope_evidence_2498(image).map_err(misstep::Report::msg)?;
   for (name, site) in [
      ("UI readback", ui.inverse_call),
      ("UI write", forward),
      ("Audio conversion", convert),
      ("Audio apply", scope.update),
      ("Audio reapply", scope.replay),
   ] {
      println!("{name:17} RVA {:#x}", site - base);
   }

   let mut previous = STOCK_RAW_CAP;
   for step in 201_u16..=400 {
      let percent = f32::from(step);
      let Some(raw) = scale.encode_extended(percent) else {
         misstep::bail!("invalid native value at {step}%");
      };
      let Some(readback) = scale.decode_extended(raw) else {
         misstep::bail!("invalid readback at {step}%");
      };
      if raw <= previous || (readback - percent).abs() >= 0.001 {
         misstep::bail!("non-monotonic value or incorrect readback at {step}%");
      }
      if step == 201 || step % 50 == 0 {
         println!(
            "{step}%: candidate raw {raw:.5}, expected gain {:.5}, readback {readback:.5}%",
            raw / RAW_PER_GAIN,
         );
      }
      previous = raw;
   }
   println!("The candidate delegates stock values to the original conversion.");
   println!("Offline mapping only. No native settings saved or audio played.");
   Ok(())
}

#[cfg(test)]
mod tests {
   use super::*;

   #[test]
   fn extended_mapping_reserves_the_entire_stock_raw_range() {
      let scale = NativeVoiceScale::new(3.9905245).unwrap();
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
}
