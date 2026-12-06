//! Bounded wire-shape census, not a settings decoder or serializer.
//! Never decode a key, volume, timestamp or unrelated length-delimited value.

pub(crate) const MAX_ENCODED: usize = 1024 * 1024;
const MAX_WIRE: usize = MAX_ENCODED / 4 * 3;
const MAX_FIELDS: usize = 32768;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Error {
    TooLarge,
    TooManyFields,
    Malformed,
    Unsupported,
}

impl Error {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::TooLarge => "size-limit",
            Self::TooManyFields => "field-limit",
            Self::Malformed => "malformed-wire",
            Self::Unsupported => "unsupported-shape",
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Shape {
    pub(crate) audio_present: bool,
    pub(crate) user_entries: usize,
    pub(crate) stream_entries: usize,
    pub(crate) user_volume_fields: usize,
    pub(crate) stream_volume_fields: usize,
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

fn entry_has_volume(mut input: &[u8], budget: &mut usize) -> Result<bool, Error> {
    let mut key_seen = false;
    let mut setting_seen = false;
    let mut volume_seen = false;
    while let Some(field) = next(&mut input, budget)? {
        match field.number {
            1 => {
                if field.wire != 1 || key_seen {
                    return Err(Error::Unsupported);
                }
                key_seen = true; // Do not interpret the fixed64 key.
            }
            2 => {
                if field.wire != 2 || setting_seen {
                    return Err(Error::Unsupported);
                }
                setting_seen = true;
                let mut setting = field.data;
                while let Some(f) = next(&mut setting, budget)? {
                    if f.number == 2 {
                        if f.wire != 5 || volume_seen {
                            return Err(Error::Unsupported);
                        }
                        volume_seen = true; // Do not interpret the float32.
                    }
                }
            }
            _ => {}
        }
    }
    // This is a conservative diagnostic subset, not all valid protobuf.
    if !key_seen || !setting_seen {
        return Err(Error::Unsupported);
    }
    Ok(volume_seen)
}

pub(crate) fn inspect(mut input: &[u8]) -> Result<Shape, Error> {
    if input.len() > MAX_WIRE {
        return Err(Error::TooLarge);
    }
    let mut budget = MAX_FIELDS;
    let mut result = Shape::default();
    while let Some(field) = next(&mut input, &mut budget)? {
        if field.number != 16 {
            continue;
        }
        if field.wire != 2 || result.audio_present {
            return Err(Error::Unsupported);
        }
        result.audio_present = true;
        let mut audio = field.data;
        while let Some(map) = next(&mut audio, &mut budget)? {
            if !matches!(map.number, 1 | 2) {
                continue;
            }
            if map.wire != 2 {
                return Err(Error::Unsupported);
            }
            let present = entry_has_volume(map.data, &mut budget)?;
            if map.number == 1 {
                result.user_entries += 1;
                result.user_volume_fields += usize::from(present);
            } else {
                result.stream_entries += 1;
                result.stream_volume_fields += usize::from(present);
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn len_field(tag: &[u8], body: &[u8]) -> Vec<u8> {
        assert!(body.len() < 128);
        let mut out = tag.to_vec();
        out.push(body.len() as u8);
        out.extend_from_slice(body);
        out
    }

    fn entry(tag: u8, setting: &[u8]) -> Vec<u8> {
        let mut body = vec![0x09, 1, 0, 0, 0, 0, 0, 0, 0];
        body.extend(len_field(&[0x12], setting));
        len_field(&[tag], &body)
    }

    #[test]
    fn absent_and_empty_audio_distinct() {
        assert_eq!(inspect(&[]), Ok(Shape::default()));
        assert_eq!(inspect(&[0x82, 0x01, 0]), Ok(Shape {
            audio_present: true, ..Shape::default()
        }));
    }

    #[test]
    fn counts_only_wire_entries_and_volume_presence() {
        let mut audio = entry(0x0a, &[0x15, 0, 0, 0, 0]);
        audio.extend(entry(0x0a, &[0x08, 1]));
        audio.extend(entry(0x12, &[0x15, 0, 0, 0, 0]));
        let mut wire = vec![0x0a, 2, 0xff, 0xff]; // unrelated nested data skipped
        wire.extend(len_field(&[0x82, 0x01], &audio));
        assert_eq!(inspect(&wire), Ok(Shape {
            audio_present: true, user_entries: 2, stream_entries: 1,
            user_volume_fields: 1, stream_volume_fields: 1,
        }));
    }

    #[test]
    fn malformed_and_unsupported() {
        assert_eq!(inspect(&[0x82, 1, 5, 0x0a, 4]), Err(Error::Malformed));
        assert_eq!(inspect(&[0]), Err(Error::Malformed));
        assert_eq!(inspect(&[0xff; 10]), Err(Error::Malformed));
        assert_eq!(inspect(&[0x82, 1, 0, 0x82, 1, 0]), Err(Error::Unsupported));
        let duplicate = entry(0x0a, &[0x15,0,0,0,0,0x15,0,0,0,0]);
        assert_eq!(inspect(&len_field(&[0x82,1], &duplicate)), Err(Error::Unsupported));
        assert_eq!(inspect(&[0x82,1,2,0x0a,0]), Err(Error::Unsupported));
    }

    #[test]
    fn limits() {
        assert_eq!(inspect(&vec![0; MAX_WIRE + 1]), Err(Error::TooLarge));
        assert_eq!(inspect(&[0x08, 0].repeat(MAX_FIELDS + 1)), Err(Error::TooManyFields));
    }
}
