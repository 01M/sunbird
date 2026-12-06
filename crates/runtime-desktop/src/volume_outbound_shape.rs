//! Temporary outbound settings census. Only aggregate categories leave this module.
//! Separate from the response-only probe; not a settings codec or rewriter.

use base64::{Engine, prelude::{BASE64_STANDARD, BASE64_STANDARD_NO_PAD}};
use serde::Deserialize;

#[cfg(all(test, windows, target_arch = "x86_64"))]
#[path = "volume_final_body.rs"]
pub mod volume_final_body;

pub(super) const MAX_ENCODED: usize = 1024 * 1024;
const MAX_WIRE: usize = MAX_ENCODED / 4 * 3;
const MAX_FIELDS: usize = 32768;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Error {
   TooLarge,
   TooManyFields,
   Malformed,
   Unsupported,
}

impl Error {
   pub(super) fn label(&self) -> &'static str {
      match self {
         Self::TooLarge => "size-limit",
         Self::TooManyFields => "field-limit",
         Self::Malformed => "malformed-wire",
         Self::Unsupported => "unsupported-shape",
      }
   }
}


struct Field<'a> {
   number: u64,
   wire: u8,
   data: &'a [u8],
}

fn varint(input: &mut &[u8]) -> Result<u64, Error> {
   let mut value = 0u64;
   for i in 0..10 {
      let (&byte, rest) = input.split_first().ok_or(Error::Malformed)?;
      *input = rest;
      if i == 9 && byte > 1 {
         return Err(Error::Malformed);
      }
      value |= u64::from(byte & 0x7f) << (7 * i);
      if byte & 0x80 == 0 {
         return Ok(value);
      }
   }
   Err(Error::Malformed)
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], Error> {
   if len > input.len() {
      return Err(Error::Malformed);
   }
   let (data, rest) = input.split_at(len);
   *input = rest;
   Ok(data)
}

fn next<'a>(input: &mut &'a [u8], budget: &mut usize) -> Result<Option<Field<'a>>, Error> {
   if input.is_empty() {
      return Ok(None);
   }
   *budget = budget.checked_sub(1).ok_or(Error::TooManyFields)?;
   let tag = varint(input)?;
   let number = tag >> 3;
   let wire = (tag & 7) as u8;
   if number == 0 || number > 0x1fff_ffff {
      return Err(Error::Malformed);
   }
   let data = match wire {
      0 => {
         varint(input)?;
         &[][..]
      }
      1 => take(input, 8)?,
      2 => {
         let len = usize::try_from(varint(input)?).map_err(|_| Error::Malformed)?;
         take(input, len)?
      }
      5 => take(input, 4)?,
      _ => return Err(Error::Unsupported),
   };
   Ok(Some(Field { number, wire, data }))
}


const MAX_BODY: usize = MAX_ENCODED + 4096;

#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
   entries: usize,
   absent: usize,
   raw100: usize,
   raw150: usize,
   other_stock: usize,
   outside_or_invalid: usize,
}

