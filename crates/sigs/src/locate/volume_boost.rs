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
   Some(VolumeBoost { inverse_call: site, inverse_math, slider_call })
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
const STREAM_SITE: Pattern = Pattern::new("4C 8D 05 ?? ?? ?? ?? 48 8D 4D D0 6A 46 41 59 E8 ?? ?? ?? ?? 90 48 8B 4D 08 48 8B 41 10 48 8D 55 B0 48 89 42 10 0F 10 01 0F 29 02 48 89 F9 E8 ?? ?? ?? ?? 90");
const STREAM_COPY: Pattern = Pattern::new("0F 10 00 0F 11 42 08 48 8B 40 10 48 89 42 18 C6 42 41 00");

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

pub fn locate_stream_trace(image: &Image<'_>) -> Found<usize> {
    if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
        return Err("stream trace: requires PE64".into());
    }

    let sites: Vec<_> = image.scan(STREAM_SITE).into_iter().filter_map(|anchor| {
        let label_at = relative(image, anchor.checked_add(3)?)?;
        let label = image.read(label_at, 70)?;

        if !label.windows(b"stream_volume".len())
            .any(|s| s == b"stream_volume") {
            return None;
        }

        let site = anchor.checked_add(46)?;
        let (start, end) = image.function_bounds(site)?;

        if anchor < start || site.checked_add(5)? > end {
            return None;
        }

        let target = call(image, site)?;

        if STREAM_COPY.find_in(entry(image, target)?).len() != 1 {
            return None;
        }

        Some(site)
    }).collect();

    crate::one("volume boost stream trace", &sites)
}


const USER_CALL_SITE: Pattern = Pattern::new(
    "C6 85 77 05 00 00 00 48 8D 8D D8 04 00 00 48 89 C2 4D 89 F9 E8 ?? ?? ?? ?? 90 48 8D BD 50 04 00 00 48 8D B5 D8 04 00 00 B9 88 00 00 00 F3 A4"
);

const USER_CONSTRUCTOR: Pattern = Pattern::new(
    "55 56 57 48 81 EC A0 00 00 00 48 8D AC 24 80 00 00 00 48 C7 45 18 FE FF FF FF 4C 89 45 08 48 89 D7 48 89 CE C6 45 17 01 4C 89 4C 24 20 4C 8D 05 ?? ?? ?? ??"
);

const USER_ARGUMENT_COPY: Pattern = Pattern::new(
    "48 8B 4D 08 48 8B 41 10 48 8D 55 B0 48 89 42 10 0F 10 01 0F 29 02 48 89 F9 E8 ?? ?? ?? ?? 90"
);

pub fn locate_user_trace(image: &Image<'_>) -> Found<usize> {
    if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
        return Err("user trace: requires PE64".into());
    }

    let sites: Vec<_> = image.scan(USER_CALL_SITE)
        .into_iter()
        .filter_map(|anchor| {
            let site = anchor.checked_add(20)?;
            let target = call(image, site)?;
            let code = entry(image, target)?;

            if USER_CONSTRUCTOR.find_in(code).first().copied() != Some(0) {
                return None;
            }

            let label_at = relative(image, target.checked_add(48)?)?;
            let label = image.read(label_at, 79)?;

            if !label.windows(b"user_volume::slider_for".len())
                .any(|s| s == b"user_volume::slider_for") {
                return None;
            }

            if USER_ARGUMENT_COPY.find_in(code).len() != 1 {
                return None;
            }

            Some(site)
        })
        .collect();

    crate::one("volume boost user trace", &sites)
}


