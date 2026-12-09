//! Experimental Windows x64 user/stream volume call sites.

use phoenix_hook::{image::{Format, Image}, pattern::Pattern};
use crate::Found;

const ROOT: Pattern = Pattern::new("E8 ?? ?? ?? ?? 90 0F 28 F0 4C 8D 85 ?? ?? ?? ?? F3 41 0F 11 00 48 8D 4D ?? 4C 89 FA E8");
const SLIDER: Pattern = Pattern::new("F3 0F 10 1B F3 0F 10 15 ?? ?? ?? ?? 0F 57 C9 E8 ?? ?? ?? ?? 90 C7 45 7C 00 00 80 3F");
const INVERSE: Pattern = Pattern::new("48 83 EC 28 F3 0F 5A C0 F2 0F 10 0D ?? ?? ?? ?? E8 ?? ?? ?? ?? F2 0F 5A C0 48 83 C4 28 C3");
const CONSTRUCTOR: Pattern = Pattern::new("48 83 EC 48 0F 28 E2 F3 0F 5F E1 0F 28 C4 F3 0F C2 C4 03 0F 28 E8 0F 55 EC 0F 54 C2 0F 56 C5 0F 28 E1 F3 0F 5D E0 0F 28 D4 F3 0F C2 D4 03 0F 28 EA 0F 55 EC 0F 54 D1 0F 56 D5 C7 41 14 00 00 80 3F F3 0F 11 51 0C F3 0F 11 41 10 0F 2E C2 72 ?? F3 0F 5F D3 F3 0F 5D C2 C7 01 00 00 00 00 F3 0F 11 41 04 48 89 C8 48 83 C4 48 C3");

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct VolumeBoost {
   pub inverse_call: usize,
   pub inverse_math: usize,
   pub slider_call: usize,
   pub slider_constructor: usize,
}

fn relative(image: &Image<'_>, disp: usize) -> Option<usize> {
   let delta = i32::from_le_bytes(image.read(disp, 4)?.try_into().ok()?);
   disp.checked_add(4)?.checked_add_signed(delta as isize)
}

fn call(image: &Image<'_>, site: usize) -> Option<usize> {
   if image.read(site, 1)? != [0xE8] {
      return None;
   }
   let target = relative(image, site.checked_add(1)?)?;
   image.is_code(target).then_some(target)
}

fn entry<'a>(image: &'a Image<'_>, at: usize) -> Option<&'a [u8]> {
   let (start, end) = image.function_bounds(at)?;
   if start != at { return None; }
   image.read(start, end.checked_sub(start)?)
}

fn anchored_label(image: &Image<'_>, start: usize, code: &[u8], label: &[u8]) -> bool {
   code.windows(7).enumerate().any(|(i, bytes)| {
      bytes[..3] == [0x48, 0x8D, 0x05]
         && relative(image, start + i + 3)
            .and_then(|at| image.read(at, label.len())) == Some(label)
   })
}

fn candidate(image: &Image<'_>, site: usize) -> Option<VolumeBoost> {
   let (parent, end) = image.function_bounds(site)?;
   if site.checked_add(33)? > end { return None; }
   let code = image.read(parent, end.checked_sub(parent)?)?;
   if !anchored_label(image, parent, code, b"User Volume")
      || !anchored_label(image, parent, code, b"Stream Volume") {
      return None;
   }
   let wrapper = call(image, site)?;
   if INVERSE.find_in(entry(image, wrapper)?).first().copied() != Some(0) {
      return None;
   }
   let inverse_limit = relative(image, wrapper.checked_add(12)?)?;
   if image.read(inverse_limit, 8)? != 200.0_f64.to_le_bytes() { return None; }
   let inverse_math = call(image, wrapper.checked_add(16)?)?;
   // Independent check of the inverse function's clamp instruction.
   let math = entry(image, inverse_math)?;
   if Pattern::new("F2 0F 5D D6").find_in(math).len() != 1 { return None; }

   let builder = call(image, site.checked_add(28)?)?;
   let offsets = SLIDER.find_in(entry(image, builder)?);
   let offset = match offsets.as_slice() { [only] => *only, _ => return None };
   let anchor = builder.checked_add(offset)?;
   let slider_limit = relative(image, anchor.checked_add(8)?)?;
   if image.read(slider_limit, 4)? != 200.0_f32.to_le_bytes() { return None; }
   let slider_call = anchor.checked_add(15)?;
   let constructor = call(image, slider_call)?;
   if CONSTRUCTOR.find_in(entry(image, constructor)?).first().copied() != Some(0) {
      return None;
   }
   Some(VolumeBoost { inverse_call: site, inverse_math, slider_call, slider_constructor: constructor })
}

