//! Synthetic final-body decision and recording sink. Compiled only in Windows x64 tests.

use std::{collections::HashSet, fmt};

use base64::{Engine, prelude::{BASE64_STANDARD, BASE64_STANDARD_NO_PAD}};
use serde::{
   Deserialize, Deserializer,
   de::{self, MapAccess, Visitor},
};

use super::{Error, MAX_BODY, MAX_ENCODED, MAX_FIELDS, MAX_WIRE, next};

const CAP: f32 = 200.0;

fn length_delimited(field: super::Field<'_>) -> Result<&[u8], Error> {
   if field.wire != 2 {
      return Err(Error::Unsupported);
   }
   Ok(field.data)
}

fn set_once<T>(slot: &mut Option<T>, value: T) -> Result<(), Error> {
   if slot.is_some() {
      return Err(Error::Unsupported);
   }
   *slot = Some(value);
   Ok(())
}

fn cap_offsets(wire: &[u8]) -> Result<Vec<usize>, Error> {
   if wire.len() > MAX_WIRE {
      return Err(Error::TooLarge);
   }
   let mut budget = MAX_FIELDS;
   let mut top = wire;
   let mut audio = None;
   while let Some(field) = next(&mut top, &mut budget)? {
      if field.number == 16 {
         set_once(&mut audio, length_delimited(field)?)?;
      }
   }

   let mut offsets = Vec::new();
   let Some(mut audio) = audio else { return Ok(offsets) };
   let mut identities = HashSet::new();
   while let Some(map) = next(&mut audio, &mut budget)? {
      if !matches!(map.number, 1 | 2) {
         continue;
      }
      let context = map.number;
      let mut entry = length_delimited(map)?;
      let (mut key, mut setting) = (None, None);
      while let Some(field) = next(&mut entry, &mut budget)? {
         match field.number {
            1 if field.wire == 1 => set_once(&mut key, field.data)?,
            1 => return Err(Error::Unsupported),
            2 => set_once(&mut setting, length_delimited(field)?)?,
            _ => {}
         }
      }
      let key = key.ok_or(Error::Unsupported)?;
      let mut setting = setting.ok_or(Error::Unsupported)?;
      if !identities.insert((context, key)) {
         return Err(Error::Unsupported);
      }

      let mut volume = None;
      while let Some(field) = next(&mut setting, &mut budget)? {
         if field.number != 2 {
            continue;
         }
         if field.wire != 5 {
            return Err(Error::Unsupported);
         }
         set_once(&mut volume, field.data)?;
      }
      if let Some(bytes) = volume {
         let value = f32::from_le_bytes(bytes.try_into().map_err(|_| Error::Malformed)?);
         if !value.is_finite() || value < 0.0 {
            return Err(Error::Unsupported);
         }
         if value > CAP {
            // The reader returns slices of this wire buffer.
            offsets.push(bytes.as_ptr() as usize - wire.as_ptr() as usize);
         }
      }
   }
   Ok(offsets)
}

#[derive(Debug)]
struct Envelope<'a> {
   settings: &'a str,
}

impl<'de> Deserialize<'de> for Envelope<'de> {
   fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct EnvelopeVisitor;

      impl<'de> Visitor<'de> for EnvelopeVisitor {
         type Value = Envelope<'de>;

         fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a JSON object with a literal Base64 settings string")
         }

         fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
            let mut keys = HashSet::new();
            let mut settings = None;
            while let Some(key) = map.next_key::<String>()? {
               let is_settings = key == "settings";
               if !keys.insert(key) {
                  return Err(de::Error::custom("duplicate envelope key"));
               }
               if is_settings {
                  settings = Some(map.next_value()?);
               } else {
                  // Validate JSON while leaving the original representation in place.
                  map.next_value::<serde_json::Value>()?;
               }
            }
            Ok(Envelope { settings: settings.ok_or_else(|| de::Error::missing_field("settings"))? })
         }
      }

      deserializer.deserialize_map(EnvelopeVisitor)
   }
}

fn contain(body: &[u8]) -> Result<Option<Vec<u8>>, Error> {
   if body.len() > MAX_BODY {
      return Err(Error::TooLarge);
   }
   let envelope: Envelope<'_> = serde_json::from_slice(body).map_err(|_| Error::Malformed)?;
   let encoded = envelope.settings;
   if encoded.len() > MAX_ENCODED {
      return Err(Error::TooLarge);
   }
   let engine = if encoded.ends_with('=') { &BASE64_STANDARD } else { &BASE64_STANDARD_NO_PAD };
   let wire = engine.decode(encoded).map_err(|_| Error::Malformed)?;
   let offsets = cap_offsets(&wire)?;
   if offsets.is_empty() {
      return Ok(None);
   }

   let mut capped = wire.clone();
   for offset in offsets {
      capped[offset..offset + 4].copy_from_slice(&CAP.to_le_bytes());
   }
   let encoded_capped = engine.encode(capped);
   let start = encoded.as_ptr() as usize - body.as_ptr() as usize;
   let mut output = body.to_vec();
   output[start..start + encoded.len()].copy_from_slice(encoded_capped.as_bytes());
   Ok(Some(output))
}