// Disassembly-derived candidate signatures; fail closed if the constructor,
// caller or handoff target shape does not match.
const AUDIO_TAG: Pattern = Pattern::new(
   "C6 42 20 27 88 4A 21 F3 0F 11 42 24"
);
const AUDIO_HANDOFF: Pattern = Pattern::new(
   "48 8D 8D 08 01 00 00 4C 8D 45 20 E8 ?? ?? ?? ?? 90 48 8B 85 78 01 00 00 48 89 45 10 0F 10 85 68 01 00 00"
);
const AUDIO_COPY: Pattern = Pattern::new(
   "6A 58 59 4C 8D 45 A8 ?? ?? ?? 48 8B 75 70 F3 A4 49 89 40 58"
);
const AUDIO_RETURN: Pattern = Pattern::new(
   "48 81 C4 08 01 00 00 5B 5F 5E 41 5E 41 5F 5D C3"
);

pub fn locate_audio_probe(image: &Image<'_>) -> Found<usize> {
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("audio probe: requires PE64".into());
   }
   let consumers: Vec<_> = image.scan(AUDIO_TAG).into_iter().filter_map(|anchor| {
      let (start, end) = image.function_bounds(anchor)?;
      let site = anchor.checked_add(0x35)?;
      if site.checked_add(5)? > end || anchor < start { return None; }
      // Constructor advances the nested-object pointer by 0x20 before
      // passing it to the common asynchronous consumer.
      if image.read(site.checked_sub(11)?, 4)? != [0x48, 0x83, 0xC2, 0x20] {
         return None;
      }
      call(image, site)
   }).collect();
   let consumer = crate::one("volume boost audio consumer", &consumers)?;
   let body = entry(image, consumer)
      .ok_or("audio probe: missing consumer bounds")?;
   let hits = AUDIO_HANDOFF.find_in(body);
   let offset = crate::one("volume boost audio handoff", &hits)?;
   let site = consumer.checked_add(offset).and_then(|a| a.checked_add(11))
      .ok_or("audio probe: handoff overflow")?;
   let target = call(image, site).ok_or("audio probe: missing handoff target")?;
   let code = entry(image, target).ok_or("audio probe: missing target bounds")?;
   if AUDIO_COPY.find_in(code).len() != 1 || AUDIO_RETURN.find_in(code).len() != 1 {
      return Err("audio probe: target copy/return shape changed".into());
   }
   Ok(site)
}

// Tag 0x27 dispatch branch: f32 at nested record+4, sixth positional arg;
// first four arguments and flag are forwarded unchanged by the native caller.
const RECEIVER_BRANCH: Pattern = Pattern::new(
   "F3 0F 10 87 7C 03 00 00 4C 8B 85 98 03 00 00 F3 0F 11 44 24 28 88 44 24 20 48 8D 8D 50 04 00 00 ?? ?? ?? E8 ?? ?? ?? ?? 90"
);
// Finite guard, original fallback, zero clamp and upper clamp. The final
// LEA ties this to the receiver's state field, not a generic clamp.
const RECEIVER_CLAMP: Pattern = Pattern::new(
   "3D FF FF 7F 7F 7E 0A F3 0F 10 35 ?? ?? ?? ?? EB 13 0F 57 C9 F3 0F 5F C8 F3 0F 10 35 ?? ?? ?? ?? F3 0F 5D F1 49 8D B6 A8 10 00 00"
);

#[derive(Clone, Copy, Debug)]
pub struct ReceiverClamp {
   pub patch: super::CodePatch,
   pub old_limit: usize,
   pub new_limit: usize,
   pub receiver_call: usize,
   pub post_clamp_call: usize,
}

