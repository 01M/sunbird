//! libdiscord's named commands, which take `{"type": name, ...args}` as JSON
//! and answer in JSON, and the pending reply store the client is read from.

use std::collections::HashMap;

#[cfg(desktop_locators)] use phoenix_hook::arm64::Insn;

use crate::{
   Found,
   index::{
      Func,
      Index,
      Isa,
      Native,
      Op,
      Reg,
      Step,
      Value,
   },
};

/// The command runner and what it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Commands {
   /// `runner(client: &Client, json: *const u8, len) -> Pin<Box<dyn Future<
   /// Output = Vec<u8>>>>`, Rust ABI, the box and its vtable in two words.
   pub runner:      usize,
   /// `get_pending_reply`'s store function, `(out, client: &Client,
   /// channel_id)` with the return slot first, which the composer calls
   /// whenever it reads the bar's reply, handing over the client. `None`
   /// where it does not decode, which only loses telling accounts apart.
   pub pending_get: Option<usize>,
}

/// The runner's future polls in `client/src/command.rs`.
const RUNNER_SOURCE: &str = "client/src/command.rs";
/// `Box<dyn Future>` vtables: drop, size, align, then `poll`.
const POLL: usize = 0x18;
const ALIGN: usize = 0x10;

/// The runner loads the vtable of a future whose poll sits in
/// `client/src/command.rs`, and `main` loads the runner's own address.
///
/// The getter is the store function the `get_pending_reply` command calls
/// with the command's client, which every command entry stores just past the
/// arguments it copies:
///
/// ```text
/// entry: mov rax, rcx; mov ecx, args; rep movsb; mov [state + args], rax
///        ..; lea rdx, [future vtable]; ret
/// poll:  mov rsi, [state + args]; ..; mov rcx, rsi; call store function
/// ```
pub fn commands(ix: &Index<'_>) -> Found<Commands> {
   let runners = ix
      .source(RUNNER_SOURCE)
      .iter()
      .flat_map(|poll| future_vtables(ix, poll.start))
      .flat_map(|vtable| {
         ix.loaders(vtable..vtable + 1)
            .iter()
            .map(|func| func.start)
            .collect::<Vec<_>>()
      })
      .collect::<Vec<_>>();
   // `main` hands the runner to the client crate as a function pointer.
   let runners = dedup(runners)
      .into_iter()
      .filter(|&runner| !ix.loaders(runner..runner + 1).is_empty())
      .collect::<Vec<_>>();
   let runner = match runners.as_slice() {
      [runner] => *runner,
      runners => return Err(format!("command runners: {runners:x?}")),
   };
   let getters = entries(ix, b"get_pending_reply")
      .into_iter()
      .filter_map(|entry| store_call(ix, entry))
      .collect::<Vec<_>>();
   // Each registry copy has its own entry, and both reach the same store.
   let pending_get = match dedup(getters).as_slice() {
      [getter] => Some(*getter),
      _ => None,
   };
   Ok(Commands {
      runner,
      pending_get,
   })
}

/// `/shrug` and `/tableflip` with their descriptions' intl keys, which find
/// the built-in command table.
const BUILTIN_ANCHORS: [(&[u8], &[u8]); 2] = [
   (b"shrug", b"COMMAND_SHRUG_DESCRIPTION"),
   (b"tableflip", b"COMMAND_TABLEFLIP_DESCRIPTION"),
];
/// How far an entry's name may sit from its description key.
const NAME_REACH: usize = 0x40;
/// The largest table entry tried. 100825's is 0x58 bytes.
const MAX_ENTRY: usize = 0x100;
/// Discord's longest command name.
const MAX_NAME: usize = 32;
/// The longest intl key read.
const MAX_KEY: usize = 128;
/// The longest description read.
const MAX_TEXT: usize = 256;
/// Discord's limit on a command's options.
const MAX_OPTIONS: usize = 25;

/// Where a built-in entry keeps its fields past its description key, in words.
///
/// The English description's `&str` comes first, then the options'
/// `&[BuiltinOption]`, then a flag byte and the kind byte that names the
/// command's id (`-{kind}`).
pub mod entry {
   pub const DESCRIPTION: usize = 2;
   pub const OPTIONS: usize = 4;
   pub const FLAGS: usize = 6;
   /// The kind, a byte past [`FLAGS`].
   pub const KIND: usize = 1;
}

/// A built-in command's option, 0x58 bytes on 100825. Every option of every
/// built-in is checked against it before the runtime writes one.
pub mod option {
   pub const SIZE: usize = 0x58;
   /// Past the value limits Discord's own options set, which are none when
   /// zero, as are the bytes past [`NAMED`].
   pub const NAME: usize = 0x20;
   pub const KEY: usize = 0x30;
   pub const DESCRIPTION: usize = 0x40;
   pub const REQUIRED: usize = 0x50;
   /// Set where the composer shows the option as a `name:` pill, which
   /// `/me` does and `/shrug` leaves as plain text.
   pub const NAMED: usize = 0x51;
   /// Which of Discord's fixed choice sets the option lists, none when zero.
   pub const CHOICES: usize = 0x53;
   /// Discord's application command option type, as a `u32`.
   pub const TYPE: usize = 0x54;
   /// The option types Discord defines, sub-commands to attachments.
   pub const TYPES: std::ops::RangeInclusive<u32> = 1..=11;
}

/// Discord's built-in slash commands (`/gif`, `/shrug`, ...), which the `/`
/// list shows beside the apps' commands and runs itself.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuiltinTable {
   /// The first entry.
   pub table:   usize,
   pub count:   usize,
   pub stride:  usize,
   /// Where an entry keeps its name's `&str`.
   pub name_at: usize,
   /// Where an entry keeps its description's intl key, the fields in
   /// [`entry`] following it.
   pub key_at:  usize,
   /// `/shrug`'s entry, which every channel lists.
   pub shrug:   usize,
   pub names:   Vec<String>,
}

/// The table, from `state-core/src/builtin_commands.rs`, each entry holding
/// the command's name and its description's intl key as `&str`s, the name a
/// fixed distance from the key:
///
/// ```text
/// entry: .., name: &str, .., key: &str, description: &str,
///        options: &[BuiltinOption], flags: u8, kind: u8, ..
///        {"shrug", 5}, {"COMMAND_SHRUG_DESCRIPTION", 25}
/// ```
///
/// `/shrug`'s and `/tableflip`'s keys place two entries and the name's
/// distance, the entry size is what walks from one to the other over entries
/// alone, and the table is every entry on either side with a name and key.
/// An entry starts where code takes most entries' addresses, and every entry
/// must hold the fields [`entry`] and [`option`] describe.
pub fn builtin_table(ix: &Index<'_>) -> Found<BuiltinTable> {
   let anchors = BUILTIN_ANCHORS.map(|(name, key)| builtin_entry(ix, name, key));
   let [Some((shrug, name_at)), Some((tableflip, tableflip_name_at))] = anchors else {
      return Err(format!("built-in command anchors: {anchors:x?}"));
   };
   if name_at != tableflip_name_at {
      return Err(format!(
         "built-in command names sit at {name_at:#x} and {tableflip_name_at:#x} from their keys"
      ));
   }
   let entry = |key: usize| builtin_name(ix, key, name_at);
   let distance = shrug.abs_diff(tableflip);
   let (low, high) = (shrug.min(tableflip), shrug.max(tableflip));
   let stride = (8..=MAX_ENTRY.min(distance))
      .step_by(8)
      .find(|stride| {
         distance % stride == 0
            && (low..=high)
               .step_by(*stride)
               .all(|key| entry(key).is_some())
      })
      .ok_or("no entry size walks from /shrug to /tableflip")?;
   let first = std::iter::successors(Some(low), |key| key.checked_sub(stride))
      .take_while(|&key| entry(key).is_some())
      .last()
      .unwrap_or(low);
   let names = std::iter::successors(Some(first), |key| key.checked_add(stride))
      .map_while(entry)
      .collect::<Vec<_>>();
   let count = names.len();
   let width = ix.image.pointer_width;
   // Code takes an entry's address to read it, where it starts.
   let mut scored = (0..stride)
      .step_by(width)
      .map(|back| {
         let loaded = (0..count)
            .filter(|at| {
               let start = first + at * stride - back;
               !ix.loaders(start..start + 1).is_empty()
            })
            .count();
         (loaded, back)
      })
      .collect::<Vec<_>>();
   scored.sort_unstable();
   let key_at = match scored.as_slice() {
      [.., (second, _), (best, back)] if *best >= 2 && best > second => *back,
      [(best, back)] if *best >= 2 => *back,
      _ => return Err(format!("no entry start is loaded: {scored:x?}")),
   };
   let table = first - key_at;
   let name_at = key_at
      .checked_add_signed(name_at)
      .ok_or("an entry's name sits before its start")?;
   for (at, name) in names.iter().enumerate() {
      builtin_fields(ix, first + at * stride).map_err(|err| format!("built-in {name:?}: {err}"))?;
   }
   let kinds = (0..count)
      .filter_map(|at| ix.image.read(first + at * stride + kind_at(width), 1))
      .map(|kind| kind[0])
      .collect::<std::collections::HashSet<_>>();
   if kinds.len() != count {
      return Err(format!("built-in kinds repeat: {kinds:x?}"));
   }
   let shrug = names
      .iter()
      .position(|name| name == "shrug")
      .map(|at| table + at * stride)
      .ok_or("no /shrug entry")?;
   Ok(BuiltinTable {
      table,
      count,
      stride,
      name_at,
      key_at,
      shrug,
      names,
   })
}

/// Where the kind byte sits past an entry's description key.
const fn kind_at(width: usize) -> usize {
   entry::FLAGS * width + entry::KIND
}