/// No fixed RVAs: anchor the shared voice/stream component and validate both
/// call edges, the original clamp constants and the callee shapes.
pub fn locate(image: &Image<'_>) -> Found<VolumeBoost> {
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("volume boost: only PE64 x64 prototype is supported".into());
   }
   let root = image.scan(ROOT);
   let site = crate::one("volume boost root", &root)?;
   candidate(image, site).ok_or_else(|| "volume boost: call graph or ABI did not match".into())
}


const FORWARD_SITE: Pattern = Pattern::new("66 0F 6F C6 E8 ?? ?? ?? ?? 90 66 0F 6F F0 48 8B 4F 20 48 8B 57 28 80 7F 40 01");
const FORWARD_WRAPPER: Pattern = Pattern::new("48 83 EC 28 F3 0F 5A C0 E8 ?? ?? ?? ?? F2 0F 5A C0 48 83 C4 28 C3");

pub fn locate_forward_trace(image: &Image<'_>) -> Found<usize> {
    if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
        return Err("forward trace: requires PE64".into());
    }

    let sites: Vec<_> = image.scan(FORWARD_SITE).into_iter().filter_map(|anchor| {
        let before = image.read(anchor, 4)?;
        let after = image.read(anchor.checked_add(10)?, 4)?;

        if before != [0x66,0x0F,0x6F,0xC6]
            && before != [0x66,0x0F,0x7F,0xF0] {
            return None;
        }
        if after != [0x66,0x0F,0x6F,0xF0]
            && after != [0x66,0x0F,0x7F,0xC6] {
            return None;
        }

        let site = anchor.checked_add(4)?;
        let target = call(image, site)?;

        if FORWARD_WRAPPER.find_in(entry(image, target)?).first().copied() != Some(0) {
            return None;
        }

        Some(site)
    }).collect();

    crate::one("volume boost forward trace", &sites)
}

/// Validate the callback's capture register and participant field before the
/// runtime passes the capture to its forward conversion detour.
pub fn locate_forward_capture_2498(image: &Image<'_>, ui: VolumeBoost) -> Found<usize> {
   let site = locate_forward_trace(image)?;
   let (callback, _) = image.function_bounds(site).ok_or("volume callback bounds")?;
   let body = entry(image, callback).ok_or("volume callback body")?;
   let capture = Pattern::new("48 89 D3 48 89 CF 49 8B 40 18");
   let capture_use = Pattern::new("48 8B 47 38 48 89 01 66 0F 7E 71 10");
   let (builder, _) = image.function_bounds(ui.inverse_call).ok_or("volume menu bounds")?;
   let builder = entry(image, builder).ok_or("volume menu body")?;
   let capture_init = Pattern::new("4D 89 28 4D 89 60 08 41 88 70 21 49 89 78 18");
   if capture.find_in(body).len() != 1
      || capture_use.find_in(body).len() != 1
      || capture_init.find_in(builder).len() != 1
   {
      return Err("volume participant capture layout differs".into());
   }
   Ok(site)
}