fn receiver_candidate(image: &Image<'_>, anchor: usize) -> Option<(usize, usize, usize, usize)> {
   let (start, end) = image.function_bounds(anchor)?;
   let site = anchor.checked_add(35)?;
   if start > anchor || site.checked_add(6)? > end { return None; }
   let transfer = image.read(site.checked_sub(3)?, 3)?;
   if transfer != [0x4c, 0x89, 0xd2] && transfer != [0x49, 0x8b, 0xd2] {
      return None;
   }
   let target = call(image, site)?;
   let body = entry(image, target)?;
   let hits = RECEIVER_CLAMP.find_in(body);
   let [offset] = hits.as_slice() else { return None };
   let guard = target.checked_add(*offset)?;
   let fallback = relative(image, guard.checked_add(11)?)?;
   if image.read(fallback, 4)? != 100.0_f32.to_le_bytes() { return None; }
   let disp = guard.checked_add(28)?;
   let old_limit = relative(image, disp)?;
   if image.read(old_limit, 4)? != 200.0_f32.to_le_bytes() { return None; }
   // Validate the observed Win64 post-clamp call, including the argument
   // register setup and EAX result consumption. Search only this callee.
   let mut post_sites = Vec::new();
   for (i, w) in body.windows(19).enumerate() {
      if i <= *offset { continue; }
      let moves = (w[..3] == [0x48, 0x89, 0xf1] || w[..3] == [0x48, 0x8b, 0xce])
         && (w[3..6] == [0x48, 0x89, 0xfa] || w[3..6] == [0x48, 0x8b, 0xd7])
         && (w[6..9] == [0x45, 0x89, 0xe8] || w[6..9] == [0x45, 0x8b, 0xc5])
         && (w[9..12] == [0x0f, 0x28, 0xde] || w[9..12] == [0x0f, 0x29, 0xf3]);
      if !moves || (w[17..19] != [0x89, 0xc6] && w[17..19] != [0x8b, 0xf0]) { continue; }
      let post = target.checked_add(i)?.checked_add(12)?;
      if call(image, post).is_some() { post_sites.push(post); }
   }
   let [post] = post_sites.as_slice() else { return None };
   Some((disp, old_limit, site, *post))
}

/// Research-only localized redirection. The 400.0 bytes are read from
/// an aligned, immutable non-executable segment of the same image. Never
/// modify shared constants or point into writable data. Only the displacement
/// of this receiver's MOVSS changes; every other instruction stays intact.
pub fn locate_receiver_clamp(image: &Image<'_>) -> Found<ReceiverClamp> {
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("receiver clamp: requires PE64".into());
   }
   let mut candidates: Vec<_> = image.scan(RECEIVER_BRANCH).into_iter()
      .filter_map(|anchor| receiver_candidate(image, anchor)).collect();
   candidates.sort_unstable();
   candidates.dedup();
   let (site, old_limit, receiver_call, post_clamp_call) = match candidates.as_slice() {
      [only] => *only,
      _ => return Err(format!("receiver clamp: expected one validated site, got {}", candidates.len()).into()),
   };
   let next = site.checked_add(4).ok_or("receiver clamp: displacement overflow")?;
   let bytes = 400.0_f32.to_le_bytes();
   let mut found = None;
   for segment in &image.segments {
      if segment.executable || segment.writable { continue; }
      // Aligned scalar data only. Selection is deterministic in segment order.
      for offset in (0..segment.bytes.len().saturating_sub(3)).step_by(4) {
         if segment.bytes[offset..offset+4] != bytes { continue; }
         let at = segment.addr + offset;
         if at % 4 != 0 { continue; }
         let delta = at as i128 - next as i128;
         let Ok(delta) = i32::try_from(delta) else { continue; };
         found = Some((at, delta));
         break;
      }
      if found.is_some() { break; }
   }
   let (new_limit, delta) = found.ok_or("receiver clamp: no immutable in-range 400.0 literal")?;
   let shipped: [u8; 4] = image.read(site, 4)
      .and_then(|b| b.try_into().ok()).ok_or("receiver clamp: missing shipped displacement")?;
   Ok(ReceiverClamp {
      patch: super::CodePatch { site, len: 4, shipped, patched: delta.to_le_bytes() },
      old_limit, new_limit, receiver_call, post_clamp_call,
   })
}