pub fn contain_owned_body(body: &[u8]) -> Result<Option<Vec<u8>>, ()> {
   contain(body).map_err(|_| ())
}

#[derive(Clone, Copy)]
enum Mode {
   Disarmed,
   Armed,
}

#[derive(Clone, Copy)]
enum Route {
   Candidate,
   Unrelated,
   Unknown,
}

fn classify(method: &str, path: Option<&str>) -> Route {
   match (method, path) {
      (method, Some("/users/@me/settings-proto/1")) if method.eq_ignore_ascii_case("PATCH") => {
         Route::Candidate
      }
      ("GET", Some("/synthetic/unrelated")) => Route::Unrelated,
      _ => Route::Unknown,
   }
}

#[derive(Debug, PartialEq, Eq)]
enum Body {
   Bytes(Vec<u8>),
   Absent,
   Opaque,
}

enum Action {
   Pass,
   Drop,
   Replace(Vec<u8>),
}

enum Deferred {
   Ready(Action),
   WrapFailed,
   Cancelled,
}

enum Observation {
   Failed,
   Now(Action, Option<Vec<u8>>),
   Later(Deferred, Option<Vec<u8>>),
}

impl Observation {
   fn resolve(self) -> Action {
      let (action, prior) = match self {
         Self::Failed => return Action::Pass,
         Self::Now(action, prior) | Self::Later(Deferred::Ready(action), prior) => (action, prior),
         Self::Later(Deferred::WrapFailed, prior) => (Action::Pass, prior),
         Self::Later(Deferred::Cancelled, _) => return Action::Drop,
      };
      match action {
         Action::Pass => prior.map_or(Action::Pass, Action::Replace),
         action => action,
      }
   }
}

#[derive(Clone, Copy)]
enum ReplaceSupport {
   Supported,
   PriorFails,
   FinalFails,
}

#[derive(Debug, PartialEq, Eq)]
enum Rejected {
   Route,
   Body,
   Invalid(Error),
   Replacement,
}

#[derive(Default)]
struct Sink(Vec<Body>);

impl Sink {
   fn finish(
      &mut self,
      mode: Mode,
      route: Route,
      mut body: Body,
      observation: Observation,
      support: ReplaceSupport,
   ) -> Result<(), Rejected> {
      match observation.resolve() {
         Action::Drop => return Ok(()),
         Action::Replace(bytes)
            if matches!(body, Body::Bytes(_) | Body::Absent)
               && !matches!(support, ReplaceSupport::PriorFails) =>
         {
            body = Body::Bytes(bytes);
         }
         _ => {}
      }

      if matches!(mode, Mode::Armed) {
         match route {
            Route::Unknown => return Err(Rejected::Route),
            Route::Unrelated => {}
            Route::Candidate => {
               let Body::Bytes(bytes) = &body else { return Err(Rejected::Body) };
               if let Some(capped) = contain(bytes).map_err(Rejected::Invalid)? {
                  if matches!(support, ReplaceSupport::FinalFails) {
                     return Err(Rejected::Replacement);
                  }
                  body = Body::Bytes(capped);
               }
            }
         }
      }
      self.0.push(body);
      Ok(())
   }
}

#[derive(Deserialize)]
struct Goldens {
   outgoing: Vec<Golden>,
   uncertain_or_invalid: Vec<Invalid>,
}

#[derive(Deserialize)]
struct Golden {
   name: String,
   input_hex: String,
   expected_hex: String,
}

#[derive(Deserialize)]
struct Invalid {
   name: String,
   input_hex: String,
}

fn goldens() -> Goldens {
   serde_json::from_str(include_str!(
      "../../../diagnostics/volume-sync/fixtures/vectors.json"
   ))
   .unwrap()
}

fn hex(input: &str) -> Vec<u8> {
   assert_eq!(input.len() % 2, 0);
   input.as_bytes().chunks_exact(2)
      .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
      .collect()
}

fn envelope(wire: &[u8], padded: bool) -> Vec<u8> {
   let engine = if padded { &BASE64_STANDARD } else { &BASE64_STANDARD_NO_PAD };
   format!(
      " {{ \"other\": {{\"large\":9007199254740993,\"n\":1e-10}}, \"settings\" : \"{}\", \"last\": [true,null] }}\n",
      engine.encode(wire)
   )
   .into_bytes()
}