/// Locate the call that converts a participant's raw volume into the gain
/// carried by the native tag-11 command. Other callers share the converter.
pub fn locate_voice_gain_conversion_2498(image: &Image<'_>) -> Found<VoiceGainConversion> {
   const WRAPPER: Pattern = Pattern::new(
      "56 57 53 48 83 EC 20 0F 28 C3 4C 89 C6 48 89 D7 48 8B 59 70 48 83 C3 10 E8 ?? ?? ?? ?? 48 89 D9 48 89 FA 49 89 F0 0F 28 D8 48 83 C4 20 5B 5F 5E E9 ?? ?? ?? ??"
   );
   const CONVERTER: Pattern = Pattern::new(
      "66 0F 7E C0 25 FF FF FF 7F 3D FF FF 7F 7F 7E 09 F3 0F 10 05 ?? ?? ?? ?? C3 0F 57 C9 F3 0F 5F C8 F3 0F 10 05 ?? ?? ?? ?? F3 0F 5D C1 F3 0F 5E 05 ?? ?? ?? ?? C3"
   );
   const COMMAND: Pattern = Pattern::new(
      "48 C7 44 24 30 0B 00 00 00 4C 89 74 24 38 4C 89 7C 24 40 48 89 7C 24 48 F3 0F 11 74 24 50"
   );
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("volume conversion: requires PE64".into());
   }
   let sites: Vec<_> = image.scan(WRAPPER).into_iter().filter_map(|wrapper| {
      let site = wrapper.checked_add(24)?;
      let converter = call(image, site)?;
      if CONVERTER.find_in(image.read(converter, 53)?).as_slice() != [0] {
         return None;
      }
      for (offset, expected) in [(20, 1.0_f32), (36, 200.0), (48, 100.0)] {
         let constant = relative(image, converter.checked_add(offset)?)?;
         if image.read(constant, 4)? != expected.to_le_bytes() { return None; }
      }
      let setter = relative(image, wrapper.checked_add(49)?)?;
      (COMMAND.find_in(entry(image, setter)?).len() == 1)
         .then_some(VoiceGainConversion { site, converter })
   }).collect();
   crate::one("native voice gain conversion", &sites)
}

#[derive(Clone, Copy, Debug)]
pub struct VoiceGainConversion {
   pub site: usize,
   pub converter: usize,
}

const PARTICIPANT_CAP: Pattern = Pattern::new(
   "66 0F EF C0 F3 0F 5F C6 F3 0F 10 35 ?? ?? ?? ?? F3 0F 5D F0 F3 0F 11 B6 44 FE FF FF 48 83 BE C0 FE FF FF 00"
);

const PARTICIPANT_SEND: Pattern = Pattern::new(
   "48 8B 08 48 83 C1 40 0F 28 CE E8 ?? ?? ?? ?? 90"
);

const PARTICIPANT_GAIN_LEAF: Pattern = Pattern::new(
   "0F 57 C0 F3 0F 5F C8 F3 0F 11 89 A0 02 00 00 F3 0F 59 89 A4 02 00 00 F3 0F 11 89 98 02 00 00 C3"
);

// Static evidence for the 2498 compiler family. Deliberately separate from
// runtime locators until the tag table, ABI and shadow identity are tested.
// No image-relative address constants in this locator.
const SCOPE_DISPATCH_2498: Pattern = Pattern::new(
   "49 8B 00 48 83 E8 04 B9 14 00 00 00 48 0F 4D C8 4C 8B A5 20 09 00 00 48 8D 05 ?? ?? ?? ?? 48 63 0C 88 ?? ?? ?? FF E1"
);
const SCOPE_REPLAY_2498: Pattern = Pattern::new(
   "0F 57 C0 F3 0F 5F 85 F4 01 00 00 48 8B 0F F3 0F 10 0D ?? ?? ?? ?? F3 0F 5D C8 48 83 C1 40 E8 ?? ?? ?? ?? 90"
);
const SCOPE_CALLER_2498: Pattern = Pattern::new(
   "49 8D 86 D0 16 00 00 8B 8D D8 EE 00 00 89 4C 24 30 48 8B 8D C8 EE 00 00 48 89 4C 24 28 48 89 44 24 20 48 8D 8D 70 EA 00 00 ?? ?? ?? ?? ?? ?? ?? ?? ?? E8 ?? ?? ?? ??"
);