/// Checks the fields past the description key at `key`: a description and
/// options shaped as [`option`] says.
fn builtin_fields(ix: &Index<'_>, key: usize) -> Found<()> {
   let width = ix.image.pointer_width;
   read_slice(ix, key + entry::DESCRIPTION * width, MAX_TEXT)
      .filter(|text| std::str::from_utf8(text).is_ok())
      .ok_or("no description")?;
   let options = key + entry::OPTIONS * width;
   let (Some(list), Some(len)) = (
      ix.image.read_usize(options),
      ix.image.read_usize(options + width),
   ) else {
      return Err("no options".to_owned());
   };
   if len > MAX_OPTIONS {
      return Err(format!("{len} options"));
   }
   for at in 0..len {
      let item = list + at * option::SIZE;
      let name = read_slice(ix, item + option::NAME, MAX_NAME).ok_or("an option has no name")?;
      let key = read_slice(ix, item + option::KEY, MAX_KEY).ok_or("an option has no key")?;
      let text =
         read_slice(ix, item + option::DESCRIPTION, MAX_TEXT).ok_or("an option has no text")?;
      let kind = ix.image.read_u32(item + option::TYPE);
      let flags = ix.image.read(item + option::REQUIRED, 2);
      let fits = name
         .iter()
         .all(|&byte| byte.is_ascii_lowercase() || byte == b'_')
         && key
            .iter()
            .all(|&byte| byte.is_ascii_uppercase() || byte == b'_')
         && std::str::from_utf8(text).is_ok()
         && kind.is_some_and(|kind| option::TYPES.contains(&kind))
         && flags.is_some_and(|flags| flags.iter().all(|&flag| flag <= 1));
      if !fits {
         return Err(format!(
            "option {:?} is not shaped as expected",
            String::from_utf8_lossy(name)
         ));
      }
   }
   Ok(())
}

/// A function a hook enters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Callee {
   pub func:    usize,
   /// Whether it takes its return slot in `x8`, as arm64 passes one, rather
   /// than as its first argument. Some of these functions write their result
   /// through a pointer argument even on arm64.
   pub slot_x8: bool,
}

impl Callee {
   fn of(ix: &Index<'_>, func: &Func<'_>) -> Self {
      Self {
         func:    func.start,
         slot_x8: slot_in_x8(ix, func),
      }
   }
}

/// The code that lists and matches the built-in commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuiltinCode {
   /// `collect(out, iter) -> Vec<Command>`, where `iter` starts with the
   /// table's start and end, which every listing of the built-ins collects.
   pub collect:      Callee,
   /// `convert(out, state, entry, intl, intl_vtable) -> Command`.
   pub convert:      Callee,
   /// `matcher(out, state, channel, text, len, intl, intl_vtable) ->
   /// Option<Matched>`: the built-in the composer's text (after its `/`)
   /// names, which the composer shows the options of.
   pub matcher:      Callee,
   /// `by_id(out, state, channel, id, len, intl, intl_vtable) ->
   /// Option<Command>`: the built-in a `-{kind}` id names, which picking one
   /// from the list looks up.
   pub by_id:        Callee,
   /// A `Command`'s size. `Matched` is the command, the section's `String`,
   /// a flag byte a word later, then the `&str` after the name.
   pub command_size: usize,
   /// Where a `Command` keeps its id's `String`.
   pub id_at:        usize,
}

/// The code that lists, matches and looks up built-ins.
///
/// The listing, `getBuiltInCommands`, loads the table's start and hands an
/// iterator over it to `collect` last; `convert` is the function in
/// `builtin_commands.rs` that `collect` calls, `matcher` the other code
/// loading the table that calls `convert`, which writes its result as
///
/// ```text
/// memcpy(out, command, size); out.section = ..; memcpy(out, .., size + 0x18)
/// out[size + 0x18] = 0; out[size + 0x20] = rest.ptr; out[size + 0x28] = rest.len
/// ```
///
/// and `by_id` the one other caller of `convert` that `collect` does not
/// call. The matcher's caller compares the id of the command it matched with
/// the one picked, its pointer the first word it loads from the match:
///
/// ```text
/// matcher(&match, ..); if match.tag != NONE && match.id.len == len && bcmp(match.id.ptr, ..)
/// ```
pub fn builtin_code(ix: &Index<'_>, table: &BuiltinTable) -> Found<BuiltinCode> {
   let listing = ix
      .literal(b"getBuiltInCommands")
      .and(&ix.loaders(table.table..table.table + 1))
      .one("getBuiltInCommands")?;
   let collect = ix.func(
      *listing
         .calls()
         .last()
         .ok_or("getBuiltInCommands calls nothing")?,
   )?;
   let source = ix.source("state-core/src/builtin_commands.rs");
   let collected = collect.calls();
   let convert = source
      .filter(|func| collected.contains(&func.start))
      .one("built-in command convert")?;
   let matcher = ix
      .loaders(table.table..table.table + 1)
      .filter(|func| func.start != listing.start && func.calls().contains(&convert.start))
      .one("built-in command matcher")?;
   let command_size = matched_layout(&matcher.flat_steps())?;
   let matcher = Callee::of(ix, &matcher);
   let id_at = id_field(ix, matcher, command_size)?;
   let by_id = ix
      .funcs(ix.call_sites(convert.start))
      .filter(|func| {
         ![collect.start, matcher.func].contains(&func.start) && !collected.contains(&func.start)
      })
      .one("built-in command by id")?;
   // What each detour forwards and `convert` is called with.
   for (func, most, what) in [
      (collect.start, 2, "collect"),
      (convert.start, 5, "convert"),
      (matcher.func, 7, "matcher"),
      (by_id.start, 7, "lookup by id"),
   ] {
      at_most(ix, func, most, what)?;
   }
   Ok(BuiltinCode {
      collect: Callee::of(ix, &collect),
      convert: Callee::of(ix, &convert),
      matcher,
      by_id: Callee::of(ix, &by_id),
      command_size,
      id_at,
   })
}

/// Where a command keeps its id's pointer, as the matcher's callers read it
/// back: past where the call's result sits, the nearest word loaded from it
/// before the next call, which the tag and the id's length come before and
/// after. A `String` is its capacity, pointer and length, so the id starts a
/// word earlier.
fn id_field(ix: &Index<'_>, matcher: Callee, command_size: usize) -> Found<usize> {
   let width = isize::try_from(ix.image.pointer_width).map_err(|err| err.to_string())?;
   let size = isize::try_from(command_size).map_err(|err| err.to_string())?;
   let slot = if matcher.slot_x8 {
      ix.isa.slot()
   } else {
      ix.isa.arg(0)
   }
   .ok_or("no return slot register")?;
   let mut found = Vec::new();
   for caller in ix.funcs(ix.call_sites(matcher.func)).iter() {
      let steps = caller.flat_steps();
      for (at, _) in steps
         .iter()
         .enumerate()
         .filter(|(_, step)| step.op == Op::Call(matcher.func))
      {
         let Some((base, out)) = steps[..at].iter().rev().find_map(|step| {
            match step.op {
               Op::Offset { reg, base, offset } if reg == slot => Some((base, offset)),
               _ => None,
            }
         }) else {
            continue;
         };
         let loaded = steps[at + 1..]
            .iter()
            .take_while(|step| !matches!(step.op, Op::Call(_)))
            .filter_map(|step| {
               match step.op {
                  Op::Load {
                     base: from, offset, ..
                  }
                  | Op::LoadPair {
                     base: from, offset, ..
                  } if from == base => Some(offset - out),
                  _ => None,
               }
            })
            .filter(|&field| field > width && field < size)
            .min();
         if let Some(field) = loaded {
            found.push(field - width);
         }
      }
   }
   found.sort_unstable();
   found.dedup();
   match found.as_slice() {
      [id] => usize::try_from(*id).map_err(|err| err.to_string()),
      ids => Err(format!("built-in command ids at {ids:x?}")),
   }
}

/// The command size whose `Matched` tail `steps` write: a zero byte at
/// `size + 0x18` and two words after it on the same base, with `size` and
/// `size + 0x18` both copy lengths.
fn matched_layout(steps: &[Step]) -> Found<usize> {
   const SECTION: isize = 0x18;
   let imms = steps
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::Imm { value, .. } => isize::try_from(value).ok(),
            _ => None,
         }
      })
      .collect::<std::collections::HashSet<_>>();
   let stored = |base: Reg, offset: isize, size: u8| {
      steps.iter().any(|step| {
         matches!(step.op, Op::Store { base: at, offset: to, size: width, .. }
            if at == base && to == offset && width == size)
      })
   };
   let sizes = steps
      .iter()
      .filter_map(|step| {
         let Op::Store {
            base,
            offset,
            size: 1,
            ..
         } = step.op
         else {
            return None;
         };
         (offset > SECTION
            && imms.contains(&offset)
            && imms.contains(&(offset - SECTION))
            && stored(base, offset + 8, 8)
            && stored(base, offset + 16, 8))
         .then(|| usize::try_from(offset - SECTION).ok())
         .flatten()
      })
      .collect::<std::collections::HashSet<_>>();
   match sizes.into_iter().collect::<Vec<_>>().as_slice() {
      [size] => Ok(*size),
      sizes => Err(format!("built-in match layouts: {sizes:x?}")),
   }
}

/// The composer's submit, `submit(out, client, channel, text, len, flag)`.
///
/// It reads the text to send through `expressions`'s compose and returns a
/// `Submit` saying what to do with it: send it, run a command, or drop it.
pub fn submit(ix: &Index<'_>) -> Found<Callee> {
   let compose = ix.source("expressions/src/compose.rs");
   let submit = ix
      .source("client/src/ops/submit.rs")
      .filter(|func| {
         func
            .calls()
            .iter()
            .any(|&callee| compose.iter().any(|compose| compose.start == callee))
      })
      .one("composer submit")?;
   at_most(ix, submit.start, 6, "composer submit")?;
   Ok(Callee::of(ix, &submit))
}

/// Whether `func` reads `x8`, arm64's return slot register, before writing
/// it. Elsewhere the slot is the first argument.
fn slot_in_x8(ix: &Index<'_>, func: &Func<'_>) -> bool {
   const X8: Reg = 8;
   if ix.isa != Isa::Aarch64 {
      return false;
   }
   for step in func.flat_steps() {
      let reads = match step.op {
         Op::Move { src, .. } => src == X8,
         Op::Store { value, base, .. } => base == X8 || matches!(value, Value::Reg(X8)),
         Op::StorePair { values, base, .. } => base == X8 || values.contains(&X8),
         Op::Load { base, .. } | Op::Offset { base, .. } => base == X8,
         _ => false,
      };
      if reads {
         return true;
      }
      if step.writes & (1 << X8) != 0 {
         return false;
      }
   }
   false
}

