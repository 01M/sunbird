use misstep::ResultExt;
#[cfg(all(windows, target_arch = "x86_64"))]
use misstep::OptionExt;
use phoenix_hook::image::Image;
use phoenix_sigs::locate::volume_boost;

#[path = "../../../plugins/volume-booster/src/native_scale.rs"]
mod native_scale;
use native_scale::{NativeVoiceScale, RAW_PER_GAIN, STOCK_RAW_CAP};
#[cfg(all(windows, target_arch = "x86_64"))]
use native_scale::{MAX_PERCENT, STOCK_ENDPOINT_RAW, STOCK_PERCENT};

pub fn run(image: &Image<'_>, command: &str, gain: Option<&str>, base: usize) -> misstep::Result<()> {
   if command == "volume-voice-kernels" {
      #[cfg(all(windows, target_arch = "x86_64"))]
      return check_kernels(image);
      #[cfg(not(all(windows, target_arch = "x86_64")))]
      misstep::bail!("native voice kernels require Windows x64");
   }
   check(image, gain.ok_or_else(|| misstep::Report::msg("expected trial gain at 400%"))?, base)
}

fn check(image: &Image<'_>, gain_arg: &str, base: usize) -> misstep::Result<()> {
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
      ("Audio conversion", convert.site),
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
   if previous.to_bits() != scale.max_raw().to_bits() {
      misstep::bail!("extended endpoint differs from the requested scale maximum");
   }
   println!("The candidate delegates stock values to the original conversion.");
   println!("Offline mapping only. No native settings saved or audio played.");
   Ok(())
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn check_kernels(image: &Image<'_>) -> misstep::Result<()> {
   let scale = NativeVoiceScale::new(3.990_524_5).context("invalid stage-one voice scale")?;
   let kernels = super::volume_voice_kernels::VoiceKernels::new(image, scale.max_raw())?;

   for (percent, raw) in [(0.0, 0.0), (50.0, 14.358_729), (100.0, 100.0),
      (200.0, STOCK_ENDPOINT_RAW), (200.0, STOCK_RAW_CAP)] {
      let stock = kernels.apply(raw, percent, STOCK_PERCENT, false)?;
      let extended = kernels.apply(raw, percent, MAX_PERCENT, true)?;
      if stock.to_bits() != extended.to_bits() || stock.to_bits() != (raw / RAW_PER_GAIN).to_bits() {
         misstep::bail!("stock gain changed at {percent}%");
      }
      if raw.to_bits() == STOCK_ENDPOINT_RAW.to_bits() {
         println!("200%: raw {raw:.5}, native applied gain {stock:.5}, slider value 200%");
      }
   }
   for step in 201_u16..=400 {
      let percent = f32::from(step);
      let raw = scale.encode_extended(percent).context("invalid extended raw")?;
      let readback = scale.decode_extended(raw).context("invalid extended readback")?.round();
      let gain = kernels.apply(raw, readback, MAX_PERCENT, true)?;
      if readback.to_bits() != percent.to_bits() || gain.to_bits() != (raw / RAW_PER_GAIN).to_bits() {
         misstep::bail!("native gain or readback mismatch at {step}%");
      }
      if step == 201 || step % 50 == 0 {
         println!("{step}%: raw {raw:.5}, native applied gain {gain:.5}, slider value {readback:.0}%");
      }
   }
   println!("Isolated native kernels. Used synthetic slider and mixer objects.");
   Ok(())
}