#[derive(Clone, Copy, Debug)]
pub struct ScopeEvidence2498 {
   pub dispatcher: usize,
   pub dispatcher_call: usize,
   pub lookup: usize,
   pub lookup_fn: usize,
   pub update: usize,
   pub replay_lookup: usize,
   pub replay: usize,
   pub leaf: usize,
   pub table: usize,
   pub tag11_branch: usize,
   pub tag9_branch: usize,
   pub update_cap: usize,
}

/// Read-only static census; successful discovery is not authorization to
/// hook. In particular the 2498 caller reads its output slot, NOT RAX.
pub fn locate_scope_evidence_2498(image: &Image<'_>) -> Found<ScopeEvidence2498> {
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("scope evidence: requires PE64".into());
   }
   let cap = crate::one("scope 2498 cap anchor", &image.scan(PARTICIPANT_CAP))?;
   let (dispatcher,end) = image.function_bounds(cap).ok_or("scope 2498: dispatcher bounds")?;
   let body = entry(image,dispatcher).ok_or("scope 2498: dispatcher body")?;
   let table_anchor = dispatcher + crate::one("scope 2498 dispatch table anchor", &SCOPE_DISPATCH_2498.find_in(body))?;
   let add = image.read(table_anchor+34,3).ok_or("scope 2498: table add")?;
   if add != [0x48,0x01,0xc1] && add != [0x48,0x03,0xc8] {
      return Err("scope 2498: table add differs".into());
   }
   let table = relative(image,table_anchor+26).ok_or("scope 2498: table address")?;
   let branch = |index: usize| -> Option<usize> {
      let delta = i32::from_le_bytes(image.read(table.checked_add(index*4)?,4)?.try_into().ok()?);
      let at = table.checked_add_signed(delta as isize)?;
      (dispatcher..end).contains(&at).then_some(at)
   };
   let tag11_branch = branch(7).ok_or("scope 2498: tag11 entry")?;
   let tag9_branch = branch(5).ok_or("scope 2498: tag9 entry")?;
   if tag11_branch >= cap || tag9_branch == tag11_branch
      || Pattern::new("F3 41 0F 10 70 20").find_in(image.read(tag11_branch,64).ok_or("scope 2498: tag11 bytes")?).len()!=1 {
      return Err("scope 2498: tag11 gain load differs".into());
   }
   let cap_block = cap.checked_sub(3).ok_or("scope 2498: cap block")?;
   let add = image.read(cap_block,3).ok_or("scope 2498: cap add")?;
   if add != [0x4c,0x01,0xee] && add != [0x49,0x03,0xf5] {
      return Err("scope 2498: cap add differs".into());
   }
   let region = image.read(tag11_branch,cap-tag11_branch).ok_or("scope 2498: tag11 region")?;
   let edges = region.windows(8).enumerate().filter(|(i,w)| {
      w[..4] == [0x84,0xc0,0x0f,0x85] && relative(image,tag11_branch+*i+4)==Some(cap_block)
   }).count();
   if edges!=1 { return Err("scope 2498: tag11 matched-key edge differs".into()); }
   let update_cap=relative(image,cap+12).ok_or("scope 2498: cap literal")?;
   if image.read(update_cap,4)!=Some(&2.0_f32.to_le_bytes()) {
      return Err("scope 2498: stock cap differs".into());
   }
   let update=cap+0x44;
   let lookup=cap+0x2f;
   let leaf=call(image,update).ok_or("scope 2498: update call")?;
   let lookup_fn=call(image,lookup).ok_or("scope 2498: lookup call")?;
   if image.scan(PARTICIPANT_GAIN_LEAF).as_slice()!=[leaf]
      || image.function_bounds(update)!=Some((dispatcher,end))
      || image.read(cap+0x24,8)!=Some(&[0x74,0x24,0x8b,0x96,0xb8,0xfe,0xff,0xff])
      || image.read(cap+0x34,6)!=Some(&[0x90,0x48,0x85,0xc0,0x74,0x10])
      || PARTICIPANT_SEND.find_in(image.read(cap+0x3a,16).ok_or("scope 2498: update send bytes")?).as_slice()!=[0] {
      return Err("scope 2498: update dataflow or exact leaf differs".into());
   }
   let mov = image.read(lookup-3,3).ok_or("scope 2498: lookup context")?;
   if mov!=[0x48,0x89,0xd9] && mov!=[0x48,0x8b,0xcb] {
      return Err("scope 2498: lookup context differs".into());
   }
   let lookup_body=entry(image,lookup_fn).ok_or("scope 2498: lookup bounds")?;
   if Pattern::new("89 54 24 2C").find_in(lookup_body).len()!=1
      || Pattern::new("48 8D 81 C8 00 00 00 48 85 C9 48 0F 44 C1").find_in(lookup_body).len()!=1 {
      return Err("scope 2498: lookup handle or result-slot shape differs".into());
   }
   let replay_anchor=dispatcher+crate::one("scope 2498 replay anchor",&SCOPE_REPLAY_2498.find_in(body))?;
   let replay=replay_anchor+30;
   let replay_lookup=replay_anchor.checked_sub(14).ok_or("scope 2498: replay lookup")?;
   if call(image,replay)!=Some(leaf) || replay==update
      || call(image,replay_lookup)!=Some(lookup_fn)
      || relative(image,replay_anchor+18)!=Some(update_cap) {
      return Err("scope 2498: replay call edges or cap differ".into());
   }
   // The tag9 table entry is reported, not yet proved to reach replay.
   let prologue=Pattern::new("55 41 57 41 56 41 55 41 54 56 57 53 48 81 EC 38 09 00 00 48 8D AC 24 80 00 00 00");
   if prologue.find_in(body).first().copied()!=Some(0)
      || image.read(dispatcher+0x54,7)!=Some(&[0x48,0x89,0x8d,0x20,0x08,0,0])
      || image.read(dispatcher+0x5b,7)!=Some(&[0x44,0x8b,0xb5,0x30,0x09,0,0])
      || image.read(dispatcher+0x62,7)!=Some(&[0x48,0x8b,0x9d,0x28,0x09,0,0])
      || image.read(dispatcher+0x79,7)!=Some(&[0x4c,0x8b,0xa5,0x20,0x09,0,0])
      || Pattern::new("48 8B 85 20 08 00 00 C7 00 02 00 00 00").find_in(image.read(update+6,13).ok_or("scope 2498: output tag bytes")?).as_slice()!=[0] {
      return Err("scope 2498: dispatcher ABI/output shape differs".into());
   }
   let callers:Vec<_>=image.scan(SCOPE_CALLER_2498).into_iter().filter_map(|anchor| {
      let site=anchor.checked_add(50)?;
      if call(image,site)!=Some(dispatcher) { return None; }
      for (off,a,b) in [
         (41,[0x48,0x89,0xfa],[0x48,0x8b,0xd7]),
         (44,[0x49,0x89,0xd8],[0x4c,0x8b,0xc3]),
         (47,[0x4d,0x89,0xf1],[0x4d,0x8b,0xce]),
      ] {
         let actual=image.read(anchor+off,3)?;
         if actual!=a && actual!=b { return None; }
      }
      let (start,stop)=image.function_bounds(site)?;
      if anchor<start || site+5>stop { return None; }
      // Caller consumes the output structure after cleaning its temporary.
      let post=image.read(site+5,48)?;
      if Pattern::new("8B 85 70 EA 00 00 83 E8 02").find_in(post).len()!=1 {return None;}
      Some(site)
   }).collect();
   let dispatcher_call=crate::one("scope 2498 ABI caller",&callers)?;
   Ok(ScopeEvidence2498{dispatcher,dispatcher_call,lookup,lookup_fn,update,replay_lookup,replay,leaf,table,tag11_branch,tag9_branch,update_cap})
}