/// The slot of `key`'s `&str` in the entry whose name is `name`, and how far
/// the name's `&str` sits from it.
fn builtin_entry(ix: &Index<'_>, name: &[u8], key: &[u8]) -> Option<(usize, isize)> {
   let width = ix.image.pointer_width;
   let found = ix
      .image
      .find_data(key)
      .into_iter()
      .flat_map(|at| ix.image.pointers_to(at))
      .filter(|&slot| ix.image.read_usize(slot + width) == Some(key.len()))
      .filter_map(|slot| {
         let reach = isize::try_from(NAME_REACH).ok()?;
         (-reach..=reach)
            .step_by(width)
            .filter(|&offset| offset != 0)
            .find(|&offset| {
               slot
                  .checked_add_signed(offset)
                  .and_then(|at| read_slice(ix, at, MAX_NAME))
                  == Some(name)
            })
            .map(|offset| (slot, offset))
      })
      .collect::<Vec<_>>();
   match found.as_slice() {
      [one] => Some(*one),
      _ => None,
   }
}

/// The command name of the entry whose key's `&str` is at `key`, if it has a
/// command name and an intl key.
fn builtin_name(ix: &Index<'_>, key: usize, name_at: isize) -> Option<String> {
   let is_key = |text: &[u8]| {
      text
         .iter()
         .all(|&byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
   };
   read_slice(ix, key, MAX_KEY).filter(|text| is_key(text))?;
   let name = read_slice(ix, key.checked_add_signed(name_at)?, MAX_NAME)?;
   let is_name = name.iter().all(|&byte| {
      byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
   });
   is_name.then(|| String::from_utf8_lossy(name).into_owned())
}

/// The bytes of the `&str` at `slot`, at most `max` long and never empty.
fn read_slice<'a>(ix: &'a Index<'_>, slot: usize, max: usize) -> Option<&'a [u8]> {
   let width = ix.image.pointer_width;
   let len = ix.image.read_usize(slot + width)?;
   if len == 0 || len > max {
      return None;
   }
   ix.image.read(ix.image.read_usize(slot)?, len)
}

fn dedup(mut found: Vec<usize>) -> Vec<usize> {
   found.sort_unstable();
   found.dedup();
   found
}

/// The vtables whose `poll` is `poll`.
fn future_vtables(ix: &Index<'_>, poll: usize) -> Vec<usize> {
   ix.image
      .pointers_to(poll)
      .into_iter()
      .filter_map(|slot| slot.checked_sub(POLL))
      .filter(|&vtable| {
         ix.image
            .read_usize(vtable + ALIGN)
            .is_some_and(|align| align.is_power_of_two() && align <= 64)
      })
      .collect()
}

/// The command table entries named `name`: `{name, len, fn}` rows.
fn entries(ix: &Index<'_>, name: &[u8]) -> Vec<usize> {
   ix.image
      .find_data(name)
      .into_iter()
      .flat_map(|at| ix.image.pointers_to(at))
      .filter(|&row| ix.image.read_usize(row + 8) == Some(name.len()))
      .filter_map(|row| ix.image.read_usize(row + 16))
      .filter(|&entry| ix.function(entry).is_some_and(|func| func.start == entry))
      .collect()
}

/// The store function `entry`'s future calls with the client.
fn store_call(ix: &Index<'_>, entry: usize) -> Option<usize> {
   let entry = ix.function(entry)?;
   let steps = entry.flat_steps();
   // The args are copied in first and the client stored right after them.
   let length = copy_length(ix)?;
   let args = steps.iter().find_map(|step| {
      match step.op {
         Op::Imm { reg, value } if reg == length => isize::try_from(value).ok(),
         _ => None,
      }
   })?;
   let stores_client = steps.iter().any(|step| {
      let Op::Store {
         base,
         offset,
         size: 8,
         ..
      } = step.op
      else {
         return false;
      };
      offset == args
         || steps.iter().any(|copy| {
            matches!(copy.op, Op::Offset { base: from, offset: start, .. }
               if from == base && start + args == offset)
         })
   });
   if !stores_client {
      return None;
   }
   let vtable = steps.iter().rev().find_map(|step| {
      match step.op {
         Op::Addr { target, .. } => Some(target),
         _ => None,
      }
   })?;
   let poll = ix.function(ix.image.read_usize(vtable + POLL)?)?;
   client_call(ix, &poll, args)
}

/// The rep-movsb count on x86-64, `memcpy`'s length on arm64.
const fn copy_length(ix: &Index<'_>) -> Option<Reg> {
   const RCX: Reg = 1;
   match ix.isa {
      Isa::X86_64 { .. } => Some(RCX),
      isa => isa.arg(2),
   }
}

/// The first call passing the word loaded from `+client` of some base as its
/// first argument, or as its second past a return slot.
///
/// Steps walk in address order, so a branch's target may sit past code the
/// branch skips; what a register may hold at each branch is merged back in at
/// its target.
fn client_call(ix: &Index<'_>, poll: &Func<'_>, client: isize) -> Option<usize> {
   let (first, second) = (ix.isa.arg(0)?, ix.isa.slot_arg(0)?);
   let mut holds = [false; 32];
   let mut at_target: HashMap<usize, [bool; 32]> = HashMap::new();
   for step in &poll.flat_steps() {
      if let Some(taken) = at_target.get(&step.at) {
         for (held, taken) in holds.iter_mut().zip(taken) {
            *held |= taken;
         }
      }
      match step.op {
         Op::Call(callee) if holds[usize::from(first)] || holds[usize::from(second)] => {
            return Some(callee);
         },
         Op::Call(_) => {
            for (reg, held) in holds.iter_mut().enumerate() {
               if ix.isa.caller_saved() & (1 << reg) != 0 {
                  *held = false;
               }
            }
         },
         Op::Branch(target) => {
            let taken = at_target.entry(target).or_insert([false; 32]);
            for (taken, held) in taken.iter_mut().zip(holds) {
               *taken |= held;
            }
         },
         Op::Load {
            reg,
            offset,
            size: 8,
            ..
         } => holds[usize::from(reg)] = offset == client,
         Op::Move { dst, src } => holds[usize::from(dst)] = holds[usize::from(src)],
         _ => {
            for (reg, held) in holds.iter_mut().enumerate() {
               if step.writes & (1 << reg) != 0 {
                  *held = false;
               }
            }
         },
      }
   }
   None
}
/// `Client::new`'s future poll, the one function naming the tokio runtime
/// `Client::new` insists on.
///
/// It is `poll(self, cx) -> Poll<Result<Client, E>>` with Rust's ABI: the
/// variant (0 `Ok`, 1 `Err`, 2 pending) and the client's `Arc` or the
/// error in two registers.
pub fn client_new(ix: &Index<'_>) -> Found<usize> {
   ix.literal(b"Client::new must run on a tokio runtime")
      .one("Client::new")
      .map(|func| func.start)
}

/// What runs a built-in the composer submits, and the parts of the UI's
/// runner a hook needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuiltinRun {
   /// `execute(out, client, state, name, name_len, matched, options) ->
   /// Result`: the built-in's behaviour, chosen by its name. It takes the
   /// parsed options (a `Vec` of name and value pairs) and drops them.
   pub execute:     Callee,
   /// `runner(ui, client, text, len, draft, cx)`: the UI's run of a submitted
   /// built-in, which resolves it, runs it through `execute` and acts on
   /// the result.
   pub runner:      Callee,
   /// `clear(ui, draft, cx)`: the draft clear `runner` calls before acting on
   /// any result but the pickers' and an error.
   pub clear:       usize,
   /// The size of `execute`'s result: a `u64` tag, then the variant's words.
   /// Tag 0 sends a `String` (from the second word) as the user's message,
   /// `u64::MAX` is an error `String` the runner shows.
   pub result_size: usize,
   /// Set from 2.0.101209, where the result is a `Result` around the action:
   /// the first word holds this for `Ok`, and the action (the tag and words
   /// above) follows a word later. Errors are other first words.
   pub ok_tag:      Option<u64>,
}

/// The first word of an `Ok` result on builds that wrap the action, one of
/// the values no error's first word takes.
#[cfg(desktop_locators)]
pub const OK_TAG: u64 = u64::MAX - 1;
/// What the draft clear takes.
#[cfg(desktop_locators)]
const CLEAR_ARITY: usize = 3;

/// [`crate::locate::stack_arity`] over only the code a branch seen so far
/// reaches or the code before falls into. The walk carries the state after a
/// return into the code laid out past it, where an epilogue has already
/// popped the frame, so its reads of the frame there look like arguments.
/// What only such code reaches (unwinding pads past the return) is skipped,
/// which misses no read of the code a call runs through.
fn reached_arity(ix: &Index<'_>, func: &Func<'_>) -> Option<usize> {
   let mut highest = None::<usize>;
   let mut targets = std::collections::HashSet::new();
   let mut stale = false;
   let mut ended = false;
   crate::index::flow::walk(
      ix.isa,
      &crate::locate::framed_steps(func),
      |_, step, vals| {
         if targets.contains(&step.at) {
            stale = false;
         } else if ended {
            stale = true;
         }
         ended = matches!(step.op, Op::Ret | Op::Jump(_));
         match step.op {
            // A branch from code already past the frame passes the same doubt
            // on.
            Op::Branch(target) | Op::Jump(target) if !stale => {
               targets.insert(target);
            },
            Op::Load { base, offset, .. } if !stale => {
               if let crate::index::flow::Val::Stack(at) = vals[usize::from(base)] {
                  highest = highest.max(crate::locate::stack_arg(ix, at + offset));
               }
            },
            _ => {},
         }
      },
   );
   highest.map(|arg| arg + 1)
}

/// Fails when `func` reads more arguments than `most`, the words a detour
/// forwards or a call passes: a detour forwarding fewer hands Discord stack
/// garbage. Only stack reads show, so a function taking all its arguments in
/// registers passes.
fn at_most(ix: &Index<'_>, func: usize, most: usize, what: &str) -> Found<()> {
   let func = ix.func(func)?;
   match reached_arity(ix, &func) {
      Some(arity) if arity > most => {
         Err(format!(
            "the built-in command {what} at {:#x} takes {arity} arguments, not {most}",
            func.start
         ))
      },
      _ => Ok(()),
   }
}