impl Counts {
   fn add(&mut self, value: Option<f32>) {
      self.entries += 1;
      match value {
         None => self.absent += 1,
         Some(100.0) => self.raw100 += 1,
         Some(150.0) => self.raw150 += 1,
         Some(v) if v.is_finite() && (0.0..=200.0).contains(&v) => self.other_stock += 1,
         Some(_) => self.outside_or_invalid += 1,
      }
   }
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Census {
   audio_present: bool,
   user: Counts,
   stream: Counts,
}

fn entry_volume(mut input: &[u8], budget: &mut usize) -> Result<Option<f32>, Error> {
   let mut key_seen = false;
   let mut setting_seen = false;
   let mut volume = None;
   while let Some(field) = next(&mut input, budget)? {
      match field.number {
         1 => {
            if field.wire != 1 || key_seen { return Err(Error::Unsupported); }
            key_seen = true; // Never interpret the fixed64 key.
         },
         2 => {
            if field.wire != 2 || setting_seen { return Err(Error::Unsupported); }
            setting_seen = true;
            let mut setting = field.data;
            while let Some(f) = next(&mut setting, budget)? {
               if f.number == 2 {
                  if f.wire != 5 || volume.is_some() { return Err(Error::Unsupported); }
                  let bytes = f.data.try_into().map_err(|_| Error::Malformed)?;
                  volume = Some(f32::from_le_bytes(bytes));
               }
            }
         },
         _ => {},
      }
   }
   if !key_seen || !setting_seen { return Err(Error::Unsupported); }
   Ok(volume)
}

fn inspect(mut input: &[u8]) -> Result<Census, Error> {
   if input.len() > MAX_WIRE { return Err(Error::TooLarge); }
   let mut budget = MAX_FIELDS;
   let mut result = Census::default();
   while let Some(field) = next(&mut input, &mut budget)? {
      if field.number != 16 { continue; }
      if field.wire != 2 || result.audio_present { return Err(Error::Unsupported); }
      result.audio_present = true;
      let mut audio = field.data;
      while let Some(map) = next(&mut audio, &mut budget)? {
         if !matches!(map.number, 1 | 2) { continue; }
         if map.wire != 2 { return Err(Error::Unsupported); }
         let value = entry_volume(map.data, &mut budget)?;
         let counts = if map.number == 1 { &mut result.user } else { &mut result.stream };
         counts.add(value);
      }
   }
   Ok(result)
}

// Ignore all other JSON fields; do not retain a general-purpose JSON tree.
// Duplicate settings keys, missing field and non-string values are rejected.
#[derive(Deserialize)]
struct Envelope {
   settings: String,
}

fn envelope(body: &[u8]) -> Result<Census, &'static str> {
   if body.is_empty() { return Err("unavailable-or-empty-body"); }
   if body.len() > MAX_BODY { return Err("size-limit"); }
   if !matches!(body.iter().copied().find(|b| !b.is_ascii_whitespace()), Some(b'{')) {
      return Err("unsupported-envelope");
   }
   let envelope: Envelope = serde_json::from_slice(body).map_err(|_| "invalid-envelope")?;
   if envelope.settings.len() > MAX_ENCODED { return Err("size-limit"); }
   let wire = BASE64_STANDARD.decode(&envelope.settings)
      .or_else(|_| BASE64_STANDARD_NO_PAD.decode(&envelope.settings))
      .map_err(|_| "invalid-base64")?;
   inspect(&wire).map_err(|err| err.label())
}

pub(super) fn record(seq: usize, body: &[u8]) {
   match envelope(body) {
      Ok(c) => log::info!(
         "volume-outbound: seq={seq} shape=ok audio_present={} user_entries={} user_absent={} user_raw100={} user_raw150={} user_other_stock={} user_outside_or_invalid={} stream_entries={} stream_absent={} stream_raw100={} stream_raw150={} stream_other_stock={} stream_outside_or_invalid={}",
         c.audio_present, c.user.entries, c.user.absent, c.user.raw100, c.user.raw150,
         c.user.other_stock, c.user.outside_or_invalid, c.stream.entries, c.stream.absent,
         c.stream.raw100, c.stream.raw150, c.stream.other_stock, c.stream.outside_or_invalid,
      ),
      Err(label) => log::info!("volume-outbound: seq={seq} shape={label}"),
   }
}

#[cfg(test)]
mod tests {
   use super::*;

   fn len_field(tag: &[u8], body: &[u8]) -> Vec<u8> {
      let mut out = tag.to_vec();
      let mut len = body.len();
      while len >= 128 {
         out.push((len as u8 & 0x7f) | 0x80);
         len >>= 7;
      }
      out.push(len as u8);
      out.extend_from_slice(body);
      out
   }

   fn entry(tag: u8, value: Option<f32>) -> Vec<u8> {
      let mut setting = vec![0x08, 1]; // synthetic mute field
      if let Some(value) = value {
         setting.push(0x15);
         setting.extend(value.to_le_bytes());
      }
      let mut body = vec![0x09, 1, 0, 0, 0, 0, 0, 0, 0];
      body.extend(len_field(&[0x12], &setting));
      len_field(&[tag], &body)
   }