#[test]
fn outgoing_golden_bytes() {
   let vectors = goldens();
   assert_eq!(vectors.outgoing.len(), 7);
   for vector in vectors.outgoing {
      let wire = hex(&vector.input_hex);
      let expected = hex(&vector.expected_hex);
      for padded in [false, true] {
         let input = envelope(&wire, padded);
         let capped = contain(&input).unwrap();
         assert_eq!(capped.is_some(), wire != expected, "{}", vector.name);
         let result = capped.as_ref().unwrap_or(&input);
         assert_eq!(*result, envelope(&expected, padded), "{}", vector.name);
         assert_eq!(contain(result), Ok(None), "{}", vector.name);
         assert_eq!(input, envelope(&wire, padded), "{}", vector.name);
      }
   }
}

#[test]
fn outgoing_golden_rejections() {
   let vectors = goldens();
   assert_eq!(vectors.uncertain_or_invalid.len(), 6);
   for vector in vectors.uncertain_or_invalid {
      let wire = hex(&vector.input_hex);
      let input = envelope(&wire, true);
      assert!(contain(&input).is_err(), "{}", vector.name);
      assert_eq!(input, envelope(&wire, true), "{}", vector.name);
   }
}

#[test]
fn invalid_envelopes() {
   for input in [
      "",
      "[]",
      "{}",
      r#"{"settings":null}"#,
      r#"{"settings":"%%"}"#,
      r#"{"settings":"YQ"} trailing"#,
      r#"{"settings":"","s\u0065ttings":""}"#,
      r#"{"extra":1,"settings":"","extra":2}"#,
      r#"{"settings":"\u0041AAA"}"#,
      r#"{"settings":"","other":[1,]}"#,
   ] {
      assert_eq!(contain(input.as_bytes()), Err(Error::Malformed), "{input}");
   }
   assert_eq!(contain(br#"{"settings":""}"#), Ok(None));
}

#[test]
fn wire_and_size_limits() {
   assert_eq!(contain(&vec![b' '; MAX_BODY + 1]), Err(Error::TooLarge));
   let oversized = format!(r#"{{"settings":"{}"}}"#, "A".repeat(MAX_ENCODED + 1));
   assert_eq!(contain(oversized.as_bytes()), Err(Error::TooLarge));
   assert_eq!(cap_offsets(&vec![0; MAX_WIRE + 1]), Err(Error::TooLarge));
   assert_eq!(cap_offsets(&[0x08, 0].repeat(MAX_FIELDS)), Ok(vec![]));
   assert_eq!(cap_offsets(&[0x08, 0].repeat(MAX_FIELDS + 1)), Err(Error::TooManyFields));

   for wire in [
      "00", "0e", "820180", "8201ffffffffffffffffff02", "8201ffffffffffffffffff01",
      "820100820100", "800100", "8201020800", "8201020a00",
      "82010f0a0d09000000000000000012001200",
      "8201160a140900000000000000000900000000000000001200",
      "82010f0a0d09000000000000000012021000",
   ] {
      assert!(cap_offsets(&hex(wire)).is_err(), "{wire}");
   }

   let mut incomplete = hex(&goldens().outgoing[1].input_hex);
   incomplete.push(0x80);
   assert_eq!(contain(&envelope(&incomplete, true)), Err(Error::Malformed));
}

pub fn extended() -> (Vec<u8>, Vec<u8>) {
   let vectors = goldens();
   let vector = &vectors.outgoing[2];
   (envelope(&hex(&vector.input_hex), true), envelope(&hex(&vector.expected_hex), true))
}

const CANDIDATE: &str = "/users/@me/settings-proto/1";

#[test]
fn stock_and_explicitly_unrelated_keep_action_semantics() {
   let (extended, _) = extended();
   let mut sink = Sink::default();
   for (mode, method, path) in [
      (Mode::Disarmed, "PATCH", CANDIDATE),
      (Mode::Armed, "GET", "/synthetic/unrelated"),
   ] {
      let route = classify(method, Some(path));
      sink.finish(
         mode, route, Body::Bytes(extended.clone()), Observation::Failed, ReplaceSupport::Supported,
      ).unwrap();
      sink.finish(
         mode, route, Body::Bytes(extended.clone()),
         Observation::Now(Action::Replace(vec![3]), Some(vec![2])), ReplaceSupport::Supported,
      ).unwrap();
      sink.finish(
         mode, route, Body::Bytes(extended.clone()),
         Observation::Now(Action::Replace(vec![3]), None), ReplaceSupport::PriorFails,
      ).unwrap();
      sink.finish(
         mode, route, Body::Opaque, Observation::Now(Action::Drop, Some(vec![1])),
         ReplaceSupport::Supported,
      ).unwrap();
   }
   assert_eq!(sink.0, [
      Body::Bytes(extended.clone()), Body::Bytes(vec![3]), Body::Bytes(extended.clone()),
      Body::Bytes(extended.clone()), Body::Bytes(vec![3]), Body::Bytes(extended),
   ]);
}

#[test]
fn armed_sink_uses_final_body_and_precedence() {
   let (extended, capped) = extended();
   assert_ne!(extended, capped);
   let route = classify("patch", Some(CANDIDATE));
   let mut sink = Sink::default();
   sink.finish(
      Mode::Armed, route, Body::Absent, Observation::Now(Action::Replace(extended.clone()), None),
      ReplaceSupport::Supported,
   ).unwrap();
   assert_eq!(sink.0, [Body::Bytes(capped.clone())]);
   for (original, observed, support, expected) in [
      (extended.clone(), Observation::Failed, ReplaceSupport::Supported, capped.clone()),
      (extended.clone(), Observation::Now(Action::Pass, None), ReplaceSupport::Supported, capped.clone()),
      (capped.clone(), Observation::Now(Action::Replace(extended.clone()), None),
         ReplaceSupport::Supported, capped.clone()),
      (vec![0], Observation::Now(Action::Pass, Some(extended.clone())),
         ReplaceSupport::Supported, capped.clone()),
      (vec![0], Observation::Later(Deferred::WrapFailed, Some(extended.clone())),
         ReplaceSupport::Supported, capped.clone()),
      (extended.clone(), Observation::Later(Deferred::WrapFailed, None),
         ReplaceSupport::Supported, capped.clone()),
      (vec![0], Observation::Later(Deferred::Ready(Action::Pass), Some(extended.clone())),
         ReplaceSupport::Supported, capped.clone()),
      (vec![0], Observation::Later(Deferred::Ready(Action::Replace(extended.clone())), Some(vec![1])),
         ReplaceSupport::Supported, capped.clone()),
      (extended, Observation::Now(Action::Replace(vec![0]), None), ReplaceSupport::PriorFails, capped),
      (b" { \"settings\" : \"\" } ".to_vec(), Observation::Failed,
         ReplaceSupport::FinalFails, b" { \"settings\" : \"\" } ".to_vec()),
   ] {
      let mut sink = Sink::default();
      sink.finish(Mode::Armed, route, Body::Bytes(original), observed, support).unwrap();
      assert_eq!(sink.0, [Body::Bytes(expected)]);
   }
}

#[test]
fn armed_sink_rejects_failures_and_unknowns() {
   let (extended, capped) = extended();
   let route = classify("PATCH", Some(CANDIDATE));
   let mut sink = Sink::default();
   for (body, observed, support, expected) in [
      (Body::Opaque, Observation::Now(Action::Replace(capped.clone()), None),
         ReplaceSupport::Supported, Rejected::Body),
      (Body::Absent, Observation::Failed, ReplaceSupport::Supported, Rejected::Body),
      (Body::Bytes(vec![0]), Observation::Now(Action::Replace(capped.clone()), None),
         ReplaceSupport::PriorFails, Rejected::Invalid(Error::Malformed)),
      (Body::Bytes(capped), Observation::Later(Deferred::Ready(Action::Replace(vec![0])), None),
         ReplaceSupport::Supported, Rejected::Invalid(Error::Malformed)),
      (Body::Bytes(vec![0]), Observation::Later(Deferred::WrapFailed, None),
         ReplaceSupport::Supported, Rejected::Invalid(Error::Malformed)),
      (Body::Bytes(vec![0]), Observation::Failed,
         ReplaceSupport::Supported, Rejected::Invalid(Error::Malformed)),
      (Body::Bytes(extended.clone()), Observation::Failed,
         ReplaceSupport::FinalFails, Rejected::Replacement),
   ] {
      assert_eq!(sink.finish(Mode::Armed, route, body, observed, support), Err(expected));
   }

   for path in [None, Some("/users/@me/settings-proto/2"), Some("/users/@me/settings-proto/1?x=1")] {
      assert_eq!(sink.finish(
         Mode::Armed, classify("PATCH", path), Body::Bytes(extended.clone()),
         Observation::Failed, ReplaceSupport::Supported,
      ), Err(Rejected::Route));
   }
   for observation in [
      Observation::Now(Action::Drop, None),
      Observation::Later(Deferred::Ready(Action::Drop), Some(extended.clone())),
      Observation::Later(Deferred::Cancelled, Some(extended.clone())),
   ] {
      assert_eq!(sink.finish(
         Mode::Armed, route, Body::Bytes(extended.clone()), observation, ReplaceSupport::Supported,
      ), Ok(()));
   }
   assert!(sink.0.is_empty());
}