/// Option names only the executor reads, `/ban`'s and `/nick`'s, to the
/// built-ins' parsed options. 2.0.101209 dropped its "message: required" check,
/// and Mach-O pools put other strings' loads within reach of `new_nick`, so
/// the executor is the one function loading both.
#[cfg(desktop_locators)]
const OPTION_NAMES: [&[u8]; 2] = [b"delete_messages", b"new_nick"];
/// The executor is a large function; the option readers that also name
/// options are a few hundred bytes long.
#[cfg(desktop_locators)]
const EXECUTE_MIN: usize = 1500;
/// `execute`'s seven integer words, the return slot included.
#[cfg(desktop_locators)]
const EXECUTE_ARITY: usize = 7;
/// The most words the runner takes: the message box, the client, the text's
/// two, the draft and the window context.
#[cfg(desktop_locators)]
const RUNNER_ARITY: usize = 6;
/// The most words `browse` takes, the return slot included.
#[cfg(desktop_locators)]
const LIST_ARITY: usize = 7;
/// Tags the runner reads back: 1 leaves the channel, 9 opens the scheduler,
/// and `tag & !1 == 10` are the pickers the composer opened already.
#[cfg(desktop_locators)]
const LEAVE: u64 = 1;
#[cfg(desktop_locators)]
const SCHEDULE: u64 = 9;
#[cfg(desktop_locators)]
const PICKERS: u64 = 10;

/// The executor loads [`OPTION_NAMES`] and is called once, by the resolver that
/// looks the submitted text up through the matcher. Its every result ends in
/// one shared store of the whole enum:
///
/// ```text
/// out[0] = tag; out[8] = a; out[0x10] = b; .. out[0x30] = f
/// ```
///
/// and an error stores `u64::MAX` as the tag. The runner is the resolver's
/// caller that, past the call, clears the draft and then compares the tag
/// with 1 and 9:
///
/// ```text
/// r = resolve(..); if r.tag & !1 == 10 { .. } ..; clear(ui, draft, cx); if r.tag == 1 { .. } else if r.tag == 9 { .. }
/// ```
#[cfg(desktop_locators)]
pub fn builtin_run(ix: &Index<'_>, code: &BuiltinCode) -> Found<BuiltinRun> {
   let matcher = code.matcher.func;
   let looks_up = |resolver: &Func<'_>| {
      resolver.calls().iter().any(|&callee| {
         ix.function(callee)
            .is_some_and(|callee| callee.calls().contains(&matcher))
      })
   };
   let [first, second] = OPTION_NAMES.map(|name| ix.literal(name));
   let execute = first
      .and(&second)
      .filter(|func| func.size() >= EXECUTE_MIN)
      .filter(|func| {
         let callers = func.callers();
         callers.iter().count() == 1 && callers.iter().all(&looks_up)
      })
      .one("built-in command executor")?;
   if ix.isa != Isa::Aarch64 && crate::locate::stack_arity(ix, &execute) != Some(EXECUTE_ARITY) {
      return Err("the built-in command executor's arguments changed".into());
   }
   let resolver = execute.callers().one("built-in command resolver")?;
   let execute = Callee::of(ix, &execute);
   let (result_size, wrapped) = result_layout(ix, execute)?;
   let mut runners = Vec::new();
   for caller in ix.funcs(ix.call_sites(resolver.start)).iter() {
      if let Some(clear) = clears(&caller.flat_steps(), resolver.start) {
         runners.push((Callee::of(ix, caller), clear));
      }
   }
   let [(runner, clear)] = runners.as_slice() else {
      return Err(format!("built-in command runners: {runners:x?}"));
   };
   // The executor's stores and the resolver's must agree on the shape, or a
   // result written for one would be read as the other.
   let action_at = resolver_action_at(ix, &resolver)?;
   if action_at != if wrapped { 8 } else { 0 } {
      return Err(format!(
         "the built-in command executor wraps its result: {wrapped}, the resolver's actions are \
          at {action_at:#x}"
      ));
   }
   // A runner hook forwards six words.
   if let Some(runner) = ix.function(runner.func)
      && ix.isa != Isa::Aarch64
      && let Some(arity) = crate::locate::stack_arity(ix, &runner)
      && arity > RUNNER_ARITY
   {
      return Err(format!(
         "the built-in command runner takes {arity} arguments"
      ));
   }
   at_most(ix, *clear, CLEAR_ARITY, "draft clear")?;
   Ok(BuiltinRun {
      execute,
      runner: *runner,
      clear: *clear,
      result_size,
      ok_tag: wrapped.then_some(OK_TAG),
   })
}

/// The draft clear a runner calls after `resolver`: the last call before it
/// compares the tag with [`LEAVE`] and then [`SCHEDULE`], once it has
/// compared it with [`PICKERS`].
#[cfg(desktop_locators)]
fn clears(steps: &[Step], resolver: usize) -> Option<usize> {
   const NEAR: usize = 6;
   let after = steps
      .iter()
      .position(|step| step.op == Op::Call(resolver))?;
   let steps = &steps[after..];
   let compares = |at: usize, value: u64| {
      steps[at..]
         .iter()
         .take(NEAR)
         .position(|step| matches!(step.op, Op::Cmp { value: seen, .. } if seen == value))
   };
   let pickers = steps
      .iter()
      .position(|step| matches!(step.op, Op::Cmp { value: PICKERS, .. }))?;
   let found = steps
      .iter()
      .enumerate()
      .skip(pickers)
      .filter_map(|(at, step)| {
         let Op::Call(clear) = step.op else {
            return None;
         };
         let leave = at + 1 + compares(at + 1, LEAVE)?;
         compares(leave + 1, SCHEDULE)?;
         Some(clear)
      })
      .collect::<Vec<_>>();
   match found.as_slice() {
      [clear] => Some(*clear),
      _ => None,
   }
}

/// The size of the executor's result, and the first word of an `Ok` when the
/// result wraps the action in a `Result`: the most consecutive words from 0
/// that one stretch without calls or branches stores through the return
/// slot, and whether one stores [`OK_TAG`] as the first word. An error stores
/// `u64::MAX` as the first word, which a result of fewer than five words (a
/// tag, a `String` and a flag) could not be read as.
#[cfg(desktop_locators)]
fn result_layout(ix: &Index<'_>, execute: Callee) -> Found<(usize, bool)> {
   const WORD: isize = 8;
   const LEAST: usize = 5;
   let func = ix.func(execute.func)?;
   let slot = if execute.slot_x8 {
      ix.isa.slot()
   } else {
      ix.isa.arg(0)
   }
   .ok_or("no return slot register")?;
   let steps = func.flat_steps();
   let outs = moved_from(&steps, slot);
   let firsts = stored_words(ix, &steps)
      .into_iter()
      .filter(|&(_, base, offset, _)| offset == 0 && outs.contains(&base))
      .map(|(_, _, _, value)| value)
      .collect::<std::collections::HashSet<_>>();
   let (errs, wrapped) = (firsts.contains(&u64::MAX), firsts.contains(&OK_TAG));
   let mut most = 0;
   let mut stretch: HashMap<Reg, std::collections::BTreeSet<isize>> = HashMap::new();
   for step in &steps {
      let words = match step.op {
         Op::Call(_) | Op::Jump(_) | Op::Branch(_) | Op::Ret => {
            stretch.clear();
            continue;
         },
         Op::Store {
            base,
            offset,
            size: 8,
            ..
         } if outs.contains(&base) => vec![(base, offset)],
         Op::StorePair {
            base,
            offset,
            size: 8,
            ..
         } if outs.contains(&base) => vec![(base, offset), (base, offset + WORD)],
         _ => continue,
      };
      for (base, offset) in words {
         let stored = stretch.entry(base).or_default();
         stored.insert(offset);
         let run = (0..stored.len())
            .take_while(|&word| {
               isize::try_from(word).is_ok_and(|word| stored.contains(&(word * WORD)))
            })
            .count();
         most = most.max(run);
      }
   }
   // A wrapped action keeps its own tag, `String` and flag past the `Ok`.
   let least = LEAST + usize::from(wrapped);
   if !errs || most < least {
      return Err(format!(
         "built-in command results: {most} words, an error tag {errs}, wrapped {wrapped}"
      ));
   }
   Ok((most * 8, wrapped))
}

/// Where the resolver puts the action in its result, which is the
/// executor's: the offset it stores the pickers' tags ([`PICKERS`] and the
/// next) at for the built-ins it answers itself, 0 for a bare action and a
/// word for one wrapped in an `Ok` (stored beside it). Other constants of
/// those values go elsewhere.
#[cfg(desktop_locators)]
fn resolver_action_at(ix: &Index<'_>, resolver: &Func<'_>) -> Found<isize> {
   const NEAR: usize = 3;
   let callee = Callee::of(ix, resolver);
   let slot = if callee.slot_x8 {
      ix.isa.slot()
   } else {
      ix.isa.arg(0)
   }
   .ok_or("no return slot register")?;
   let steps = resolver.flat_steps();
   let outs = moved_from(&steps, slot);
   let stored = stored_words(ix, &steps)
      .into_iter()
      .filter(|&(_, base, ..)| outs.contains(&base))
      .collect::<Vec<_>>();
   // A wrapped picker is stored beside its `Ok`, a bare one at the start.
   let wrapped = |step: usize| {
      stored
         .iter()
         .any(|&(at, _, offset, value)| offset == 0 && value == OK_TAG && at.abs_diff(step) <= NEAR)
   };
   let mut at = stored
      .iter()
      .filter(|&&(step, _, offset, value)| {
         (value | 1) == PICKERS + 1 && (offset == 0 || offset == 8 && wrapped(step))
      })
      .map(|&(_, _, offset, _)| offset)
      .collect::<Vec<_>>();
   at.sort_unstable();
   at.dedup();
   match at[..] {
      [offset] => Ok(offset),
      _ => {
         Err(format!(
            "the built-in command resolver stores pickers at {at:x?}"
         ))
      },
   }
}

/// `slot` and every register `steps` copy it to.
#[cfg(desktop_locators)]
fn moved_from(steps: &[Step], slot: Reg) -> std::collections::HashSet<Reg> {
   let mut outs = std::collections::HashSet::from([slot]);
   for step in steps {
      if let Op::Move { dst, src } = step.op
         && outs.contains(&src)
      {
         outs.insert(dst);
      }
   }
   outs
}

/// What tells a parsed command is a built-in, and the other code that
/// resolves a submitted draft through the executor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuiltinLookup {
   /// `name(command) -> Option<&'static str>`: the name of the table entry
   /// whose name the parsed command's matches, `None` (a null pointer) for an
   /// app's command or a name it doesn't know. Rust's own ABI returns the
   /// `&str` in the first two return registers, on Win64 as well. The
   /// resolver, the composer's compose and its analytics all ask it before
   /// resolving, so the executor sees a command only once this names it.
   pub name:      usize,
   /// `analytics(ui, flag, channel, text, len)`: the composer's analytics
   /// after a submit, which parse and resolve the draft again and so run the
   /// executor a second time for any built-in that sends a message.
   pub analytics: usize,
}