// Concrete method reached by subtype 0x12. The conversion is a leaf
// without unwind bounds, so validate its complete 53-byte body directly.
// Wildcards cover RIP/rel32 displacements and equivalent MOV encodings.
const GAIN_METHOD: Pattern = Pattern::new(
   "56 57 53 48 83 EC 20 0F 28 C3 ?? ?? ?? ?? ?? ?? 48 8B 59 70 48 83 C3 10 E8 ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? ?? 48 83 C4 20 5B 5F 5E E9 ?? ?? ?? ??"
);
const GAIN_CONVERSION: Pattern = Pattern::new(
   "66 0F 7E C0 25 FF FF FF 7F 3D FF FF 7F 7F 7E 09 F3 0F 10 05 ?? ?? ?? ?? C3 0F 57 C9 F3 0F 5F C8 F3 0F 10 05 ?? ?? ?? ?? F3 0F 5D C1 F3 0F 5E 05 ?? ?? ?? ?? C3"
);
const GAIN_SETTER_RECORD: Pattern = Pattern::new(
   "F3 0F 11 74 24 50 48 89 84 24 60 01 00 00 C7 84 24 58 01 00 00 FF FF FF FF 48 B8 02 00 00 00 00 00 00 80"
);

fn gain_candidate(image: &Image<'_>, at: usize) -> Option<usize> {
   let body = entry(image, at)?;
   if body.len() != 53 { return None; }
   // Validate all six argument moves, including alternate encodings.
   for (offset, a, b) in [
      (10, [0x4c,0x89,0xc6], [0x49,0x8b,0xf0]),
      (13, [0x48,0x89,0xd7], [0x48,0x8b,0xfa]),
      (29, [0x48,0x89,0xd9], [0x48,0x8b,0xcb]),
      (32, [0x48,0x89,0xfa], [0x48,0x8b,0xd7]),
      (35, [0x49,0x89,0xf0], [0x4c,0x8b,0xc6]),
      (38, [0x0f,0x28,0xd8], [0x0f,0x29,0xc3]),
   ] {
      let actual = body.get(offset..offset+3)?;
      if actual != a && actual != b { return None; }
   }
   let site = at.checked_add(24)?;
   let target = call(image, site)?;
   if GAIN_CONVERSION.find_in(image.read(target, 53)?).as_slice() != [0] {
      return None;
   }
   for (offset, expected) in [(20, 1.0_f32), (36, 200.0_f32), (48, 100.0_f32)] {
      let constant = relative(image, target.checked_add(offset)?)?;
      if image.read(constant, 4)? != expected.to_le_bytes() { return None; }
   }
   let tail = relative(image, at.checked_add(49)?)?;
   if !image.is_code(tail) { return None; }
   if GAIN_SETTER_RECORD.find_in(entry(image, tail)?).len() != 1 { return None; }
   Some(site)
}

/// Only the concrete user-volume method's CALL is eligible. The two
/// other calls to the shared conversion are not modified.
pub fn locate_gain_conversion(image: &Image<'_>) -> Found<usize> {
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("gain conversion: requires PE64".into());
   }
   let sites: Vec<_> = image.scan(GAIN_METHOD).into_iter()
      .filter_map(|at| gain_candidate(image, at)).collect();
   crate::one("volume boost concrete gain conversion", &sites)
}

// Validated setter's stack record construction and exact handoff. The
// native caller consumes no return value and restores XMM6 immediately.
const GAIN_COMMAND_TAIL: Pattern = Pattern::new(
   "48 89 44 24 28 48 8D 54 24 28 ?? ?? ?? E8 ?? ?? ?? ?? 0F 28 B4 24 D0 01 00 00"
);
const GAIN_COMMAND_COPY: Pattern = Pattern::new(
   "41 B8 A8 01 00 00 ?? ?? ?? 48 8B 95 18 03 00 00 E8 ?? ?? ?? ??"
);

