//! Isolated calls to the validated Win64 leaves, with no loaded Phoenix process.

use std::{ffi::c_void, mem, ptr};

use misstep::{OptionExt, ResultExt};
use phoenix_hook::image::Image;
use phoenix_sigs::locate::volume_boost;

const MEM_COMMIT_RESERVE: u32 = 0x3000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 0x04;
const PAGE_EXECUTE_READ: u32 = 0x20;

#[link(name = "kernel32")]
unsafe extern "system" {
   fn VirtualAlloc(address: *const c_void, size: usize, kind: u32, protect: u32) -> *mut c_void;
   fn VirtualProtect(address: *mut c_void, size: usize, protect: u32, old: *mut u32) -> i32;
   fn VirtualFree(address: *mut c_void, size: usize, kind: u32) -> i32;
   fn GetCurrentProcess() -> *mut c_void;
   fn FlushInstructionCache(process: *mut c_void, address: *const c_void, size: usize) -> i32;
}

struct Executable(*mut c_void);

impl Executable {
   fn copy(code: &[u8]) -> misstep::Result<Self> {
      // SAFETY: asks Windows for a fresh writable mapping of exactly this extent.
      let address = unsafe {
         VirtualAlloc(ptr::null(), code.len(), MEM_COMMIT_RESERVE, PAGE_READWRITE)
      };
      if address.is_null() {
         misstep::bail!("allocating native kernel: {}", std::io::Error::last_os_error());
      }
      let mapping = Self(address);
      let mut old = 0;
      // SAFETY: the live mapping is writable for code.len() bytes and cannot
      // overlap the source slice. The protection change covers the same mapping.
      let protected = unsafe {
         ptr::copy_nonoverlapping(code.as_ptr(), address.cast(), code.len());
         VirtualProtect(address, code.len(), PAGE_EXECUTE_READ, &raw mut old)
      };
      // SAFETY: the mapping is live and GetCurrentProcess refers to this process.
      if protected == 0 || unsafe {
         FlushInstructionCache(GetCurrentProcess(), address, code.len())
      } == 0 {
         misstep::bail!("sealing native kernel: {}", std::io::Error::last_os_error());
      }
      Ok(mapping)
   }
}

impl Drop for Executable {
   fn drop(&mut self) {
      // SAFETY: this is the base of this object's owned VirtualAlloc mapping.
      unsafe { VirtualFree(self.0, 0, MEM_RELEASE) };
   }
}

pub struct VoiceKernels {
   slider: Executable,
   stock: Executable,
   extended: Executable,
   gain: Executable,
}

impl VoiceKernels {
   pub(super) fn new(image: &Image<'_>, max_raw: f32) -> misstep::Result<Self> {
      let ui = volume_boost::locate(image).map_err(misstep::Report::msg)?;
      volume_boost::locate_forward_capture_2498(image, ui).map_err(misstep::Report::msg)?;
      let conversion = volume_boost::locate_voice_gain_conversion_2498(image)
         .map_err(misstep::Report::msg)?;
      let scope = volume_boost::locate_scope_evidence_2498(image).map_err(misstep::Report::msg)?;
      let slider = image.read(ui.slider_constructor, 107).context("slider constructor bytes")?;
      if slider[0x4e..0x50] != [0x72, 0x1b] {
         misstep::bail!("slider constructor failure branch differs");
      }
      let mut slider = slider.to_vec();
      // The failure branch is outside the leaf copied here. Stop there if
      // a violated input invariant ever takes that branch.
      slider.extend_from_slice(&[0x0f, 0x0b]);
      let converter = image.read(conversion.converter, 53).context("raw conversion bytes")?;
      let gain = image.read(scope.leaf, 32).context("gain setter bytes")?;
      Ok(Self {
         slider: Executable::copy(&slider)?,
         stock: converter_copy(converter, 200.0)?,
         extended: converter_copy(converter, max_raw)?,
         gain: Executable::copy(gain)?,
      })
   }

   pub(super) fn apply(&self, raw: f32, display: f32, max: f32, extended: bool)
      -> misstep::Result<f32>
   {
      if !max.is_finite() || !(0.0..=max).contains(&display) {
         misstep::bail!("invalid native slider bounds");
      }
      let mut slider = [0.0_f32; 6];
      let mut mixer = [0.0_f32; 170];
      mixer[0x2a4 / 4] = 1.0;
      let converter = if extended { &self.extended } else { &self.stock };
      // SAFETY: these mappings contain the validated Win64 leaves; conversions
      // use only in-mapping constants. Finite ordered slider bounds keep the
      // constructor in its self-contained path. The output arrays cover all
      // offsets the respective setters read or write.
      let returned = unsafe {
         let make_slider: unsafe extern "win64" fn(*mut f32, f32, f32, f32) -> *mut f32 =
            mem::transmute(self.slider.0);
         let convert: unsafe extern "win64" fn(f32) -> f32 = mem::transmute(converter.0);
         let set_gain: unsafe extern "win64" fn(*mut f32, f32) = mem::transmute(self.gain.0);
         let returned = make_slider(slider.as_mut_ptr(), 0.0, max, display);
         set_gain(mixer.as_mut_ptr(), convert(raw));
         returned
      };
      if returned != slider.as_mut_ptr() || slider[1].to_bits() != display.to_bits()
         || slider[4].to_bits() != max.to_bits() || slider[5].to_bits() != 1.0_f32.to_bits()
      {
         misstep::bail!("native slider did not reopen at {display}% with maximum {max}%");
      }
      Ok(mixer[0x298 / 4])
   }
}

fn converter_copy(code: &[u8], cap: f32) -> misstep::Result<Executable> {
   let mut code = code.to_vec();
   code.resize(56, 0);
   for (offset, value) in [(20_i32, 1.0_f32), (36, cap), (48, 100.0)] {
      let constant = i32::try_from(code.len()).context("native constant offset")?;
      let displacement = (constant - offset - 4).to_le_bytes();
      let offset = usize::try_from(offset).context("native displacement offset")?;
      code[offset..offset + 4].copy_from_slice(&displacement);
      code.extend_from_slice(&value.to_le_bytes());
   }
   Executable::copy(&code)
}