/// The most words `analytics` takes.
#[cfg(desktop_locators)]
const ANALYTICS_ARITY: usize = 5;

/// The name lookup is a leaf the resolver calls that loads the addresses of
/// several table entries, returning the name an entry holds:
///
/// ```text
/// if command[0x180] != 1 { return None } // 1 on every built-in
/// match command.name { "me" => ME.name, "nick" => NICK.name, .. _ => None }
/// ```
///
/// The resolver and the composer's compose and analytics each call it and
/// then the resolver. Compose is the one the submit calls.
#[cfg(desktop_locators)]
pub fn builtin_lookup(
   ix: &Index<'_>,
   table: &BuiltinTable,
   run: &BuiltinRun,
   submit: Callee,
) -> Found<BuiltinLookup> {
   // Every built-in name the lookup knows returns its own entry.
   const LEAST_ENTRIES: usize = 3;
   const MOST_SIZE: usize = 2048;
   let resolver = ix
      .func(run.execute.func)?
      .callers()
      .one("built-in command resolver")?;
   let end = table.table + table.count * table.stride;
   let entries = |func: &Func<'_>| {
      let mut found = func
         .loads()
         .into_iter()
         .filter(|&at| {
            (table.table..end).contains(&at) && (at - table.table).is_multiple_of(table.stride)
         })
         .collect::<Vec<_>>();
      found.sort_unstable();
      found.dedup();
      found.len()
   };
   let name = ix
      .funcs(resolver.calls())
      .filter(|func| {
         func.size() <= MOST_SIZE && func.calls().is_empty() && entries(func) >= LEAST_ENTRIES
      })
      .one("built-in command name lookup")?;
   at_most(ix, name.start, 1, "name lookup")?;
   let composes = ix.func(submit.func)?.calls();
   let resolvers = resolver.callers();
   let analytics = name
      .callers()
      .and(&resolvers)
      .filter(|func| !composes.contains(&func.start))
      .one("built-in command analytics")?;
   if let Some(arity) = crate::locate::stack_arity(ix, &analytics)
      && arity > ANALYTICS_ARITY
   {
      return Err(format!(
         "the built-in command analytics take {arity} arguments"
      ));
   }
   Ok(BuiltinLookup {
      name:      name.start,
      analytics: analytics.start,
   })
}

/// The tracker the composer's analytics sends `application_command_used`
/// through for a submitted built-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuiltinAnalytics {
   /// `used(ui, flag: u8, command: &Command, location: *const u8,
   /// location_len, extra: Option<&u32>)`, returning nothing. It only borrows
   /// what it takes (the analytics drop the command after it), so a detour
   /// may return without calling it.
   pub used: Callee,
   /// How many words `used` takes: all in registers on System V and arm64,
   /// the last two on the stack past the home space on Win64.
   pub args: usize,
}

/// The location the analytics name a submitted command with.
#[cfg(desktop_locators)]
const SLASH_UI: &[u8] = b"slash_ui";
/// The event `used` sends, a couple of calls down.
#[cfg(desktop_locators)]
const COMMAND_USED: &[u8] = b"application_command_used";
/// What `used` takes.
#[cfg(desktop_locators)]
const USED_ARITY: usize = 6;

/// The analytics resolve a submitted built-in again and hand it to the one
/// function they pass `"slash_ui"`, which builds the event and sends it
/// through a wrapper to the function naming it:
///
/// ```text
/// analytics: if name(&command).is_some() { ..; used(ui, flag, &command, "slash_ui", 8, None) }
/// used -> track -> emit("application_command_used", ..)
/// ```
#[cfg(desktop_locators)]
pub fn builtin_analytics(ix: &Index<'_>, lookup: &BuiltinLookup) -> Found<BuiltinAnalytics> {
   // The tracker builds the whole event, a little over 1 KB.
   const TRACKER: usize = 0x1000;
   let locations = ix
      .text(SLASH_UI)
      .into_iter()
      .collect::<std::collections::HashSet<_>>();
   let steps = ix.func(lookup.analytics)?.flat_steps();
   let mut sites = steps
      .iter()
      .enumerate()
      .filter(|(_, step)| matches!(step.op, Op::Addr { target, .. } if locations.contains(&target)))
      .filter_map(|(at, _)| {
         steps[at..].iter().enumerate().find_map(|(after, step)| {
            match step.op {
               Op::Call(callee) => Some((callee, at + after)),
               _ => None,
            }
         })
      })
      .collect::<Vec<_>>();
   sites.sort_unstable();
   sites.dedup_by_key(|&mut (callee, _)| callee);
   let [(used, call)] = sites[..] else {
      return Err(format!(
         "the built-in command analytics pass {SLASH_UI:?} to {} functions",
         sites.len()
      ));
   };
   let names = ix
      .text(COMMAND_USED)
      .into_iter()
      .collect::<std::collections::HashSet<_>>();
   if !reaches(ix, used, TRACKER, |func| {
      func.loads().iter().any(|at| names.contains(at))
   }) {
      return Err(format!("{used:#x} sends no application_command_used"));
   }
   let func = ix.func(used)?;
   let passed = call_arity(ix, &steps[..call]);
   let read = crate::locate::stack_arity(ix, &func).unwrap_or(passed);
   if passed != USED_ARITY || read > USED_ARITY {
      return Err(format!(
         "{used:#x} is passed {passed} arguments and reads {read}"
      ));
   }
   Ok(BuiltinAnalytics {
      used: Callee::of(ix, &func),
      args: passed,
   })
}

/// How many arguments the call ending `before` passes: the highest argument
/// register it sets since the previous call, or on Win64 the run of stack
/// slots past the home space it stores to.
#[cfg(desktop_locators)]
fn call_arity(ix: &Index<'_>, before: &[Step]) -> usize {
   const HOME: isize = 0x20;
   let start = before
      .iter()
      .rposition(|step| matches!(step.op, Op::Call(_)))
      .map_or(0, |at| at + 1);
   let window = &before[start..];
   let registers = (0..8)
      .map_while(|n| ix.isa.arg(n).map(|reg| (n, reg)))
      .filter(|&(_, reg)| window.iter().any(|step| step.writes & 1 << reg != 0))
      .map(|(n, _)| n + 1)
      .max()
      .unwrap_or(0);
   if ix.isa != (Isa::X86_64 { win64: true }) {
      return registers;
   }
   let slots = window
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::Store { base, offset, .. } if base == ix.isa.sp() => Some(offset),
            _ => None,
         }
      })
      .collect::<std::collections::HashSet<_>>();
   let stacked = (0..USED_ARITY)
      .map_while(|slot| isize::try_from(slot).ok())
      .take_while(|&slot| slots.contains(&(HOME + slot * 8)))
      .count();
   if stacked == 0 {
      registers
   } else {
      registers.max(4) + stacked
   }
}

/// Where the `/` list puts the built-ins, and how its items and sections
/// hold them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuiltinSections {
   /// `browse(out, ..) -> Vec<Section>`: the list under a bare `/`, one
   /// section per app, Discord's built-ins last.
   pub browse:       Callee,
   /// `typed(env) -> Rc<[Item]>`: the closure that lists the built-ins
   /// matching what follows a typed `/`, taking its environment and returning
   /// the `Rc`'s pointer and length in Rust's two return registers. An item
   /// is a command, the label's `String` that shows on its right, then a
   /// flag; the `Rc` keeps its two counts before the items.
   pub typed:        usize,
   pub item_size:    usize,
   pub section_size: usize,
   /// The built-in section's tag, the first word of a section.
   pub builtin_tag:  u64,
   /// An app's section's tag. Sections of this kind are told apart by the
   /// app id after the tag, where the built-in section has one key.
   pub app_tag:      u64,
   pub app_id_at:    usize,
   /// Where a section keeps its name's `String`.
   pub name_at:      usize,
   /// Where a section keeps its `Vec` of commands.
   pub commands_at:  usize,
}

/// Every built-in is labelled by this intl key, which a `&str` in data names.
#[cfg(desktop_locators)]
const SECTION_KEY: &[u8] = b"COMMAND_SECTION_BUILT_IN_NAME";

/// The function that groups the commands of the bare `/` list in sections.
///
/// The built-in label's `&str` is loaded by the matcher and by `browse`
/// (twice, calling the listing twice). `browse` formats the label and builds
/// its section right after, the tag first:
///
/// ```text
/// name = intl(.., KEY); section = { tag: 2, .., name @ +0x10, commands @ +0x28, .. }
/// sections.push(section)   // imul n, size
/// ```
///
/// It files each app's commands under the section whose tag is the app tag
/// and whose id is the command's app, comparing the tag in place.
#[cfg(desktop_locators)]
pub fn builtin_sections(
   ix: &Index<'_>,
   table: &BuiltinTable,
   code: &BuiltinCode,
) -> Found<BuiltinSections> {
   const STRING: usize = 0x18;
   let listing = ix
      .literal(b"getBuiltInCommands")
      .and(&ix.loaders(table.table..table.table + 1))
      .one("getBuiltInCommands")?;
   let key = ix
      .text(SECTION_KEY)
      .into_iter()
      .flat_map(|at| ix.strs_over(at).filter(move |slot| slot.ptr == at))
      .filter(|slot| slot.len == SECTION_KEY.len())
      .map(|slot| slot.slot)
      .filter(|&slot| {
         ix.loaders(slot..slot + 1)
            .iter()
            .any(|func| func.start == code.matcher.func)
      })
      .collect::<Vec<_>>();
   let [key] = key.as_slice() else {
      return Err(format!("built-in section labels: {key:x?}"));
   };
   let users = || {
      ix.loaders(*key..*key + 1)
         .filter(|func| func.start != code.matcher.func)
   };
   let counted = |func: &Func<'_>| {
      let steps = func.flat_steps();
      let loads = steps
         .iter()
         .filter(|step| matches!(step.op, Op::Addr { target, .. } if target == *key))
         .count();
      let listed = steps
         .iter()
         .filter(|step| step.op == Op::Call(listing.start))
         .count();
      (loads, listed)
   };
   let browse = users()
      .filter(|func| counted(func) == (2, 2))
      .one("built-in command browse")?;
   let (builtin_tag, section_size) = browse_section(ix, &browse, *key)?;
   let app_tag = app_tag(&browse, builtin_tag)?;
   let item_size = code.command_size + 0x20;
   let loads_key = |func: &Func<'_>| {
      func
         .flat_steps()
         .iter()
         .any(|step| matches!(step.op, Op::Addr { target, .. } if target == *key))
   };
   // The typed list's labelling closure: called once by a query that formats
   // the label for it, it calls the listing and lays the items out itself.
   let typed = listing
      .callers()
      .filter(|func| !loads_key(func))
      .filter(|func| {
         let callers = func.callers();
         let mut queries = callers.iter().collect::<Vec<_>>();
         queries.dedup_by_key(|query| query.start);
         let [query] = queries[..] else {
            return false;
         };
         query.start != code.matcher.func && query.start != browse.start && loads_key(query)
      })
      .filter(|func| constants(ix, func).contains(&(item_size as u64)))
      .one("built-in typed list")?;
   // Its hook forwards seven words.
   if ix.isa != Isa::Aarch64
      && crate::locate::stack_arity(ix, &browse).is_some_and(|arity| arity > LIST_ARITY)
   {
      return Err("the built-in command list's arguments changed".into());
   }
   at_most(ix, typed.start, 1, "typed list")?;
   Ok(BuiltinSections {
      browse: Callee::of(ix, &browse),
      typed: typed.start,
      item_size,
      section_size,
      builtin_tag,
      app_tag,
      app_id_at: 8,
      name_at: 0x10,
      commands_at: 0x10 + STRING,
   })
}