pub fn locate_gain_command(image: &Image<'_>, conversion_site: usize) -> Found<usize> {
   let candidate = || -> Option<usize> {
      // The validated wrapper's tail displacement is 25 bytes after CALL.
      let setter = relative(image, conversion_site.checked_add(25)?)?;
      let body = entry(image, setter)?;
      let hits = GAIN_SETTER_RECORD.find_in(body);
      let [offset] = hits.as_slice() else { return None };
      let anchor = setter.checked_add(*offset)?;
      // Inner tag 0x0b, written earlier in the same setter.
      if Pattern::new("48 C7 44 24 30 0B 00 00 00").find_in(body).len() != 1 {
         return None;
      }
      let tail = anchor.checked_add(35)?;
      if GAIN_COMMAND_TAIL.find_in(image.read(tail, 26)?).as_slice() != [0] {
         return None;
      }
      let move_bytes = image.read(tail.checked_add(10)?, 3)?;
      if move_bytes != [0x48,0x89,0xf1] && move_bytes != [0x48,0x8b,0xce] { return None; }
      let site = tail.checked_add(13)?;
      let target = call(image, site)?;
      let callee = entry(image, target)?;
      if GAIN_COMMAND_COPY.find_in(callee).len() != 1 { return None; }
      Some(site)
   };
   candidate().ok_or_else(|| "gain command: setter record or handoff differs".into())
}

// SetParticipantGain (nested tag 0x0b), normalizes tag by subtracting 4.
// Validate the actual table entry, input load, and conditional edge from
// that branch into the cap block, rather than a global float constant.
const PARTICIPANT_DISPATCH: Pattern = Pattern::new(
   "49 8B 00 48 83 E8 04 B9 14 00 00 00 48 0F 4D C8 4C 8B A5 50 07 00 00 48 8D 05 ?? ?? ?? ?? 48 63 0C 88 ?? ?? ?? 48 89 95 78 06 00 00 FF E1"
);
const PARTICIPANT_CAP: Pattern = Pattern::new(
   "66 0F EF C0 F3 0F 5F C6 F3 0F 10 35 ?? ?? ?? ?? F3 0F 5D F0 F3 0F 11 B6 44 FE FF FF 48 83 BE C0 FE FF FF 00"
);
const PARTICIPANT_SEND: Pattern = Pattern::new(
   "48 8B 08 48 83 C1 40 0F 28 CE E8 ?? ?? ?? ?? 90"
);
#[derive(Clone, Copy, Debug)]
pub struct ParticipantCap {
   pub patch: super::CodePatch,
   pub old_limit: usize,
   pub new_limit: usize,
   pub post_call: usize,
}

fn participant_candidate(image: &Image<'_>, at: usize) -> Option<(usize, usize, usize)> {
   let (start, end) = image.function_bounds(at)?;
   let body = entry(image, start)?;
   let hits = PARTICIPANT_DISPATCH.find_in(body);
   let [offset] = hits.as_slice() else { return None };
   let dispatch = start.checked_add(*offset)?;
   let add = image.read(dispatch.checked_add(34)?, 3)?;
   if add != [0x48,0x01,0xc1] && add != [0x48,0x03,0xc8] { return None; }
   let table = relative(image, dispatch.checked_add(26)?)?;
   let delta = i32::from_le_bytes(image.read(table.checked_add(7*4)?,4)?.try_into().ok()?);
   let branch = table.checked_add_signed(delta as isize)?;
   if branch < start || branch >= at || at >= end { return None; }
   if Pattern::new("F3 41 0F 10 70 20").find_in(image.read(branch, 64)?).len() != 1 {
      return None;
   }
   // Matched participant lookup branches to add rsi,r13 immediately
   // before the cap. Require the exact conditional edge in this case.
   let cap_block = at.checked_sub(3)?;
   let add = image.read(cap_block, 3)?;
   if add != [0x4c,0x01,0xee] && add != [0x49,0x03,0xf5] { return None; }
   let region = image.read(branch, at.checked_sub(branch)?)?;
   let edges = region.windows(6).enumerate().filter(|(i,w)| {
      w[..2] == [0x0f,0x85] && relative(image, branch+*i+2) == Some(cap_block)
   }).count();
   if edges != 1 { return None; }
   let site = at.checked_add(12)?;
   let old_limit = relative(image, site)?;
   if image.read(old_limit,4)? != 2.0_f32.to_le_bytes() { return None; }
   let tail = image.read(at, 74)?;
   let hits = PARTICIPANT_SEND.find_in(tail);
   let [off] = hits.as_slice() else { return None };
   let post_call = at.checked_add(*off)?.checked_add(10)?;
   call(image, post_call)?;
   Some((site,old_limit,post_call))
}