   #[test]
   fn categories_and_map_separation() {
      let mut audio = Vec::new();
      for v in [None, Some(100.0), Some(150.0), Some(0.0), Some(200.0), Some(201.0)] {
         audio.extend(entry(0x0a, v));
      }
      for v in [Some(150.0), Some(f32::NAN), Some(f32::INFINITY), Some(-1.0)] {
         // Test each invalid stream value independently.
         let s = inspect(&len_field(&[0x82,1], &entry(0x12, v))).unwrap();
         assert_eq!(s.user, Counts::default());
         assert_eq!(s.stream.entries, 1);
         assert_eq!(s.stream.raw150, usize::from(v == Some(150.0)));
         assert_eq!(s.stream.outside_or_invalid, usize::from(v != Some(150.0)));
      }
      audio.extend(entry(0x12, Some(150.0)));
      assert!(audio.len() >= 128);
      let c = inspect(&len_field(&[0x82,1], &audio)).unwrap();
      assert_eq!(c.user, Counts { entries: 6, absent: 1, raw100: 1, raw150: 1, other_stock: 2, outside_or_invalid: 1 });
      assert_eq!(c.stream, Counts { entries: 1, raw150: 1, ..Counts::default() });
   }

   #[test]
   fn fixture_length_varint_boundaries() {
      for (len, prefix) in [(0, &[0x00][..]), (127, &[0x7f]), (128, &[0x80,0x01]),
         (16383, &[0xff,0x7f]), (16384, &[0x80,0x80,0x01])] {
         let body = vec![0x55; len];
         let field = len_field(&[0x0a], &body);
         assert_eq!(&field[1..1+prefix.len()], prefix);
         assert_eq!(&field[1+prefix.len()..], body.as_slice());
      }
   }

   #[test]
   fn absent_empty_and_unrelated() {
      assert_eq!(inspect(&[]), Ok(Census::default()));
      assert_eq!(inspect(&[0x0a,2,0xff,0xff]), Ok(Census::default()));
      assert_eq!(inspect(&[0x82,1,0]), Ok(Census { audio_present: true, ..Census::default() }));
   }

   #[test]
   fn malformed_and_duplicate_fields() {
      assert_eq!(inspect(&[0x82,1,5,0x0a,4]), Err(Error::Malformed));
      assert_eq!(inspect(&[0]), Err(Error::Malformed));
      assert_eq!(inspect(&[0xff;10]), Err(Error::Malformed));
      assert_eq!(inspect(&[0x82,1,0,0x82,1,0]), Err(Error::Unsupported));
      let mut body = vec![0x09,1,0,0,0,0,0,0,0];
      body.extend(len_field(&[0x12], &[0x15,0,0,0,0,0x15,0,0,0,0]));
      let duplicate = len_field(&[0x0a], &body);
      assert_eq!(inspect(&len_field(&[0x82,1], &duplicate)), Err(Error::Unsupported));
      assert_eq!(inspect(&[0x82,1,2,0x0a,0]), Err(Error::Unsupported));
   }

   #[test]
   fn envelope_valid_and_rejected() {
      for encoded in [BASE64_STANDARD.encode([0x82,1,0]), BASE64_STANDARD_NO_PAD.encode([0x82,1,0])] {
         let body = format!(r#"{{"settings":"{encoded}","other":{{"ignored":true}}}}"#);
         assert!(envelope(body.as_bytes()).unwrap().audio_present);
      }
      assert_eq!(envelope(b""), Err("unavailable-or-empty-body"));
      assert_eq!(envelope(b"[]"), Err("unsupported-envelope"));
      assert_eq!(envelope(br#"{}"#), Err("invalid-envelope"));
      assert_eq!(envelope(br#"{"settings":1}"#), Err("invalid-envelope"));
      assert_eq!(envelope(br#"{"settings":"","settings":""}"#), Err("invalid-envelope"));
      assert_eq!(envelope(br#"{"settings":"!"}"#), Err("invalid-base64"));
      assert_eq!(envelope(br#"{"settings":""}"#), Ok(Census::default()));
      // Exercise actual padding differences with a valid two-byte wire message.
      for encoded in [BASE64_STANDARD.encode([8,0]), BASE64_STANDARD_NO_PAD.encode([8,0])] {
         assert_eq!(envelope(format!(r#"{{"settings":"{encoded}"}}"#).as_bytes()), Ok(Census::default()));
      }
   }

   #[test]
   fn limits() {
      assert_eq!(inspect(&vec![0; MAX_WIRE + 1]), Err(Error::TooLarge));
      assert_eq!(inspect(&[0x08,0].repeat(MAX_FIELDS + 1)), Err(Error::TooManyFields));
      assert_eq!(envelope(&vec![0; MAX_BODY + 1]), Err("size-limit"));
      let body = format!(r#"{{"settings":"{}"}}"#, "A".repeat(MAX_ENCODED+1));
      assert_eq!(envelope(body.as_bytes()), Err("size-limit"));
   }
}