/// The one tag other than the built-in one that `browse` compares a section's
/// first word with, in place or once loaded.
#[cfg(desktop_locators)]
fn app_tag(browse: &Func<'_>, builtin_tag: u64) -> Found<u64> {
   const MOST_TAG: u64 = 8;
   let steps = browse.flat_steps();
   let mut tags = std::collections::BTreeSet::new();
   for (at, step) in steps.iter().enumerate() {
      match step.op {
         Op::CmpMem {
            size: 4 | 8, value, ..
         } => {
            tags.insert(value);
         },
         Op::Load {
            reg, size: 4 | 8, ..
         } => {
            let compared = steps[at + 1..].iter().take(2).find_map(|next| {
               match next.op {
                  Op::Cmp { reg: cmp, value } if cmp == reg => Some(value),
                  _ => None,
               }
            });
            tags.extend(compared);
         },
         _ => {},
      }
   }
   let tags = tags
      .into_iter()
      .filter(|&tag| tag > 0 && tag < MOST_TAG && tag != builtin_tag)
      .collect::<Vec<_>>();
   match tags.as_slice() {
      [tag] => Ok(*tag),
      _ => Err(format!("app section tags {tags:?}")),
   }
}

/// The built-in section's tag and the sections' size: past `browse`'s last
/// load of the label key, the first small constant it stores (the tag), and
/// the first multiplier after it, which indexes the sections it pushes onto.
#[cfg(desktop_locators)]
fn browse_section(ix: &Index<'_>, browse: &Func<'_>, key: usize) -> Found<(u64, usize)> {
   const MOST_TAG: u64 = 8;
   let steps = browse.flat_steps();
   let last = steps
      .iter()
      .rposition(|step| matches!(step.op, Op::Addr { target, .. } if target == key))
      .ok_or("browse loads no label")?;
   let stored = stored_imms(&steps[last..]);
   let (at, tag) = stored
      .into_iter()
      .find(|&(_, tag)| tag > 0 && tag < MOST_TAG)
      .ok_or("browse stores no built-in section tag")?;
   let size = steps[last + at..]
      .iter()
      .find_map(|step| stride(ix, step).filter(|&size| size >= 0x40))
      .ok_or("browse pushes no built-in section")?;
   Ok((tag, usize::try_from(size).map_err(|err| err.to_string())?))
}

/// The constants `steps` store as words, with where each store sits: an
/// immediate stored directly, or one moved into the register stored, as
/// arm64 stores no immediates.
#[cfg(desktop_locators)]
fn stored_imms(steps: &[Step]) -> Vec<(usize, u64)> {
   let mut held = [None::<u64>; 32];
   let mut found = Vec::new();
   for (at, step) in steps.iter().enumerate() {
      match step.op {
         Op::Store {
            value: Value::Imm(value),
            size: 8,
            ..
         } => found.push((at, value)),
         Op::Store {
            value: Value::Reg(reg),
            size: 8,
            ..
         } => {
            if let Some(value) = held.get(usize::from(reg)).copied().flatten() {
               found.push((at, value));
            }
         },
         Op::Imm { reg, value } => {
            if let Some(slot) = held.get_mut(usize::from(reg)) {
               *slot = Some(value);
            }
            continue;
         },
         _ => {},
      }
      for (reg, slot) in held.iter_mut().enumerate() {
         if step.writes & (1 << reg) != 0 {
            *slot = None;
         }
      }
   }
   found
}

/// The constants `steps` store as words, through stores and pair stores, as
/// `(step, base, offset, value)`: an immediate stored directly, or one moved
/// into a register stored. On arm64 a pair of constant words can also come
/// from a 16-byte literal, `ldr q, [page, #imm]` then `str q, [base, #imm]`.
#[cfg(desktop_locators)]
fn stored_words(ix: &Index<'_>, steps: &[Step]) -> Vec<(usize, Reg, isize, u64)> {
   const WORD: isize = 8;
   let mut held = [None::<u64>; 32];
   let mut pages = [None::<usize>; 32];
   let mut vectors = [None::<[u64; 2]>; 32];
   let mut found = Vec::new();
   let value_of =
      |held: &[Option<u64>; 32], reg: Reg| held.get(usize::from(reg)).copied().flatten();
   for (at, step) in steps.iter().enumerate() {
      match step.op {
         Op::Store {
            value: Value::Imm(value),
            base,
            offset,
            size: 8,
         } => found.push((at, base, offset, value)),
         Op::Store {
            value: Value::Reg(reg),
            base,
            offset,
            size: 8,
         } => {
            if let Some(value) = value_of(&held, reg) {
               found.push((at, base, offset, value));
            }
         },
         Op::StorePair {
            values,
            base,
            offset,
            size: 8,
         } => {
            for (word, reg) in (0..).zip(values) {
               if let Some(value) = value_of(&held, reg) {
                  found.push((at, base, offset + word * WORD, value));
               }
            }
         },
         Op::Imm { reg, value } => {
            if let Some(slot) = held.get_mut(usize::from(reg)) {
               *slot = Some(value);
            }
            continue;
         },
         Op::Addr { reg, target } => {
            if let Some(slot) = pages.get_mut(usize::from(reg)) {
               *slot = Some(target);
            }
            continue;
         },
         _ => {
            if let Native::Arm64(Insn::Other(word)) = step.native {
               q_literal(ix, word, &pages, &mut vectors, |base, offset, words| {
                  for (at_word, value) in (0..).zip(words) {
                     found.push((at, base, offset + at_word * WORD, value));
                  }
               });
            }
         },
      }
      for (reg, slot) in held.iter_mut().enumerate() {
         if step.writes & (1 << reg) != 0 {
            *slot = None;
            pages[reg] = None;
         }
      }
   }
   found
}

/// Follows a 16-byte literal through `q` registers: `ldr q, [page, #imm]`
/// from a page `pages` holds loads the two words there, and `str q,
/// [base, #imm]` of a loaded one hands them to `stored`.
#[cfg(desktop_locators)]
fn q_literal(
   ix: &Index<'_>,
   word: u32,
   pages: &[Option<usize>; 32],
   vectors: &mut [Option<[u64; 2]>; 32],
   mut stored: impl FnMut(Reg, isize, [u64; 2]),
) {
   const LDR_Q: u32 = 0x3DC0_0000;
   const STR_Q: u32 = 0x3D80_0000;
   const KIND: u32 = 0xFFC0_0000;
   let rt = (word & 31) as usize;
   let rn = (word >> 5) & 31;
   let imm = ((word >> 10) & 0xFFF) as usize * 16;
   match word & KIND {
      LDR_Q => {
         vectors[rt] = pages[rn as usize]
            .and_then(|page| ix.image.read(page + imm, 16))
            .and_then(|bytes| {
               let (words, _) = bytes.as_chunks::<8>();
               Some([
                  u64::from_le_bytes(*words.first()?),
                  u64::from_le_bytes(*words.get(1)?),
               ])
            });
      },
      STR_Q => {
         if let (Some(words), Ok(base), Ok(offset)) =
            (vectors[rt], Reg::try_from(rn), isize::try_from(imm))
         {
            stored(base, offset, words);
         }
      },
      _ => {},
   }
}

/// The constants `func` loads or multiplies by.
#[cfg(desktop_locators)]
fn constants(ix: &Index<'_>, func: &Func<'_>) -> std::collections::HashSet<u64> {
   func
      .flat_steps()
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::Imm { value, .. } => Some(value),
            _ => stride(ix, step),
         }
      })
      .collect()
}

/// The multiplier of an x86 `imul reg, src, imm` or an arm64 `mov reg, imm`
/// feeding a `madd`, as an array index scales by its stride.
#[cfg(desktop_locators)]
fn stride(ix: &Index<'_>, step: &Step) -> Option<u64> {
   use crate::index::Native;
   match step.native {
      Native::X86(iced_x86::Mnemonic::Imul) => {
         let code = ix.image.read(step.at, usize::from(step.len))?;
         let insn = iced_x86::Decoder::new(64, code, iced_x86::DecoderOptions::NONE).decode();
         (insn.op_count() == 3)
            .then(|| insn.try_immediate(2).ok())
            .flatten()
      },
      _ => {
         match step.op {
            Op::Imm { value, .. } => Some(value),
            _ => None,
         }
      },
   }
}

/// Where a built-in option's choices go as the built-in is converted.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BuiltinChoices {
   /// `push(options, option)`: converts one built-in option (its static
   /// `BuiltinOption`) into a command option and pushes it onto `options`, a
   /// `Vec` whose length sits at `options_len_at` and pointer at
   /// `options_ptr_at`. Some builds keep a copy per chained slice.
   pub push:            Vec<Callee>,
   /// Whether `push` takes the fold closure that points at the accumulator
   /// (`&mut &mut acc`, Windows and macOS) rather than the accumulator.
   pub acc_behind:      bool,
   pub options_len_at:  usize,
   pub options_ptr_at:  usize,
   pub option_size:     usize,
   /// Where a command option keeps its choices' `Vec`. Only Discord's own
   /// options with choices (`/ban`'s `delete_messages`, `/timeout`'s
   /// `duration`) can confirm it, once converted.
   pub choices_at:      usize,
   pub choice_size:     usize,
   /// Where a choice keeps its value, after its name and two optional
   /// localizations. An integer is [`CHOICE_INTEGER`] then the `i64`.
   pub choice_value_at: usize,
}