pub fn locate_participant_cap(image: &Image<'_>) -> Found<ParticipantCap> {
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("participant cap: requires PE64".into());
   }
   let sites: Vec<_> = image.scan(PARTICIPANT_CAP).into_iter()
      .filter_map(|at| participant_candidate(image, at)).collect();
   let (site,old_limit,post_call) = crate::one("participant cap", &sites)?;
   let next = site.checked_add(4).ok_or("participant cap: overflow")?;
   let mut found = None;
   for segment in &image.segments {
      if segment.executable || segment.writable { continue; }
      for offset in (0..segment.bytes.len().saturating_sub(3)).step_by(4) {
         if segment.bytes[offset..offset+4] != 4.0_f32.to_le_bytes() { continue; }
         let at = segment.addr + offset;
         if at % 4 != 0 { continue; }
         let Ok(delta) = i32::try_from(at as i128-next as i128) else { continue };
         found = Some((at,delta));
         break;
      }
      if found.is_some() { break; }
   }
   let (new_limit,delta) = found.ok_or("participant cap: no immutable in-range 4.0 literal")?;
   let shipped = image.read(site,4).and_then(|b| b.try_into().ok())
      .ok_or("participant cap: missing displacement")?;
   Ok(ParticipantCap {
      patch: super::CodePatch {site,len:4,shipped,patched:delta.to_le_bytes()},
      old_limit,new_limit,post_call,
   })
}

// Minimal experiment: verify both direct call sites in the same nested
// participant dispatcher and the exact six-instruction scalar leaf.
const PARTICIPANT_GAIN_LEAF: Pattern = Pattern::new(
   "0F 57 C0 F3 0F 5F C8 F3 0F 11 89 A0 02 00 00 F3 0F 59 89 A4 02 00 00 F3 0F 11 89 98 02 00 00 C3"
);
const PARTICIPANT_REPLAY: Pattern = Pattern::new(
   "F3 0F 5F 85 84 02 00 00 48 8B 0B F3 0F 10 0D ?? ?? ?? ?? F3 0F 5D C8 48 83 C1 40 E8 ?? ?? ?? ?? 90"
);

#[derive(Clone, Copy, Debug)]
pub struct ParticipantGainCalls {
   pub update: usize,
   pub replay: usize,
   pub leaf: usize,
}

pub fn locate_participant_gain_calls(image: &Image<'_>) -> Found<ParticipantGainCalls> {
   if !matches!(image.format, Format::Pe) || image.pointer_width != 8 {
      return Err("participant gain: requires PE64".into());
   }
   let candidates: Vec<_> = image.scan(PARTICIPANT_CAP).into_iter()
      .filter_map(|at| participant_candidate(image, at)).collect();
   let (_, _, update) = crate::one("participant gain update", &candidates)?;
   let candidate = || -> Option<ParticipantGainCalls> {
      let leaf = call(image, update)?;
      if PARTICIPANT_GAIN_LEAF.find_in(image.read(leaf,32)?).as_slice() != [0] {
         return None;
      }
      let (start, _) = image.function_bounds(update)?;
      let body = entry(image, start)?;
      let hits = PARTICIPANT_REPLAY.find_in(body);
      let [offset] = hits.as_slice() else { return None };
      let anchor = start.checked_add(*offset)?;
      let limit = relative(image, anchor.checked_add(15)?)?;
      if image.read(limit,4)? != 2.0_f32.to_le_bytes() { return None; }
      let replay = anchor.checked_add(27)?;
      if replay == update || call(image,replay)? != leaf { return None; }
      Some(ParticipantGainCalls { update, replay, leaf })
   };
   candidate().ok_or_else(|| "participant gain: leaf or second call differs".into())
}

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