/// The first word of an integer choice value, past every `String` capacity.
pub const CHOICE_INTEGER: u64 = 0x8000_0000_0000_0000;
/// Where a converted option keeps its choices, checked against Discord's own
/// options with choices at run time.
#[cfg(desktop_locators)]
const CHOICES_AT: usize = 0x50;
/// A choice's size, which `push` or a builder it calls sizes the choice
/// `Vec`s by.
#[cfg(desktop_locators)]
const CHOICE_SIZE: u64 = 0x60;
/// Where a choice keeps its value, checked at run time like [`CHOICES_AT`].
#[cfg(desktop_locators)]
const CHOICE_VALUE_AT: usize = 0x48;
/// Where `push`'s accumulator keeps the options' length, the pointer after.
#[cfg(desktop_locators)]
const OPTIONS_LEN_AT: usize = 8;

/// Whether `func` takes `(acc, option)`, reading the option's type byte from
/// its second argument before any call, and if so whether it first loads the
/// accumulator through its first (`Some(true)`). An extend that inlines the
/// push for one of its chained slices reads the type from a loop register
/// instead, and is not a push.
#[cfg(desktop_locators)]
fn push_args(ix: &Index<'_>, func: &Func<'_>) -> Option<bool> {
   const HEAD: usize = 64;
   let type_at = isize::try_from(option::TYPE).ok()?;
   let (mut first, mut second) = (1u32 << ix.isa.arg(0)?, 1u32 << ix.isa.arg(1)?);
   let mut behind = false;
   for step in func.head(HEAD) {
      match step.op {
         Op::Call(_) | Op::Jump(_) | Op::Branch(_) | Op::Ret => return None,
         Op::Load {
            base,
            offset,
            size: 1,
            ..
         } if offset == type_at && second & 1 << base != 0 => {
            return Some(behind);
         },
         Op::Load {
            reg,
            base,
            offset: 0,
            size: 8,
         } if first & 1 << base != 0 => {
            behind = true;
            first &= !(1 << reg);
            second &= !(1 << reg);
            continue;
         },
         Op::Move { dst, src } => {
            let carry = |set: u32| {
               if set & 1 << src != 0 {
                  set | 1 << dst
               } else {
                  set & !(1 << dst)
               }
            };
            (first, second) = (carry(first), carry(second));
            continue;
         },
         _ => {},
      }
      first &= !step.writes;
      second &= !step.writes;
   }
   None
}

/// `convert` collects its entry's options through a fold that calls `push`
/// per option, a few calls down:
///
/// ```text
/// convert -> collect -> extend -> push(acc, option)
/// push: .. t = option.type; ..; n = acc.len; p = acc.ptr + n * size; p.. = ..; acc.len = n + 1
/// ```
///
/// `push` reads the option's required and type bytes, and the static choice
/// builders it calls store [`CHOICE_INTEGER`] at each choice's value.
#[cfg(desktop_locators)]
pub fn builtin_choices(ix: &Index<'_>, code: &BuiltinCode) -> Found<BuiltinChoices> {
   const DEPTH: usize = 4;
   const LARGEST: usize = 0x4000;
   let fields =
      [option::REQUIRED, option::TYPE].map(|at| isize::try_from(at).unwrap_or(isize::MAX));
   let mut seen = std::collections::HashSet::new();
   let mut front = vec![code.convert.func];
   let mut pushes = Vec::new();
   for _ in 0..DEPTH {
      let mut next = Vec::new();
      for at in front {
         let Some(func) = ix.function(at).filter(|func| func.size() <= LARGEST) else {
            continue;
         };
         let steps = func.flat_steps();
         let reads = |field: isize| {
            steps
               .iter()
               .any(|step| matches!(step.op, Op::Load { size: 1, offset, .. } if offset == field))
         };
         if fields.iter().all(|&field| reads(field))
            && let Some(behind) = push_args(ix, &func)
         {
            pushes.push((func, behind));
         }
         next.extend(
            func
               .calls()
               .into_iter()
               .filter(|&callee| seen.insert(callee)),
         );
      }
      front = next;
   }
   if pushes.is_empty() {
      return Err("no built-in option push".into());
   }
   let behind = pushes
      .iter()
      .map(|&(_, behind)| behind)
      .collect::<std::collections::BTreeSet<_>>();
   let [acc_behind] = behind.into_iter().collect::<Vec<_>>()[..] else {
      return Err("built-in option pushes disagree on their accumulator".into());
   };
   let mut sizes = std::collections::BTreeSet::new();
   let mut choice_sizes = std::collections::BTreeSet::new();
   for (push, _) in &pushes {
      let found = constants(ix, push);
      let size = found
         .iter()
         .copied()
         .filter(|size| (0x100..0x400).contains(size))
         .collect::<Vec<_>>();
      let [size] = size.as_slice() else {
         return Err(format!(
            "built-in option sizes in {:#x}: {size:x?}",
            push.start
         ));
      };
      sizes.insert(*size);
      let reached = std::iter::once(found)
         .chain(
            push
               .calls()
               .into_iter()
               .filter_map(|at| ix.function(at))
               .filter(|func| func.size() <= LARGEST)
               .map(|func| constants(ix, &func)),
         )
         .flatten()
         .collect::<std::collections::HashSet<_>>();
      choice_sizes.insert(reached.contains(&CHOICE_SIZE));
   }
   let sizes = sizes.into_iter().collect::<Vec<_>>();
   let [option_size] = sizes.as_slice() else {
      return Err(format!("built-in option sizes disagree: {sizes:x?}"));
   };
   if choice_sizes.contains(&false) {
      return Err(format!(
         "a built-in option push makes no {CHOICE_SIZE:#x}-byte choices"
      ));
   }
   for (push, _) in &pushes {
      at_most(ix, push.start, 2, "option push")?;
   }
   Ok(BuiltinChoices {
      push: pushes
         .iter()
         .map(|(push, _)| Callee::of(ix, push))
         .collect(),
      acc_behind,
      options_len_at: OPTIONS_LEN_AT,
      options_ptr_at: OPTIONS_LEN_AT + 8,
      option_size: usize::try_from(*option_size).map_err(|err| err.to_string())?,
      choices_at: CHOICES_AT,
      choice_size: usize::try_from(CHOICE_SIZE).map_err(|err| err.to_string())?,
      choice_value_at: CHOICE_VALUE_AT,
   })
}

/// Where a converted option keeps what a built-in's option sets beyond its
/// name, description and choices, and how a choice tells a number apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct OptionLayout {
   /// `Option<f64>`s.
   pub min_value:        Bound,
   pub max_value:        Bound,
   /// `Option<u32>`s.
   pub min_length:       Bound,
   pub max_length:       Bound,
   /// A `Vec<u16>` of channel types.
   pub channel_types_at: usize,
   /// `bool`s.
   pub required_at:      usize,
   pub autocomplete_at:  usize,
   /// The option type's `u8`.
   pub type_at:          usize,
   /// The first word of a number choice's value, the `f64` in the next word.
   pub choice_number:    u64,
}

/// An `Option` of a niche-less number: its tag, then the number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Bound {
   pub tag_at:   usize,
   /// How wide the serializer reads the tag: rustc widens it to the number's
   /// alignment, 8 bytes before an `f64` and 4 before a `u32`.
   pub tag_size: u8,
   /// The tag of `Some`, rustc's discriminant for it, which the `f64`
   /// bounds' serializers compare the tag with on Linux and Windows. `None`
   /// is 0.
   pub some:     u32,
   pub value_at: usize,
}

/// The fields of `CommandOption` the locator reads.
#[cfg(desktop_locators)]
const OPTION_FIELDS: [&[u8]; 9] = [
   b"min_value",
   b"max_value",
   b"min_length",
   b"max_length",
   b"channel_types",
   b"choices",
   b"required",
   b"autocomplete",
   b"type",
];

/// A converted option is a `CommandOption`, whose serializer passes each
/// field's name with its address, and whose choices are `CommandChoice`s:
///
/// ```text
/// serialize_struct("CommandOption", n); ..; serialize_field("min_value", &option.min_value); ..
/// ```
///
/// Before that it reads every `Option` tag to count the fields it skips, at
/// the width rustc gives the tag. The serializer each bound's value goes
/// through reads its tag and its number off one pointer, the number right
/// after the tag.
///
/// A choice's value is `Integer(i64)`, `Number(f64)` or `String`, the
/// integer and the number in the `String` capacity's niche. Its serializer
/// numbers the niche variants from [`CHOICE_INTEGER`], compares the number
/// with 1 and no higher, and reads an `f64` a word in:
///
/// ```text
/// w = value[0]; i = if w < 0 { w ^ 1 << 63 } else { 2 }
/// if i == 0 { i64(value[1]) } else if i == 1 { f64(value[1]) } else { str(value[1], value[2]) }
/// ```
#[cfg(desktop_locators)]
pub fn builtin_option_layout(ix: &Index<'_>, choices: &BuiltinChoices) -> Found<OptionLayout> {
   use crate::locate::serde_layout;
   const F64: Payload = Payload::Float(8);
   const U32: Payload = Payload::Int(4);
   let option = serde_layout::struct_serializer(ix, b"CommandOption", &OPTION_FIELDS)?;
   let steps = option.flat_steps();
   let at = |name: &[u8]| serde_layout::offset(ix, &steps, name);
   if at(b"choices")? != choices.choices_at {
      return Err(format!(
         "options keep choices at {:#x}, not {:#x}",
         at(b"choices")?,
         choices.choices_at
      ));
   }
   let tag_reads = tag_reads(ix, &steps)?;
   let bound = |name: &[u8], payload: Payload| -> Found<Bound> {
      let tag_at = at(name)?;
      let label = String::from_utf8_lossy(name);
      let widths = tag_reads
         .iter()
         .filter(|&&(offset, _)| offset == tag_at)
         .map(|&(_, size)| size)
         .collect::<std::collections::BTreeSet<_>>();
      let [tag_size] = widths.into_iter().collect::<Vec<_>>()[..] else {
         return Err(format!("{label}'s tag is read at several widths, or none"));
      };
      if usize::from(tag_size) != payload.size() {
         return Err(format!("{label}'s tag is {tag_size} bytes"));
      }
      let serializer = serde_layout::field_serializer(ix, &steps, name)?;
      if !reads_after_tag(ix, serializer, payload) {
         return Err(format!(
            "{label}'s serializer reads no number after its tag"
         ));
      }
      Ok(Bound {
         tag_at,
         tag_size,
         some: 1,
         value_at: tag_at + usize::from(tag_size),
      })
   };
   Ok(OptionLayout {
      min_value:        bound(b"min_value", F64)?,
      max_value:        bound(b"max_value", F64)?,
      min_length:       bound(b"min_length", U32)?,
      max_length:       bound(b"max_length", U32)?,
      channel_types_at: at(b"channel_types")?,
      required_at:      at(b"required")?,
      autocomplete_at:  at(b"autocomplete")?,
      type_at:          at(b"type")?,
      choice_number:    choice_number(ix, choices)?,
   })
}

/// The most bytes of a serde field serializer, a short generic shim, or a
/// function it calls on the way to the value.
#[cfg(desktop_locators)]
const SHIM: usize = 0x400;

/// What a bound holds after its tag.
#[cfg(desktop_locators)]
#[derive(Clone, Copy)]
enum Payload {
   Int(usize),
   Float(usize),
}

#[cfg(desktop_locators)]
impl Payload {
   const fn size(self) -> usize {
      match self {
         Self::Int(size) | Self::Float(size) => size,
      }
   }
}

/// Every `(offset, width)` the serializer's `steps` read off the option it
/// was handed, in place or into a register.
#[cfg(desktop_locators)]
fn tag_reads(ix: &Index<'_>, steps: &[Step]) -> Found<Vec<(usize, u8)>> {
   let root = ix
      .isa
      .slot_arg(0)
      .ok_or("no serializer argument register")?;
   let seeded = crate::locate::seeded_steps(ix, steps.to_vec(), &[(root, 0)]);
   let regs = crate::locate::regs_of(ix, &seeded);
   Ok(seeded
      .iter()
      .zip(&regs)
      .filter_map(|(step, before)| {
         let (base, offset, size) = match step.op {
            Op::Load {
               base, offset, size, ..
            }
            | Op::CmpMem {
               base, offset, size, ..
            }
            | Op::TestMem {
               base, offset, size, ..
            } => (base, offset, size),
            _ => pre_indexed(ix, step)?,
         };
         let field = crate::locate::arg_offset(before[usize::from(base)])? + offset;
         Some((usize::try_from(field).ok()?, size))
      })
      .collect())
}

/// `(base, offset, size)` of an arm64 integer load `ldr rt, [base, #offset]!`,
/// which reads `base + offset` before moving `base` there. macOS reads
/// `max_value`'s tag this way.
#[cfg(desktop_locators)]
fn pre_indexed(ix: &Index<'_>, step: &Step) -> Option<(Reg, isize, u8)> {
   use crate::index::op::Native;
   const PRE: u32 = 1 << 11;
   const SIMD: u32 = 1 << 26;
   let Native::Arm64(phoenix_hook::arm64::Insn::Writeback {
      rn,
      imm,
      load: true,
      ..
   }) = step.native
   else {
      return None;
   };
   let word = u32::from_le_bytes(ix.image.read(step.at, 4)?.try_into().ok()?);
   (word & PRE != 0 && word & SIMD == 0).then(|| (rn, imm, 1 << (word >> 30)))
}

/// Whether `serializer` or a function it reaches reads a tag and, right
/// after it, `payload` off one register, the tag alone or with the payload
/// as a pair.
#[cfg(desktop_locators)]
fn reads_after_tag(ix: &Index<'_>, serializer: usize, payload: Payload) -> bool {
   let Ok(after) = isize::try_from(payload.size()) else {
      return false;
   };
   reaches(ix, serializer, SHIM, |func| {
      let steps = func.flat_steps();
      let tags = steps
         .iter()
         .filter_map(|step| {
            match step.op {
               Op::Load {
                  base, offset: 0, ..
               }
               | Op::LoadPair {
                  base, offset: 0, ..
               }
               | Op::CmpMem {
                  base, offset: 0, ..
               }
               | Op::TestMem {
                  base, offset: 0, ..
               } => Some(base),
               _ => None,
            }
         })
         .collect::<std::collections::HashSet<_>>();
      steps.iter().any(|step| {
         let read = match (payload, step.op) {
            (
               Payload::Int(width),
               Op::Load {
                  base, offset, size, ..
               },
            ) => (offset == after && usize::from(size) == width).then_some(base),
            // macOS loads a length's tag and value as one pair.
            (
               Payload::Int(width),
               Op::LoadPair {
                  base, offset, size, ..
               },
            ) => {
               let size = isize::from(size);
               (usize::try_from(size) == Ok(width) && (offset == after || offset + size == after))
                  .then_some(base)
            },
            (Payload::Float(_), _) => {
               float_load(ix, step)
                  .filter(|&(_, at)| at == after)
                  .map(|(base, _)| base)
            },
            _ => None,
         };
         read.is_some_and(|base| tags.contains(&base) && base != ix.isa.sp())
      })
   })
}

/// Whether `test` holds for `from` or a function it calls or jumps to, a few
/// calls down, through functions of at most `largest` bytes.
#[cfg(desktop_locators)]
fn reaches(
   ix: &Index<'_>,
   from: usize,
   largest: usize,
   mut test: impl FnMut(&Func<'_>) -> bool,
) -> bool {
   const DEPTH: usize = 3;
   let mut seen = std::collections::HashSet::from([from]);
   let mut front = vec![from];
   for _ in 0..DEPTH {
      let mut next = Vec::new();
      for at in front {
         let Some(func) = ix.function(at).filter(|func| func.size() <= largest) else {
            continue;
         };
         if test(&func) {
            return true;
         }
         next.extend(
            func
               .calls()
               .into_iter()
               .filter(|&callee| seen.insert(callee)),
         );
      }
      front = next;
   }
   false
}

/// `(base, offset)` of a load into a floating-point register: x86's `movsd`
/// or `movq xmm, [base + offset]`, arm64's `ldr d, [base, #offset]`.
#[cfg(desktop_locators)]
fn float_load(ix: &Index<'_>, step: &Step) -> Option<(Reg, isize)> {
   use crate::index::op::Native;
   match step.native {
      Native::X86(_) => {
         use iced_x86::{
            Decoder,
            DecoderOptions,
            OpKind,
            Register,
         };
         let code = ix.image.read(step.at, usize::from(step.len))?;
         let insn = Decoder::with_ip(64, code, step.at as u64, DecoderOptions::NONE).decode();
         let base = insn.memory_base().full_register();
         if !insn.op0_register().is_xmm()
            || insn.op1_kind() != OpKind::Memory
            || insn.memory_index() != Register::None
            || !base.is_gpr64()
         {
            return None;
         }
         Some((
            Reg::try_from(base.number()).ok()?,
            isize::try_from(insn.memory_displacement64().cast_signed()).ok()?,
         ))
      },
      Native::Arm64(_) => {
         // `ldr d<t>, [x<n>, #imm12 * 8]`.
         const LDR_D: u32 = 0xFD40_0000;
         const MASK: u32 = 0xFFC0_0000;
         let word = u32::from_le_bytes(ix.image.read(step.at, 4)?.try_into().ok()?);
         if word & MASK != LDR_D {
            return None;
         }
         let base = Reg::try_from((word >> 5) & 0x1F).ok()?;
         Some((base, isize::try_from((word >> 10) & 0xFFF).ok()? * 8))
      },
      Native::Thumb(_) => None,
   }
}

/// The first word of a number choice's value. Checks that choices keep
/// their value where [`BuiltinChoices`] says, and that the value's
/// serializer reads a word, then an `f64` behind the one niche variant past
/// the integer's.
#[cfg(desktop_locators)]
fn choice_number(ix: &Index<'_>, choices: &BuiltinChoices) -> Found<u64> {
   use crate::locate::serde_layout;
   let choice = serde_layout::struct_serializer(ix, b"CommandChoice", &[b"name", b"value"])?;
   let steps = choice.flat_steps();
   let value_at = serde_layout::offset(ix, &steps, b"value")?;
   if value_at != choices.choice_value_at {
      return Err(format!(
         "choices keep their value at {value_at:#x}, not {:#x}",
         choices.choice_value_at
      ));
   }
   let value = serde_layout::field_serializer(ix, &steps, b"value")?;
   let mut found = Vec::new();
   reaches(ix, value, SHIM, |func| {
      if let Some(highest) = niche_variants(ix, func) {
         found.push((func.start, highest));
      }
      false
   });
   match found[..] {
      [(_, 1)] => Ok(CHOICE_INTEGER + 1),
      [(func, highest)] => {
         Err(format!(
            "choice values in {func:#x} have {} niche variants",
            highest + 1
         ))
      },
      _ => Err(format!("{} choice value serializers", found.len())),
   }
}

/// The highest niche variant `func` compares a choice value's variant with,
/// if it reads the value's first word and an `f64` a word in off the same
/// register, and a `String`'s pointer and length.
#[cfg(desktop_locators)]
fn niche_variants(ix: &Index<'_>, func: &Func<'_>) -> Option<u64> {
   const MOST: usize = 0x100;
   if func.size() > MOST {
      return None;
   }
   let steps = func.flat_steps();
   let base = steps.iter().find_map(|step| {
      match step.op {
         Op::Load {
            base,
            offset: 0,
            size: 8,
            ..
         } => Some(base),
         _ => None,
      }
   })?;
   let reads = |at: isize| {
      steps.iter().any(|step| {
         matches!(step.op,
            Op::Load { base: from, offset, size: 8, .. }
            | Op::LoadPair { base: from, offset, size: 8, .. } if from == base && offset == at)
      })
   };
   let float = steps
      .iter()
      .any(|step| float_load(ix, step) == Some((base, 8)));
   let string = reads(0x10)
      || steps
         .iter()
         .any(|step| matches!(step.op, Op::LoadPair { base: from, offset: 8, .. } if from == base));
   if !(float && reads(8) && string) {
      return None;
   }
   steps
      .iter()
      .filter_map(|step| {
         match step.op {
            Op::Cmp { value, .. } if value < 8 => Some(value),
            _ => None,
         }
      })
      .max()
}
