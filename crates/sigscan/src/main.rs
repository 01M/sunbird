//! `sigscan <library.so | Discord.exe | Discord.app/Contents/MacOS/Discord>
//! [command]`
//!
//! Loads an ELF or PE64 binary the way the OS loader maps it and dumps the
//! gateway registry the runtime would hook. On x86-64 files it also finds
//! code for you:
//!
//! - `strings <text>`: where `text` sits, the code that loads it, and the
//!   function around each load.
//! - `scan <pattern>`: where a byte pattern like `48 8D ?? 05` matches in code.
//! - `refs <addr> [end]`: the code and pointers that reference `addr`, or any
//!   of `addr..end`.
//! - `check`: runs every locator the runtime uses on this file's platform and
//!   exits 1 if any misses, so a new Discord build can be vetted before
//!   shipping against it.
//! - `dis <addr> [count]`: the bounds of the function holding `addr`, and
//!   `count` instructions from `addr` to that function's end.
//!
//! Addresses are hex at the file's preferred base. One below the base is an
//! RVA. Every address printed carries its RVA too, for a live process's base.

use std::{
   collections::HashMap,
   env,
   fs,
};

use misstep::{
   OptionExt,
   ResultExt,
};
use phoenix_hook::{
   arm64,
   image::{
      Format,
      Image,
   },
   pattern::Pattern,
   x86,
};
use phoenix_sigs::{
   Found,
   file::{
      BinaryFile,
      Machine,
   },
   index::{
      Index,
      Isa,
   },
   ios,
   locate::{
      self,
      Family,
      LOCATORS,
   },
   registry::GatewayRegistry,
};

const USAGE: &str = "usage: sigscan <library.so | Discord.exe | Discord | PhoenixFatClient | \
                     main.jsbundle> [check | strings <text> | refs <addr> [end] | dis <addr> \
                     [count] | explain <addr> | ops <addr> [count] | source <path suffix> | volume-check | volume-scope-capture | volume-scope-locate | volume-command-census | volume-command-detail | volume-command-path | volume-command-core | volume-native-crosswalk | volume-native-receiver]";

fn main() -> misstep::Result<()> {
   misstep::install_panic_hook();
   let args = env::args().skip(1).collect::<Vec<String>>();
   let path = args.first().context(USAGE)?;
   let data = fs::read(path).with_context(|| format!("reading {path}"))?;
   if data.starts_with(&ios::HERMES_MAGIC) {
      let switch = ios::switch_entrypoint(&data).map_err(misstep::Report::msg)?;
      println!(
         "ok    {:<20} {:#x}",
         "switch entrypoint", switch.default_config
      );
      return Ok(());
   }
   let parsed = BinaryFile::parse(path, &data)?;
   let image = parsed.image();
   let base = image.pdata.map_or(0, |pdata| pdata.image_base);
   let addr = |at: usize| -> misstep::Result<usize> {
      let text = args.get(at).context(USAGE)?;
      let value = usize::from_str_radix(text.trim_start_matches("0x"), 16)
         .with_context(|| format!("{text} is not a hex address"))?;
      Ok(if value < base { base + value } else { value })
   };
   let tools = Tools {
      image,
      base,
      arm64: parsed.machine() == Machine::Aarch64,
   };
   match args.get(1).map(String::as_str) {
      None => dump(image, isa_of(image, parsed.machine())),
      Some("check") => {
         let macho = matches!(parsed, BinaryFile::MachO(_));
         let family = if parsed.machine() == Machine::X86_64
            || parsed.machine() == Machine::Aarch64 && !image.find_data(DESKTOP_GATE).is_empty()
         {
            Family::Desktop
         } else {
            Family::Mobile
         };
         let ix = Index::new(image, isa_of(image, parsed.machine()));
         check(image, &ix, family, parsed.machine(), macho)
      },
      Some("volume-command-path" | "volume-command-core") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-command-path requires Windows x64 PE"));
         }
         tools.volume_command_path(args.get(1).map(String::as_str)==Some("volume-command-core"))
      },
      Some("volume-command-detail") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-command-detail requires Windows x64 PE"));
         }
         tools.volume_command_detail()
      },
      Some("volume-command-census") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-command-census requires Windows x64 PE"));
         }
         tools.volume_command_census()
      },
      Some("volume-scope-locate") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-scope-locate requires Windows x64 PE"));
         }
         tools.volume_scope_locate()
      },
      Some("volume-scope-capture") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-scope-capture requires Windows x64 PE"));
         }
         tools.volume_scope_capture()
      },
      Some("volume-native-receiver") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-native-receiver requires Windows x64 PE"));
         }
         tools.volume_native_receiver()
      },
      Some("volume-native-crosswalk") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-native-crosswalk requires Windows x64 PE"));
         }
         tools.volume_native_crosswalk();
         Ok(())
      },
      Some("volume-check") => {
         if !matches!(image.format, Format::Pe) || parsed.machine() != Machine::X86_64
            || image.pointer_width != 8 {
            return Err(misstep::Report::msg("volume-check requires Windows x64 PE"));
         }
         tools.volume_check();
         Ok(())
      },
      Some("ops") => {
         let ix = Index::new(image, isa_of(image, parsed.machine()));
         let at = addr(2)?;
         let count = args
            .get(3)
            .map_or(Ok(24), |count| count.parse::<usize>())
            .context(USAGE)?;
         let end = ix.function(at).map_or(at + count * 4, |func| func.end);
         for step in phoenix_sigs::index::op::decode(image, ix.isa, at, end)
            .iter()
            .take(count)
         {
            println!("{:#x}  {:?}", step.at, step.op);
         }
         Ok(())
      },
      Some("source") => {
         let ix = Index::new(image, isa_of(image, parsed.machine()));
         for func in ix.source(args.get(2).context(USAGE)?) {
            let callees = func
               .calls()
               .iter()
               .map(|at| format!("{at:#x}"))
               .collect::<Vec<String>>();
            println!(
               "{func:?} {} bytes, {} callers, calls {}",
               func.size(),
               func.callers().len(),
               callees.join(" ")
            );
         }
         Ok(())
      },
      Some("explain") => {
         let ix = Index::new(image, isa_of(image, parsed.machine()));
         explain(&ix, addr(2)?, base);
         Ok(())
      },
      Some("strings") => tools.strings(args.get(2).context(USAGE)?),
      Some("scan") => tools.scan(&args[2..].join(" ")),
      Some("refs") => {
         tools.refs(addr(2)?, args.get(3).map(|_| addr(3)).transpose()?);
         Ok(())
      },
      Some("dis") => {
         let count = args
            .get(3)
            .map_or(Ok(40), |count| count.parse::<usize>())
            .context(USAGE)?;
         tools.dis(addr(2)?, count);
         Ok(())
      },
      Some("flat") if tools.arm64 => {
         let from = addr(2)?;
         let to = args.get(3).map_or(Ok(from + 0x400), |_| addr(3))?;
         tools.flat(from, to);
         Ok(())
      },
      Some(_) => Err(misstep::Report::msg(USAGE)),
   }
}

const fn isa_of(image: &Image<'_>, machine: Machine) -> Isa {
   match machine {
      Machine::X86_64 => {
         Isa::X86_64 {
            win64: image.pdata.is_some(),
         }
      },
      Machine::Aarch64 => Isa::Aarch64,
      Machine::Arm => Isa::Thumb2,
   }
}

/// What the function holding `addr` is reachable from: the panic locations,
/// literals and callsites it loads, and its callers and callees.
fn explain(ix: &Index<'_>, addr: usize, base: usize) {
   let Some(func) = ix.function(addr) else {
      println!("{addr:#x} is in no function");
      return;
   };
   let locations = ix
      .locations()
      .map(|loc| {
         (
            loc.file.slot,
            format!("{}:{}", ix.str_of(loc.file), loc.line),
         )
      })
      .collect::<HashMap<usize, String>>();
   let describe = |target: usize| -> String {
      if let Some(location) = locations.get(&target) {
         return format!("panic {location}");
      }
      let bytes = ix.image.read(target, 48).unwrap_or_default();
      let text = bytes
         .iter()
         .take_while(|byte| byte.is_ascii_graphic() || **byte == b' ')
         .map(|&byte| char::from(byte))
         .collect::<String>();
      if text.len() >= 4 {
         format!("str {text:?}")
      } else if ix.image.is_code(target) {
         "code".to_owned()
      } else {
         "data".to_owned()
      }
   };
   let rva = |at: usize| at.wrapping_sub(base);
   let callers = func.callers();
   println!(
      "{:#x} (+{:#x}), {} bytes, {} callers, {} calls",
      func.start,
      rva(func.start),
      func.size(),
      callers.len(),
      func.calls().len(),
   );
   for caller in callers.iter().take(8) {
      println!("  caller {:#x}, {} bytes", caller.start, caller.size());
   }
   for target in func.loads() {
      println!("  loads {target:#x} {}", describe(target));
   }
   for callee in func.calls() {
      let size = ix.function(callee).map_or(0, |callee| callee.size());
      println!("  calls {callee:#x}, {size} bytes");
   }
}

/// A crate path only the desktop clients carry, which tells arm64 Desktop
/// Phoenix from the arm64 mobile clients. Windows arm64 2.0.100901 dropped the
/// access gate's title, which this test read before.
const DESKTOP_GATE: &[u8] = b"discord_desktop_chat::";

/// Runs every locator for `machine` and prints what each found.
#[expect(clippy::too_many_lines, reason = "one report per locator")]
fn check(
   image: &Image<'_>,
   ix: &Index<'_>,
   family: Family,
   machine: Machine,
   macho: bool,
) -> misstep::Result<()> {
   let mut missed = 0;
   let mut report = |name: &str, found: Found<String>| {
      match found {
         Ok(detail) => println!("ok    {name:<20} {detail}"),
         Err(why) => {
            missed += 1;
            println!("MISS  {name:<20} {why}");
         },
      }
   };
   let at = |addr: usize| format!("{addr:#x}");
   let registry = ix.registry();
   report(
      "gateway registry",
      registry
         .as_ref()
         .map(|registry| format!("{} events", registry.iter().count()))
         .map_err(Clone::clone),
   );
   report(
      "handler ok word",
      registry
         .as_ref()
         .map_err(Clone::clone)
         .and_then(|registry| registry.ok_word(image, ix.isa))
         .map(|word| format!("{word:#x}")),
   );
   match machine {
      Machine::X86_64 => {
         let abi = x86::Abi::of(image);
         if abi == x86::Abi::Win64 {
            report(
               "Windows restart",
               locate::windows_restart_script(image).map(at),
            );
         }
         let http = locate::http::http_transport(ix);
         report(
            "http transport",
            http.as_ref().map_err(Clone::clone).and_then(|http| {
               locate::entry_moved(image, http.send_fn)
                  .map(|_| format!("{} request {:x?}", at(http.send_fn), http.request))
            }),
         );
         report(
            "http responses",
            http.as_ref().map_err(Clone::clone).and_then(|http| {
               http
                  .response
                  .clone()
                  .map(|layout| format!("{} {layout:x?}", at(http.poll_fn)))
                  .map_err(|err| format!("{} {err}", at(http.poll_fn)))
            }),
         );
         report(
            "gateway send",
            locate::gateway::send(ix).map(|gw| {
               format!(
                  "{} ({} slots, ok {:#x})",
                  at(gw.start_send_fn),
                  gw.start_send_slots.len(),
                  gw.ok_tag
               )
            }),
         );
         report(
            "gateway receive",
            locate::gateway::recv(ix).map(|recv| {
               recv
                  .streams
                  .iter()
                  .map(|stream| format!("{} ({} slots)", at(stream.poll_next), stream.slots.len()))
                  .collect::<Vec<_>>()
                  .join(", ")
            }),
         );
         report(
            "dispatch observers",
            locate::gateway::dispatch_observers(ix)
               .map(|obs| format!("register {}, lock {:#x}", at(obs.register), obs.lock)),
         );
         report(
            "host allocator",
            match http
               .as_ref()
               .ok()
               .map(|http| (http.host_alloc, http.host_dealloc))
            {
               Some((Some(alloc), Some(dealloc))) => {
                  Ok(format!("alloc {}, dealloc {}", at(alloc), at(dealloc)))
               },
               Some((alloc, dealloc)) => {
                  Err(format!(
                     "alloc {}, dealloc {}",
                     alloc.map_or_else(|| "missing".to_owned(), at),
                     dealloc.map_or_else(|| "missing".to_owned(), at)
                  ))
               },
               None => Err("no http transport".to_owned()),
            },
         );
         report("access enforced", locate::access_enforced(ix).map(|func| at(func.start)));
         if abi == x86::Abi::SysV && !macho {
            report(
               "va scaler lookup",
               locate::video::va_scaler(ix).map(|skip| at(skip.site)),
            );
         }
         let gpui = locate::gpui::gpui(ix);
         let layouts = gpui
            .as_ref()
            .map_err(|_| "needs the builders".to_owned())
            .and_then(|gpui| locate::gpui_layout::gpui_layouts(ix, gpui));
         report(
            "gpui layouts",
            layouts
               .as_ref()
               .map(|l| format!("{:x?} {:x?} {:x?}", l.div, l.switch, l.button))
               .map_err(Clone::clone),
         );
         report(
            "style offsets",
            layouts
               .as_ref()
               .map(|l| format!("{:x?}", l.style))
               .map_err(|_| "needs the layouts".to_owned()),
         );
         report(
            "hover style",
            gpui.as_ref()
               .ok()
               .zip(layouts.as_ref().ok())
               .ok_or_else(|| "needs the GPUI builders and layouts".to_owned())
               .and_then(|(gpui, layout)| locate::gpui::hover_style(ix, gpui, layout))
               .map(|hover| {
                  let init = hover.default.map_or_else(|| "inlined".to_owned(), at);
                  format!("slot +{:#x}, initializer {init}", hover.slot)
               }),
         );
         report(
            "img builders",
            layouts
               .as_ref()
               .map_err(|_| "needs the layouts".to_owned())
               .and_then(|l| locate::image::img_builders(ix, l.div.interactivity_size))
               .map(|img| format!("{img:x?}")),
         );
         report(
            "icon names",
            locate::menu::icon_names(image).map(|names| format!("{} names", names.len())),
         );
         report(
            "native modal",
            gpui
               .as_ref()
               .map_err(|_| "needs the builders".to_owned())
               .and_then(|gpui| {
                  let layouts = layouts
                     .as_ref()
                     .map_err(|_| "needs the layouts".to_owned())?;
                  locate::modal::modal(ix, gpui.div_into_any, &layouts.div)
               })
               .map(|found| modal_line(&found)),
         );
         let header = locate::header::message_header(ix);
         report(
            "header text",
            header
               .as_ref()
               .map_err(|_| "needs the message header".to_owned())
               .and_then(|header| locate::header::node_text(ix, header))
               .map(|text| {
                  format!(
                     "node_new {}, text_color {}, push_text {}",
                     at(text.new),
                     at(text.color),
                     at(text.push)
                  )
               }),
         );
         report(
            "header name style",
            header
               .as_ref()
               .map_err(|_| "needs the message header".to_owned())
               .and_then(|header| locate::header::name_style(ix, header))
               .map(|style| {
                  format!(
                     "typography {} style {:#x}, scale {}, line_height {} {}px",
                     at(style.typography),
                     style.style,
                     at(style.scale),
                     at(style.line_height),
                     style.height
                  )
               }),
         );
      },
      // Desktop Phoenix built for arm64, on macOS or Linux.
      Machine::Aarch64 if !image.find_data(DESKTOP_GATE).is_empty() => {
         // macOS re-execs itself with its malloc settings; Linux doesn't.
         if macho {
            report(
               "malloc re-exec",
               image
                  .find_data(phoenix_sigs::MACOS_REEXEC.as_bytes())
                  .first()
                  .map(|&found| at(found))
                  .ok_or_else(|| "the loader waits for a re-exec this build never does".to_owned()),
            );
            report(
               "malloc settings",
               image
                  .find_data(phoenix_sigs::MACOS_MALLOC.as_bytes())
                  .first()
                  .map(|&found| at(found))
                  .ok_or_else(|| "the loader can't tell a launch that never re-execs".to_owned()),
            );
         }
         let http = locate::http::http_transport(ix);
         report(
            "http transport",
            http.as_ref().map_err(Clone::clone).map(|http| {
               format!(
                  "send {} ({} slots), poll {} ({} slots), request {:x?}",
                  at(http.send_fn),
                  http.send_slots.len(),
                  at(http.poll_fn),
                  http.poll_slots.len(),
                  http.request
               )
            }),
         );
         report(
            "http responses",
            http.as_ref().map_err(Clone::clone).and_then(|http| {
               http
                  .response
                  .clone()
                  .map(|layout| format!("{} {layout:x?}", at(http.poll_fn)))
                  .map_err(|err| format!("{} {err}", at(http.poll_fn)))
            }),
         );
         report(
            "gateway send",
            locate::gateway::send(ix).map(|gw| {
               format!(
                  "{} ({} slots, ok {:#x})",
                  at(gw.start_send_fn),
                  gw.start_send_slots.len(),
                  gw.ok_tag
               )
            }),
         );
         report(
            "gateway receive",
            locate::gateway::recv(ix).map(|recv| {
               recv
                  .streams
                  .iter()
                  .map(|stream| format!("{} ({} slots)", at(stream.poll_next), stream.slots.len()))
                  .collect::<Vec<_>>()
                  .join(", ")
            }),
         );
         report(
            "dispatch observers",
            locate::gateway::dispatch_observers(ix)
               .map(|obs| format!("register {}, lock {:#x}", at(obs.register), obs.lock)),
         );
         let gpui = locate::gpui::gpui(ix);
         report(
            "host allocator",
            gpui
               .as_ref()
               .map_err(|_| "needs gpui builders".to_owned())
               .and_then(|gpui| locate::http::host_allocator(ix, gpui.alloc_or_oom))
               .map(|(alloc, dealloc)| format!("alloc {}, dealloc {}", at(alloc), at(dealloc))),
         );
         let gpui_layout = gpui
            .as_ref()
            .map_err(|_| "needs gpui builders".to_owned())
            .and_then(|gpui| locate::gpui_layout::gpui_layouts(ix, gpui));
         report(
            "gpui layouts",
            gpui_layout
               .as_ref()
               .map(|layout| format!("{layout:x?}"))
               .map_err(Clone::clone),
         );
         report(
            "scale fade",
            locate::scale_fade::scale_fade(ix).map(|sf| {
               format!(
                  "{} (loc {}) {:x?}",
                  at(sf.into_any),
                  sf.caller_loc.map_or_else(|| "none".to_owned(), at),
                  sf.layout
               )
            }),
         );
         report(
            "native modal",
            gpui
               .as_ref()
               .map_err(|_| "needs gpui builders".to_owned())
               .and_then(|gpui| {
                  let layout = gpui_layout
                     .as_ref()
                     .map_err(|_| "needs gpui layouts".to_owned())?;
                  locate::modal::modal(ix, gpui.div_into_any, &layout.div)
               })
               .map(|found| modal_line(&found)),
         );
         report(
            "img builders",
            gpui_layout
               .as_ref()
               .map_err(|_| "needs gpui layouts".to_owned())
               .and_then(|l| locate::image::img_builders(ix, l.div.interactivity_size))
               .map(|img| format!("{img:x?}")),
         );
         report(
            "mouse down",
            gpui_layout
               .as_ref()
               .map_err(|_| "needs gpui layouts".to_owned())
               .and_then(|layout| locate::modal::dismiss(ix, &layout.div))
               .map(|dismiss| format!("{dismiss:x?}")),
         );
         report(
            "message json",
            locate::message::message_writer(ix).map(|found| format!("{found:x?}")),
         );
         report(
            "access enforced",
            phoenix_sigs::locate::access_enforced(ix).map(|func| at(func.start)),
         );
         if macho {
            report(
               "pages under frame",
               locate::macos::pages_under_frame(ix).map(at),
            );
            report(
               "relaunch script",
               locate::macos::relaunch_script(ix).map(at),
            );
         } else if image.format != Format::Pe {
            report(
               "va scaler",
               locate::video::va_scaler(ix).map(|skip| at(skip.site)),
            );
         }
      },
      Machine::Aarch64 if macho => {
         report(
            "guest bridge",
            ios::bridge(image).map(|bridge| {
               format!(
                  "{:#x}, vtable {:#x}, dispatch at +{:#x}, host vtable {:#x}",
                  bridge.call, bridge.vtable, bridge.dispatch, bridge.host_vtable
               )
            }),
         );
         let names = ["Networking.request", "@http", "headers"];
         report("host names", match ios::host_names(image, &names)[..] {
            [Some(request), Some(http), Some(headers)] => {
               Ok(format!(
                  "request {request}, @http {http}, headers {headers}"
               ))
            },
            ref numbers => Err(format!("{names:?} read as {numbers:?}")),
         });
         report(
            "access gate",
            locate::mobile::access_gate(ix)
               .map(|[first, second]| format!("{first:#x}, {second:#x}")),
         );
         report(
            "build expiry",
            locate::mobile::build_expiry(ix).map(|check| format!("{check:#x}")),
         );
      },
      Machine::Aarch64 | Machine::Arm => {},
   }
   if family == Family::Desktop && !macho && image.pdata.is_none() {
      report(
         "wayland frame",
         locate::wayland_frame(ix).map(|found| format!("{found:x?}")),
      );
      report(
         "primary display",
         locate::linux_primary_display(ix).map(|found| format!("{found:x?}")),
      );
   }
   for locator in LOCATORS
      .iter()
      .filter(|locator| locator.families.contains(&family))
   {
      report(locator.name, (locator.run)(ix));
   }
   if missed > 0 {
      return Err(misstep::Report::msg(format!(
         "{missed} locators missed this build"
      )));
   }
   Ok(())
}

fn dump(image: &Image<'_>, isa: Isa) -> misstep::Result<()> {
   match image.build_id {
      Some(id) => println!("{} build {id}", image.file_name()),
      None => println!("{} without a build ID", image.file_name()),
   }

   let registry = GatewayRegistry::locate(image)?;
   let mut sharing: HashMap<usize, Vec<&str>> = HashMap::new();
   for (_, entry) in registry.iter() {
      sharing.entry(entry.handler).or_default().push(&entry.name);
   }
   println!(
      "registry: {} events, {} handlers",
      registry.iter().count(),
      sharing.len()
   );

   for (_, entry) in registry.iter() {
      let shared = sharing[&entry.handler]
         .iter()
         .filter(|name| **name != entry.name)
         .collect::<Vec<&&str>>();

      let note = if shared.is_empty() {
         String::new()
      } else {
         format!(" shared with {shared:?}")
      };

      println!("   {:<40} {:#010x}{note}", entry.name, entry.handler);
   }
   if let Ok(http) = locate::http::http_transport(&Index::new(image, isa)) {
      let fmt_opt = |addr: Option<usize>| {
         addr.map_or_else(|| "none".to_owned(), |addr| format!("{addr:#010x}"))
      };
      println!(
         "http:     send={:#010x} ({} slots), poll={:#010x} ({} slots), alloc={}, dealloc={}",
         http.send_fn,
         http.send_slots.len(),
         http.poll_fn,
         http.poll_slots.len(),
         fmt_opt(http.host_alloc),
         fmt_opt(http.host_dealloc),
      );
   }
   Ok(())
}

struct Tools<'a> {
   image: &'a Image<'a>,
   base:  usize,
   /// Mach-O files are arm64, everything else sigscan reads as x86-64 here.
   arm64: bool,
}

impl Tools<'_> {
   /// The arm64 function holding `from`, with its outlined stubs inlined,
   /// from `from` to `to`: calls, immediates and the addresses `adrp`
   /// pairs load (with the bytes there when they read as text).
   fn flat(&self, from: usize, to: usize) {
      use phoenix_hook::arm64::Insn;
      use phoenix_sigs::index::{
         Native,
         Op,
      };
      let ix = Index::new(self.image, Isa::Aarch64);
      let func = match self.image.function_containing(from).map(|func| ix.func(func)) {
         Some(Ok(func)) => func,
         Some(Err(err)) => {
            println!("{err}");
            return;
         },
         None => {
            println!("{} is in no function", self.at(from));
            return;
         },
      };
      // An inlined stub's steps print at the call they replace, the
      // instruction after the last one of the function's own.
      let mut next = func.start;
      for step in func.flat_steps() {
         let site = if (func.start..func.end).contains(&step.at) {
            next = step.at + 4;
            step.at
         } else {
            next
         };
         if !(from..to).contains(&site) {
            continue;
         }
         let text = match (step.op, step.native) {
            (_, Native::Arm64(Insn::Adrp { .. })) => continue,
            (Op::Call(target), _) => format!("call {target:#x}"),
            (Op::Addr { reg, target }, _) => {
               let preview = self.image.read(target, 24).map_or_else(String::new, |bytes| {
                  String::from_utf8_lossy(bytes).replace(|c: char| c.is_control(), ".")
               });
               format!("x{reg} = {target:#x} \"{preview}\"")
            },
            (_, Native::Arm64(insn)) => format!("{insn:x?}"),
            (op, _) => format!("{op:x?}"),
         };
         println!("{site:#x}  {text}");
      }
   }

   /// Offline census only. Never installs hooks, edits code, or invokes a
   /// function in the target. A locator hit is not runtime/ABI validation.
   /// N1 offline capture only. Reuses our independent 2383 receiver
   /// evidence, relaxing branch displacements and omitting the state-field
   /// suffix. A hit is NOT a locator or evidence of live reachability.
   fn volume_native_crosswalk(&self) {
      use locate::volume_boost as vb;
      println!("volume-native-crosswalk revision 1; static PE only");
      let call = |site: usize| -> Option<usize> {
         let bytes = self.image.read(site, 5)?;
         if bytes[0] != 0xe8 { return None; }
         x86::call_target(self.image, bytes, site).map(|(_, target)| target)
      };
      let relative = |disp: usize| -> Option<usize> {
         let delta = i32::from_le_bytes(self.image.read(disp, 4)?.try_into().ok()?);
         disp.checked_add(4)?.checked_add_signed(delta as isize)
      };
      let scalar = |disp: usize| -> Option<(usize, f32)> {
         let at = relative(disp)?;
         Some((at, f32::from_le_bytes(self.image.read(at, 4)?.try_into().ok()?)))
      };
      match vb::locate(self.image) {
         Ok(ui) => {
            println!("UI inverse call: {}", self.at(ui.inverse_call));
            println!("UI inverse math: {}", self.at(ui.inverse_math));
            if let Some(wrapper) = call(ui.inverse_call) {
               println!("UI inverse wrapper:");
               self.dis(wrapper, 9);
            }
            println!("UI slider call: {}", self.at(ui.slider_call));
            // The existing UI locator validated the builder sequence:
            // movss xmm2,[rip+disp32], xorps xmm1,xmm1, call constructor.
            if let Some(disp) = ui.slider_call.checked_sub(7) {
               if let Some((at, value)) = scalar(disp) {
                  println!("UI slider cap literal: {} = {value}", self.at(at));
               }
            }
            if let Some((start, _)) = self.image.function_bounds(ui.slider_call) {
               println!("UI slider builder prefix:");
               self.dis(start, 100);
            }
         },
         Err(err) => println!("MISS UI locator: {err}"),
      }
      match vb::locate_gain_conversion(self.image) {
         Ok(site) => {
            println!("Gain conversion call: {}", self.at(site));
            if let Some(target) = call(site) {
               println!("Gain conversion leaf (existing locator verifies full 53 bytes):");
               self.dis(target, 12);
               for (offset, name) in [(20, "fallback"), (36, "upper raw cap"), (48, "divisor")] {
                  if let Some((at, value)) = scalar(target + offset) {
                     println!("conversion {name}: {} = {value}", self.at(at));
                  }
               }
            }
            if let Some((start, _)) = self.image.function_bounds(site) {
               println!("Gain conversion caller:");
               self.dis(start, 24);
            }
         },
         Err(err) => println!("MISS gain conversion locator: {err}"),
      }

      // Derived from our RECEIVER_CLAMP in volume_boost.rs. The relaxed
      // search retains the finite test, fallback and min/max operations.
      // No third-party signature or patch is imported.
      let pattern = Pattern::new(
         "3D FF FF 7F 7F 7E ?? F3 0F 10 35 ?? ?? ?? ?? EB ?? 0F 57 C9 F3 0F 5F C8 F3 0F 10 35 ?? ?? ?? ?? F3 0F 5D F1"
      );
      let hits = self.image.scan(pattern);
      println!("Receiver-shape raw matches: {}", hits.len());
      let mut candidates = Vec::new();
      for hit in hits {
         let Some((start, end)) = self.image.function_bounds(hit) else { continue };
         if hit.checked_add(36).is_none_or(|stop| stop > end) { continue; }
         let (Some((fallback, fv)), Some((cap, cv))) = (scalar(hit+11), scalar(hit+28)) else { continue };
         if fv.to_bits() != 100.0_f32.to_bits() || cv.to_bits() != 200.0_f32.to_bits() { continue; }
         candidates.push((hit, start, end, fallback, cap));
      }
      println!("Receiver-shape candidates with original 100/200 constants: {}", candidates.len());
      if candidates.len() > 8 {
         println!("CAPPED receiver candidates: first 8 shown, no uniqueness claim");
      }
      for (hit, start, end, fallback, cap) in candidates.into_iter().take(8) {
         println!("candidate {} in {} .. {} ({} bytes)", self.at(hit), self.at(start), self.at(end), end-start);
         println!("  fallback {} = 100; cap {} = 200", self.at(fallback), self.at(cap));
         println!("  clamp and following consumer:");
         self.dis(hit, 52);
         println!("  direct and pointer references to function entry:");
         self.refs(start, None);
      }
      println!("End crosswalk. No patch, hook, live invocation or compatibility verdict.");
   }

   /// Reference-build follow-up, not a locator or runtime patch.
   /// Decode the caller from its entry, then print only the aligned
   /// neighborhood of the observed call and the exact bounded consumers.
   fn volume_native_receiver(&self) -> misstep::Result<()> {
      let fail = |why: &str| misstep::Report::msg(why.to_owned());
      let at = |rva: usize| self.base + rva;
      let call = |site: usize| -> Option<usize> {
         let bytes = self.image.read(site, 5)?;
         if bytes[0] != 0xe8 { return None; }
         x86::call_target(self.image, bytes, site).map(|(_, target)| target)
      };
      let scalar_is = |disp: usize, target: usize, value: f32| -> bool {
         let Some(bytes) = self.image.read(disp, 4) else { return false };
         let Ok(bytes) = <[u8; 4]>::try_from(bytes) else { return false };
         let delta = i32::from_le_bytes(bytes);
         disp.checked_add(4).and_then(|next| next.checked_add_signed(delta as isize)) == Some(target)
            && self.image.read(target, 4) == Some(&value.to_le_bytes())
      };
      let receiver = at(0xd9bcf7a);
      let caller = at(0xe3cc9d7);
      let site = at(0xe3ce95e);
      let map = at(0xd9d83d3);
      let predicate = at(0xd9bd235);
      let task = at(0xd9f1bb5);
      if self.image.function_bounds(receiver) != Some((receiver, at(0xd9bd108)))
         || self.image.function_bounds(site).map(|(start, _)| start) != Some(caller)
         || call(site) != Some(receiver)
         || call(at(0xd9bd014)) != Some(map)
         || call(at(0xd9bd028)) != Some(predicate)
         || call(at(0xd9bd05f)) != Some(task)
         || !scalar_is(at(0xd9bcfd6), at(0x12ae7bb8), 100.0)
         || !scalar_is(at(0xd9bcfe7), at(0x12b18fc8), 200.0)
         || self.image.read(at(0xd9bd011), 3) != Some(&[0x0f,0x28,0xde])
         || self.image.read(at(0xd9bd04c), 6) != Some(&[0xf3,0x0f,0x11,0x74,0x24,0x20])
      {
         return Err(fail("2498 receiver reference bounds, operands or call edges differ"));
      }
      println!("volume-native-receiver revision 1; reference PE; static only");
      let decode = |root: usize, limit: usize| -> Option<Vec<x86::Line>> {
         let (start, end) = self.image.function_bounds(root)?;
         let size = end.checked_sub(start)?;
         if start != root || size == 0 || size > limit || !self.image.is_code(root) {
            return None;
         }
         let lines = x86::disasm(self.image.read(root, size)?, root, size);
         if lines.first()?.addr != root || lines.last().is_none_or(|line| line.addr + line.len != end)
            || lines.windows(2).any(|w| w[0].addr + w[0].len != w[1].addr)
         {
            return None;
         }
         Some(lines)
      };
      let lines = decode(caller, 65536).ok_or_else(|| fail("caller exact bounded decode unavailable"))?;
      let index = lines.iter().position(|line| line.addr == site && line.len == 5)
         .ok_or_else(|| fail("caller reference is not a decoded instruction"))?;
      println!("Caller {} decoded {} instructions; neighborhood only", self.at(caller), lines.len());
      for line in &lines[index.saturating_sub(32)..(index+33).min(lines.len())] {
         println!("   {}  {}", self.at(line.addr), line.text);
      }
      let mut missing = 0;
      for (root, label) in [
         (receiver, "receiver"), (map, "first post-clamp consumer"),
         (predicate, "conditional task predicate"), (task, "second post-clamp consumer"),
      ] {
         let Some(lines) = decode(root, 8192) else {
            println!("MISS {label}: {} bounds={:x?}; no unbounded preview", self.at(root),
               self.image.function_bounds(root));
            missing += 1;
            continue;
         };
         println!("{label}: {} complete linear decode, {} instructions, bounds={:x?}",
            self.at(root), lines.len(), self.image.function_bounds(root));
         for line in &lines {
            println!("   {}  {}", self.at(line.addr), line.text);
         }
         println!("Direct rel32 calls:");
         for line in &lines {
            if let Some(target) = call(line.addr).filter(|_| line.len == 5) {
               println!("   {} -> {} bounds={:x?}", self.at(line.addr), self.at(target),
                  self.image.function_bounds(target));
            }
         }
      }
      println!("End receiver capture; missing bounded roots={missing}. No runtime or patch verdict.");
      Ok(())
   }

   fn volume_check(&self) {
      use locate::volume_boost as vb;
      println!("volume-check revision 1; image base {:#x}", self.base);
      println!("Static PE evidence only; no runtime validation.");
      let report = |name: &str, found: Found<usize>| match found {
         Ok(at) => println!("ok    {name}: {}", self.at(at)),
         Err(err) => println!("MISS  {name}: {err}"),
      };
      match vb::locate(self.image) {
         Ok(found) => {
            println!("ok    ui inverse: {}", self.at(found.inverse_call));
            println!("      ui inverse math: {}", self.at(found.inverse_math));
            println!("      ui slider: {}", self.at(found.slider_call));
         },
         Err(err) => println!("MISS  ui: {err}"),
      }
      report("forward", vb::locate_forward_trace(self.image));
      report("user operation", vb::locate_user_trace(self.image));
      report("stream operation", vb::locate_stream_trace(self.image));
      report("audio handoff", vb::locate_audio_probe(self.image));
      match vb::locate_gain_conversion(self.image) {
         Ok(site) => {
            println!("ok    gain conversion: {}", self.at(site));
            report("gain command", vb::locate_gain_command(self.image, site));
         },
         Err(err) => println!("MISS  gain conversion: {err}"),
      }
      match vb::locate_participant_gain_calls(self.image) {
         Ok(found) => {
            println!("ok    participant update: {}", self.at(found.update));
            println!("      participant replay: {}", self.at(found.replay));
            println!("      gain leaf: {}", self.at(found.leaf));
            if let Some((start, _)) = self.image.function_bounds(found.update) {
               println!("Participant dispatcher entry:");
               self.dis(start, 48);
               println!("Participant dispatcher references:");
               self.refs(start, None);
            }
            println!("Update site:");
            self.dis(found.update, 12);
            println!("Replay site:");
            self.dis(found.replay, 12);
            println!("Gain leaf:");
            self.dis(found.leaf, 7);
         },
         Err(err) => println!("MISS  participant gain calls: {err}"),
      }
      // Independent, exact old-build anchors distinguish a moved path
      // from a changed encoding. Raw matches are NEVER accepted locators.
      for (name, pattern) in [
         ("gain leaf", Pattern::new("0F 57 C0 F3 0F 5F C8 F3 0F 11 89 A0 02 00 00 F3 0F 59 89 A4 02 00 00 F3 0F 11 89 98 02 00 00 C3")),
         ("update cap", Pattern::new("66 0F EF C0 F3 0F 5F C6 F3 0F 10 35 ?? ?? ?? ?? F3 0F 5D F0 F3 0F 11 B6 44 FE FF FF 48 83 BE C0 FE FF FF 00")),
         ("update lookup/send", Pattern::new("48 85 C0 74 ?? 48 8B 08 48 83 C1 40 0F 28 CE E8 ?? ?? ?? ?? 90")),
         ("replay", Pattern::new("F3 0F 5F 85 84 02 00 00 48 8B 0B F3 0F 10 0D ?? ?? ?? ?? F3 0F 5D C8 48 83 C1 40 E8 ?? ?? ?? ?? 90")),
         ("dispatcher caller", Pattern::new("48 89 4C 24 28 48 89 44 24 20 48 8D 8D D0 EB 00 00 ?? ?? ?? ?? ?? ?? ?? ?? ?? E8 ?? ?? ?? ??")),
      ] {
         let hits = self.image.scan(pattern);
         println!("raw anchor {name}: {} matches (showing at most 4)", hits.len());
         for &hit in hits.iter().take(4) {
            self.dis(hit, 20);
         }
         if name == "gain leaf" && hits.len() == 1 {
            println!("Exact leaf references (candidate callers only):");
            self.refs(hits[0], None);
         }
      }
      println!("End volume-check. MISS and raw matches require review; no compatibility verdict.");
   }

   /// Build-2498 evidence capture, not a locator or runtime compatibility
   /// verdict. Read the file only, and reject mismatched known call edges.
   fn volume_scope_capture(&self) -> misstep::Result<()> {
      let at = |rva: usize| self.base + rva;
      let leaf = at(0xfc47640);
      let update = at(0xcda71e9);
      let replay = at(0xcda8e06);
      let lookup = at(0xcda71d4);
      let lookup_fn = at(0xfc9faf0);
      let dispatch = at(0xcda4590);
      let end = at(0xcdac9d3);
      let call = |site: usize| -> Option<usize> {
         let bytes = self.image.read(site, 5)?;
         if bytes[0] != 0xe8 { return None; }
         let delta = i32::from_le_bytes(bytes[1..5].try_into().ok()?);
         site.checked_add(5)?.checked_add_signed(delta as isize)
      };
      let leaf_pattern = Pattern::new("0F 57 C0 F3 0F 5F C8 F3 0F 11 89 A0 02 00 00 F3 0F 59 89 A4 02 00 00 F3 0F 11 89 98 02 00 00 C3");
      if self.image.scan(leaf_pattern).as_slice() != [leaf]
         || call(update) != Some(leaf) || call(replay) != Some(leaf)
         || call(lookup) != Some(lookup_fn)
         || self.image.function_bounds(update) != Some((dispatch,end))
         || self.image.function_bounds(replay) != Some((dispatch,end))
         || self.image.function_bounds(lookup) != Some((dispatch,end))
      {
         return Err(misstep::Report::msg("2498 scope evidence differs; stop"));
      }
      println!("volume-scope-capture revision 1; image base {:#x}", self.base);
      println!("Exact leaf and three call edges validated; no hooks or execution.");
      let cap = at(0x12ae7ea0);
      match self.image.read(cap,4).and_then(|b| <[u8;4]>::try_from(b).ok()) {
         Some(bytes) => println!("Update cap literal: {} bits {:08x} value {:?}", self.at(cap), u32::from_le_bytes(bytes), f32::from_le_bytes(bytes)),
         None => println!("MISS update cap literal"),
      }
      println!("Full dispatcher body ({} bytes):",end-dispatch);
      // One byte per possible instruction is an upper bound for x86.
      self.dis(dispatch,end-dispatch);
      println!("Lookup function:");
      if let Some((start,stop)) = self.image.function_bounds(lookup_fn) {
         if start == lookup_fn && stop > start && stop-start <= 65536 {
            self.dis(start,stop-start);
         } else {
            println!("MISS bounded lookup entry; showing first 100 instructions");
            self.dis(lookup_fn,100);
         }
      } else {
         println!("MISS lookup unwind bounds; showing first 100 instructions");
         self.dis(lookup_fn,100);
      }
      println!("Dispatcher references:");
      self.refs(dispatch,None);
      let refs = x86::code_refs(self.image,dispatch..dispatch+1);
      let direct: Vec<_> = refs.iter().filter(|r| call(r.line.addr)==Some(dispatch)).collect();
      println!("Direct dispatcher calls: {} (showing at most 16 contexts)",direct.len());
      for r in direct.into_iter().take(16) {
         let site=r.line.addr;
         println!("Caller context at {}",self.at(site));
         let Some((start,stop))=self.image.function_bounds(site) else {
            println!("MISS caller bounds"); continue;
         };
         println!("Caller bounds: {} .. {}",self.at(start),self.at(stop));
         let Some(limit)=site.checked_add(5).map(|p| p.min(stop)) else { continue; };
         let Some(size)=limit.checked_sub(start).filter(|n| *n>0 && *n<=262144) else {
            println!("MISS bounded caller prefix"); continue;
         };
         let Some(bytes)=self.image.read(start,size) else {
            println!("MISS caller bytes"); continue;
         };
         let lines=x86::disasm(bytes,start,size);
         if lines.last().map(|l| l.addr)!=Some(site) {
            println!("MISS linear decode did not reach exact call"); continue;
         }
         for line in lines.iter().skip(lines.len().saturating_sub(48)) {
            println!("   {}  {}",self.at(line.addr),line.text);
         }
         if site+5<stop { self.dis(site+5,16); }
      }
      println!("Gain conversion / command candidate:");
      if let Ok(site)=locate::volume_boost::locate_gain_conversion(self.image) {
         if let Some((start,stop))=self.image.function_bounds(site) {
            if stop>start && stop-start<=65536 { self.dis(start,stop-start); }
         }
         // The existing conversion locator proves an E9 tail at +24
         // relative to the conversion CALL. Validate before decoding.
         let jump=site+24;
         if let Some(bytes)=self.image.read(jump,5) {
            if bytes[0]==0xe9 {
               let delta=i32::from_le_bytes(bytes[1..5].try_into().expect("five-byte jump"));
               if let Some(target)=jump.checked_add(5).and_then(|p| p.checked_add_signed(delta as isize)) {
                  println!("Conversion tail candidate: {}",self.at(target));
                  if let Some((start,stop))=self.image.function_bounds(target) {
                     if start==target && stop>start && stop-start<=65536 {
                        self.dis(start,stop-start);
                     } else { println!("MISS bounded command entry"); }
                  } else { println!("MISS command bounds"); }
               }
            } else { println!("MISS conversion tail encoding"); }
         }
      }
      println!("End capture; tag table, key layout, replay and ABI require review.");
      Ok(())
   }

   /// Small offline report for the new structural evidence locator. Include
   /// exact bytes from the known 2498 reference when a signature misses.
   fn volume_scope_locate(&self) -> misstep::Result<()> {
      println!("volume-scope-locate revision 1; static evidence only");
      let at=|rva:usize| self.base+rva;
      // This reference table is a capture aid, not used to select a hook.
      let table=at(0x17c2d7f8);
      for index in 0..21 {
         if let Some(bytes)=self.image.read(table+index*4,4) {
            let delta=i32::from_le_bytes(bytes.try_into().expect("four-byte table entry"));
            if let Some(target)=table.checked_add_signed(delta as isize) {
               println!("reference table index {index}: {}",self.at(target));
               if index==5 || index==7 { self.dis(target,16); }
            }
         }
      }
      for (name,rva,len) in [
         ("dispatcher entry",0xcda4590,144),
         ("update branch",0xcda566a,64),
         ("update block",0xcda71a2,90),
         ("replay block",0xcda8dc7,89),
         ("lookup entry",0xfc9faf0,64),
         ("lookup return",0xfc9fc07,20),
         ("caller",0xcd3f6c0,100),
      ] {
         if let Some(bytes)=self.image.read(at(rva),len) {
            println!("reference {name} {}: {:02x?}",self.at(at(rva)),bytes);
         }
      }
      let found=locate::volume_boost::locate_scope_evidence_2498(self.image)
         .map_err(misstep::Report::msg)?;
      for (name,addr) in [
         ("dispatcher",found.dispatcher),("dispatcher call",found.dispatcher_call),
         ("lookup",found.lookup),("lookup function",found.lookup_fn),
         ("update",found.update),("replay lookup",found.replay_lookup),
         ("replay",found.replay),("leaf",found.leaf),("table",found.table),
         ("tag11",found.tag11_branch),("tag9 candidate",found.tag9_branch),
         ("cap",found.update_cap),
      ] {
         println!("ok    {name}: {}",self.at(addr));
      }
      println!("Static locator passed; no runtime/ABI certification. Tag9 reachability not established.");
      Ok(())
   }

   /// Inspect the same {name, len, fn} command rows used by the existing
   /// commands locator. Never invoke a command or infer its JSON schema.
   fn volume_command_census(&self) -> misstep::Result<()> {
      use std::collections::{BTreeMap, BTreeSet};
      println!("volume-command-census revision 1; static PE only");
      let row = |at: usize| -> Option<(String, usize)> {
         let ptr = self.image.read_usize(at)?;
         let len = self.image.read_usize(at.checked_add(8)?)?;
         let entry = self.image.read_usize(at.checked_add(16)?)?;
         if !(1..=128).contains(&len) || !self.image.is_code(entry) {
            return None;
         }
         let bytes = self.image.read(ptr,len)?;
         if !bytes[0].is_ascii_lowercase()
            || !bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b==b'_') {
            return None;
         }
         if self.image.function_bounds(entry).map(|(start,_)| start)!=Some(entry) {
            return None;
         }
         Some((std::str::from_utf8(bytes).ok()?.to_owned(),entry))
      };
      let rows_named = |name: &str| -> Vec<usize> {
         let mut rows = Vec::new();
         for at in self.image.find_data(name.as_bytes()) {
            for ptr in self.image.pointers_to(at) {
               if row(ptr).is_some_and(|(actual,_)| actual==name) {
                  rows.push(ptr);
               }
            }
         }
         rows.sort_unstable();
         rows.dedup();
         rows
      };
      let mut anchors=BTreeSet::new();
      for name in ["get_pending_reply","set_pending_reply","get_state"] {
         let found=rows_named(name);
         println!("control {name}: {} validated rows",found.len());
         for addr in found {
            println!("   {}",self.at(addr));
            anchors.insert(addr);
         }
      }
      if anchors.is_empty() {
         return Err(misstep::Report::msg("no validated command registry anchors; negative census not interpretable"));
      }
      let mut rows=BTreeMap::new();
      for anchor in anchors {
         let mut lo=anchor;
         let mut hi=anchor;
         let mut clipped=false;
         for direction in [-1isize,1] {
            for i in 0..=2048isize {
               let Some(addr)=anchor.checked_add_signed(direction*i*24) else { break; };
               let Some(value)=row(addr) else { break; };
               rows.insert(addr,value);
               lo=lo.min(addr);
               hi=hi.max(addr);
               if i==2048 { clipped=true; }
            }
         }
         println!("anchor {}: contiguous validated rows {} .. {}; capped={clipped}",
            self.at(anchor),self.at(lo),self.at(hi));
      }
      println!("Total distinct contiguous rows: {}",rows.len());
      // Search exact candidate names independently of contiguous table runs.
      // These are hypotheses, not a list of supported command names.
      for name in ["set_user_volume","set_local_volume","set_stream_volume",
         "set_user_mute","set_local_mute","set_participant_gain"] {
         let found=rows_named(name);
         println!("exact candidate {name}: {} validated rows",found.len());
         for addr in found {
            if let Some(value)=row(addr) { rows.insert(addr,value); }
         }
      }
      let relevant=|name:&str| ["voice","volume","mute","audio","gain","stream","deafen"]
         .iter().any(|needle| name.contains(*needle));
      let mut entries=BTreeMap::<usize,String>::new();
      for (addr,(name,entry)) in rows {
         if relevant(&name) {
            println!("candidate {name}: row {} entry {}",self.at(addr),self.at(entry));
            if name.contains("volume") || name.contains("gain") || name.contains("mute") {
               entries.entry(entry).or_insert(name);
            }
         }
      }
      println!("Distinct volume/gain/mute entries: {}; showing at most 16 entry bodies",entries.len());
      for (entry,name) in entries.into_iter().take(16) {
         println!("Entry {name}:");
         self.dis(entry,80);
      }
      println!("End census. Missing rows do not prove absence from every registry; validation is limited to the known row shape and bounded contiguous runs. No schema, locality, scheduling or runtime behavior established.");
      Ok(())
   }

   /// Follow the two previously observed command rows to their actual
   /// Future::poll functions. All addresses below are reference capture
   /// anchors, not runtime locators. No command execution.
   fn volume_command_detail(&self) -> misstep::Result<()> {
      use std::collections::{BTreeMap, BTreeSet};
      let fail = |why: &str| misstep::Report::msg(why.to_owned());
      let at = |rva: usize| self.base + rva;
      let mut polls = BTreeSet::new();
      let mut names = BTreeSet::new();
      let mut entries = Vec::new();
      // Verify both exact row names, entry boundaries, decoded vtable load,
      // and the size/alignment of the actual boxed future before traversal.
      for (row_rva,entry_rva,table_rva) in [
         (0x1705ab60,0xa6c9770,0x17042208),
         (0x170ad030,0xab1e010,0x170b4268),
      ] {
         let row=at(row_rva);
         let entry=at(entry_rva);
         let vtable=at(table_rva);
         let name=self.image.read_usize(row).ok_or_else(|| fail("missing name pointer"))?;
         if self.image.read_usize(row+8)!=Some(b"set_local_volume".len())
            || self.image.read(name,b"set_local_volume".len())!=Some(b"set_local_volume".as_slice())
            || self.image.read_usize(row+16)!=Some(entry)
            || self.image.function_bounds(entry)!=Some((entry,entry+0x5b))
         {
            return Err(fail("reference command row or entry differs"));
         }
         let code=self.image.read(entry,0x5b).ok_or_else(|| fail("missing entry body"))?;
         let lines=x86::disasm(code,entry,0x5b);
         if !lines.iter().any(|line| line.addr==entry+0x49
               && line.target==Some(vtable)
               && code.get(0x49..0x4c)==Some(&[0x48,0x8d,0x15]))
            || self.image.read_usize(vtable+8)!=Some(0x58)
            || self.image.read_usize(vtable+16)!=Some(8)
         {
            return Err(fail("future vtable or layout differs"));
         }
         let poll=self.image.read_usize(vtable+24).ok_or_else(|| fail("missing poll slot"))?;
         let (start,end)=self.image.function_bounds(poll).ok_or_else(|| fail("missing poll bounds"))?;
         if start!=poll || end<=start || end-start>65536 || !self.image.is_code(poll) {
            return Err(fail("poll entry or bounded size differs"));
         }
         names.insert(name);
         polls.insert(poll);
         entries.push((row,entry,vtable,poll,end));
      }
      println!("volume-command-detail revision 1; reference PE; static only");
      for (row,entry,vtable,poll,end) in entries {
         println!("Validated row {} entry {} future {} poll {} ({} bytes)",
            self.at(row),self.at(entry),self.at(vtable),self.at(poll),end-poll);
         println!("Neighboring candidate rows (not a complete registry):");
         for i in -8isize..=8 {
            let Some(r)=row.checked_add_signed(i*24) else { continue; };
            let Some(ptr)=self.image.read_usize(r) else { continue; };
            let Some(len)=self.image.read_usize(r+8) else { continue; };
            let Some(target)=self.image.read_usize(r+16) else { continue; };
            if !(1..=128).contains(&len) || !self.image.is_code(target) { continue; }
            let Some(bytes)=self.image.read(ptr,len) else { continue; };
            if bytes[0].is_ascii_lowercase()
               && bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b==b'_') {
               println!("   {} {:?} -> {}",self.at(r),String::from_utf8_lossy(bytes),self.at(target));
            }
         }
      }
      // Exact-length data previews are not available for every RIP-relative
      // address. Keep bounded raw previews and distinguish them from strings.
      let capture = |root: usize, limit: usize| -> Option<Vec<x86::Line>> {
         let (start,end)=self.image.function_bounds(root)?;
         if start!=root || end<=start || end-start>limit { return None; }
         let bytes=self.image.read(start,end-start)?;
         let lines=x86::disasm(bytes,start,bytes.len());
         println!("Body {} .. {}: {} bytes, {} decoded instructions, complete={}",
            self.at(start),self.at(end),bytes.len(),lines.len(),
            lines.last().is_some_and(|l| l.addr+l.len==end));
         for line in &lines {
            println!("   {}  {}",self.at(line.addr),line.text);
         }
         Some(lines)
      };
      let previews = |lines: &[x86::Line]| {
         let data: BTreeSet<_>=lines.iter().filter_map(|l| l.target)
            .filter(|&t| t>=self.base && !self.image.is_code(t)).collect();
         println!("RIP-relative non-code references: {} (at most 96)",data.len());
         for target in data.into_iter().take(96) {
            let Some(bytes)=self.image.read(target,96).or_else(|| self.image.read(target,16)) else { continue; };
            let ascii:String=bytes.iter().map(|&b| if b.is_ascii_graphic() || b==b' ' { char::from(b) } else { '.' }).collect();
            println!("   {} raw {:02x?} ascii {:?}",self.at(target),bytes,ascii);
         }
      };
      let mut callees=BTreeMap::<usize,usize>::new();
      for poll in polls {
         println!("Full poll body:");
         let lines=capture(poll,65536).ok_or_else(|| fail("poll body unavailable"))?;
         previews(&lines);
         println!("Poll direct calls:");
         for line in &lines {
            if let Some((_,target))=self.image.read(line.addr,line.len)
               .and_then(|bytes| x86::call_target(self.image,bytes,line.addr))
               .filter(|&(_,t)| self.image.is_code(t)) {
               let size=self.image.function_bounds(target)
                  .filter(|&(start,end)| start==target && end>start)
                  .map_or(0,|(start,end)| end-start);
               println!("   {} -> {} ({} bytes)",self.at(line.addr),self.at(target),size);
               callees.insert(target,size);
            }
         }
      }
      // Capture bounded immediate callees with a RIP-relative literal
      // mentioning a plausible volume/schema field. No recursive traversal.
      let mut candidates=Vec::new();
      for (target,size) in callees {
         if size==0 || size>16384 { continue; }
         let Some(bytes)=self.image.read(target,size) else { continue; };
         let lines=x86::disasm(bytes,target,size);
         let interesting=lines.iter().filter_map(|l| l.target)
            .filter(|&t| t>=self.base && !self.image.is_code(t))
            .filter_map(|t| self.image.read(t,128))
            .any(|data| [b"volume".as_slice(),b"user_id".as_slice(),b"stream".as_slice(),b"voice".as_slice(),b"missing field".as_slice()]
               .iter().any(|needle| data.windows(needle.len()).any(|w| w==*needle)));
         if interesting { candidates.push(target); }
      }
      println!("Literal-selected direct callees: {} (showing at most 8)",candidates.len());
      for target in candidates.into_iter().take(8) {
         if let Some(lines)=capture(target,16384) { previews(&lines); }
      }
      for name in names {
         let loads=x86::literal_loads(self.image,name);
         println!("Command-name literal references {}: {} (at most 16)",self.at(name),loads.len());
         for load in loads.iter().take(16) { self.print_site(load); }
      }
      println!("End detail. Static evidence only; JSON fields, locality and first-poll completion still require review.");
      Ok(())
   }

   /// Reference-build offline evidence. Capture the explicit handler even
   /// if it has no unwind entry, and the complementary getter's future.
   fn volume_command_path(&self, core_only: bool) -> misstep::Result<()> {
      use std::collections::BTreeSet;
      let fail=|why:&str| misstep::Report::msg(why.to_owned());
      let at=|rva:usize| self.base+rva;
      let setter=at(0xafb3e30);
      let user=at(0xa769415);
      let volume=at(0xa77250e);
      let call=|site:usize| -> Option<usize> {
         let bytes=self.image.read(site,5)?;
         if bytes[0]!=0xe8 {return None;}
         x86::call_target(self.image,bytes,site).map(|(_,target)|target)
      };
      for (poll, user_call, volume_call, setter_call, user_str, volume_str) in [
         (0xa4e88b0,0xa4e88fd,0xa4e8927,0xa4e899f,0x17013415,0x170148a1),
         (0xa91a9a0,0xa91a9ed,0xa91aa17,0xa91aa8f,0x1706b7a3,0x1706a3c2),
      ] {
         if self.image.function_bounds(at(poll))!=Some((at(poll),at(poll)+300)
         ) || call(at(user_call))!=Some(user)
            || call(at(volume_call))!=Some(volume)
            || call(at(setter_call))!=Some(setter)
            || self.image.read(at(user_str),7)!=Some(b"user_id".as_slice())
            || self.image.read(at(volume_str),6)!=Some(b"volume".as_slice())
         {
            return Err(fail("reference poll or call/field anchors differ"));
         }
      }
      println!("{} revision 1; reference PE; static only",
         if core_only {"volume-command-core"} else {"volume-command-path"});
      let capture=|root:usize, label:&str| -> Option<Vec<x86::Line>> {
         if !self.image.is_code(root) {
            println!("MISS {label}: target is not code");
            return None;
         }
         let bounds=self.image.function_bounds(root);
         let exact=bounds.filter(|&(start,end)|start==root && end>start && end-start<=65536);
         let size=exact.map(|(start,end)|end-start).unwrap_or_else(|| {
            let available=self.image.segments.iter().find(|seg|seg.contains(root))
               .map_or(0,|seg|seg.addr+seg.bytes.len()-root);
            bounds.filter(|&(_,end)|end>root).map_or(available,|(_,end)|available.min(end-root)).min(512)
         });
         if size==0 {println!("MISS {label}: no bounded bytes");return None;}
         let bytes=self.image.read(root,size)?;
         let lines=x86::disasm(bytes,root,if exact.is_some(){size}else{128});
         println!("{label}: {} bounds={bounds:x?} capture_bytes={size} decoded={} complete={}",
            self.at(root),lines.len(),exact.is_some_and(|(_,end)|lines.last().is_some_and(|l|l.addr+l.len==end)));
         if exact.is_none() {
            println!("   UNBOUNDED ENTRY PREVIEW: may include neighboring code; no inferred function end.");
         }
         for line in &lines {
            println!("   {}  {}",self.at(line.addr),line.text);
         }
         let data:BTreeSet<_>=lines.iter().filter_map(|l|l.target)
            .filter(|&t|t>=self.base && !self.image.is_code(t)).collect();
         println!("Data references: {} (at most 48)",data.len());
         for target in data.into_iter().take(48) {
            if let Some(bytes)=self.image.read(target,64).or_else(||self.image.read(target,8)) {
               let ascii:String=bytes.iter().map(|&b|if b.is_ascii_graphic()||b==b' ' {char::from(b)}else{'.'}).collect();
               println!("   {} raw {:02x?} ascii {:?}",self.at(target),bytes,ascii);
            }
         }
         println!("Direct call candidates:");
         for line in &lines {
            if let Some((_,target))=self.image.read(line.addr,line.len)
               .and_then(|bytes|x86::call_target(self.image,bytes,line.addr))
               .filter(|&(_,t)|self.image.is_code(t)) {
               println!("   {} -> {} bounds={:x?}",self.at(line.addr),self.at(target),self.image.function_bounds(target));
            }
         }
         Some(lines)
      };
      if core_only {
         // The first capture proved this is an argument-shuffling thunk,
         // not an entry jmp. Verify the decoded instruction boundary and
         // its explicit tail target, excluding neighboring functions.
         let body=at(0xafb5470);
         let getter=at(0xafb3260);
         let id_scalar=at(0xcb335b0);
         let volume_scalar=at(0xa7600ae);
         let field_lookup=at(0xba52aa0);
         let bytes=self.image.read(setter,13).ok_or_else(||fail("missing setter thunk"))?;
         let lines=x86::disasm(bytes,setter,4);
         if lines.len()!=4 || lines[3].addr!=setter+8 || lines[3].len!=5
            || x86::jump_target(self.image,&bytes[8..],setter+8)!=Some(body)
            || call(at(0xa76944f))!=Some(id_scalar)
            || call(at(0xa772556))!=Some(volume_scalar)
            || call(at(0xa76943c))!=Some(field_lookup)
            || call(at(0xa77253c))!=Some(field_lookup)
            || call(at(0xa4e8ad8))!=Some(getter)
            || call(at(0xa91abc8))!=Some(getter)
         {
            return Err(fail("reference thunk or scalar/getter edges differ"));
         }
         println!("Validated setter thunk:");
         for line in &lines {println!("   {}  {}",self.at(line.addr),line.text);}
         let roots=[
            (body,"local volume setter core"),
            (getter,"local volume getter core"),
            (id_scalar,"user_id scalar conversion"),
            (volume_scalar,"volume scalar conversion"),
            (field_lookup,"shared field lookup"),
         ];
         for (root,label) in roots {
            let _=capture(root,label).ok_or_else(||fail("core capture unavailable"))?;
         }
         println!("End core capture. No requests executed; runtime account, transport and reapply remain untested.");
         return Ok(());
      }
      let mut seen=BTreeSet::new();
      for (root,label) in [(user,"user_id parser"),(volume,"volume parser"),(setter,"shared volume handler")] {
         let mut target=root;
         for depth in 0..=3 {
            if !seen.insert(target) {break;}
            let Some(lines)=capture(target,label) else {break;};
            // Follow only a decoded direct/slot jump at entry. Do not
            // traverse calls discovered in unbounded previews.
            let Some(first)=lines.first() else {break;};
            let next=self.image.read(first.addr,first.len)
               .and_then(|bytes|x86::jump_target(self.image,bytes,first.addr))
               .filter(|&t|self.image.is_code(t));
            let Some(next)=next else {break;};
            println!("Entry jump {depth}: {} -> {}",self.at(target),self.at(next));
            if depth==3 {println!("Entry jump depth capped");break;}
            target=next;
         }
      }
      for (row,entry) in [(0x1705ab78,0xa6c97f0),(0x170ad048,0xab1e090)] {
         let row=at(row);
         let entry=at(entry);
         let ptr=self.image.read_usize(row).ok_or_else(||fail("getter name pointer"))?;
         if self.image.read_usize(row+8)!=Some(b"local_volume".len())
            || self.image.read(ptr,b"local_volume".len())!=Some(b"local_volume".as_slice())
            || self.image.read_usize(row+16)!=Some(entry) {
            return Err(fail("getter registry row differs"));
         }
         let (start,end)=self.image.function_bounds(entry).ok_or_else(||fail("getter entry bounds"))?;
         if start!=entry || end<=start || end-start>1024 {return Err(fail("getter entry size differs"));}
         let lines=capture(entry,"local_volume constructor").ok_or_else(||fail("getter entry capture"))?;
         let mut candidates=BTreeSet::new();
         for line in &lines {
            if self.image.read(line.addr,3)!=Some(&[0x48,0x8d,0x15]) {continue;}
            let Some(table)=line.target else {continue;};
            if self.image.is_code(table) {continue;}
            let (Some(size),Some(align),Some(poll))=(self.image.read_usize(table+8),
               self.image.read_usize(table+16),self.image.read_usize(table+24)) else {continue;};
            if !(1..=4096).contains(&size)||!align.is_power_of_two()||align>64
               || !self.image.is_code(poll)
               || !self.image.function_bounds(poll).is_some_and(|(start,end)|start==poll&&end>start&&end-start<=65536) {
               continue;
            }
            println!("Getter future candidate {} size={size:#x} align={align} poll {}",self.at(table),self.at(poll));
            candidates.insert((table,poll));
         }
         if candidates.len()!=1 {
            println!("MISS unique getter vtable: {} candidates",candidates.len());
            continue;
         }
         let (_,poll)=*candidates.iter().next().expect("unique candidate");
         if seen.insert(poll) {
            let _=capture(poll,"local_volume poll");
         }
      }
      println!("End path capture. No requests executed. Bounds, JSON scalar types, units, account and reapply semantics need review.");
      Ok(())
   }

   fn at(&self, addr: usize) -> String {
      format!("{addr:#x} (rva {:#x})", addr - self.base)
   }

   fn strings(&self, text: &str) -> misstep::Result<()> {
      let found = self.image.find_bytes(text.as_bytes());
      if found.is_empty() {
         return Err(misstep::Report::msg(format!("{text:?} is not in the file")));
      }
      if self.arm64 {
         for at in found.into_iter().take(16) {
            println!("{text:?} at {}", self.at(at));
            // Rust packs string literals together, so a load may start earlier.
            self.print_arm64_refs(at.saturating_sub(0x40)..at + 1);
         }
         return Ok(());
      }
      for at in found.into_iter().take(16) {
         println!("{text:?} at {}", self.at(at));
         let loads = x86::literal_loads(self.image, at);
         match loads.first().and_then(|load| load.line.target) {
            None => println!("   no code loads it"),
            Some(start) if start != at => {
               println!("   literal starts {} bytes earlier", at - start);
            },
            Some(_) => {},
         }
         for load in loads.iter().take(32) {
            self.print_site(load);
         }
      }
      Ok(())
   }

   fn scan(&self, pattern: &str) -> misstep::Result<()> {
      let pattern = Pattern::leak(pattern.to_owned()).context(USAGE)?;
      let found = self.image.scan(pattern);
      println!("{} matches", found.len());
      for at in found.into_iter().take(64) {
         let function = self
            .image
            .function_bounds(at)
            .map(|(start, _)| format!("  in fn {} +{:#x}", self.at(start), at - start));
         println!("   {}{}", self.at(at), function.unwrap_or_default());
      }
      Ok(())
   }

   fn print_arm64_refs(&self, targets: std::ops::Range<usize>) {
      let refs = arm64::code_refs(self.image, std::slice::from_ref(&targets));
      if refs.is_empty() {
         println!("   no code loads it");
      }
      for (site, target) in refs.into_iter().take(64) {
         let function = self
            .image
            .function_bounds(site)
            .map(|(start, _)| format!("   in fn {} +{:#x}", self.at(start), site - start));
         println!(
            "   {} -> {}{}",
            self.at(site),
            self.at(target),
            function.unwrap_or_default()
         );
      }
   }

   fn refs(&self, target: usize, end: Option<usize>) {
      let end = end.unwrap_or(target + 1);
      if self.arm64 {
         self.print_arm64_refs(target..end);
         for pointer in self.image.pointers_to(target).into_iter().take(64) {
            println!("   pointer at {}", self.at(pointer));
         }
         return;
      }
      let code = x86::code_refs(self.image, target..end);
      let pointers = self.image.pointers_to(target);
      println!(
         "{}: {} code refs, {} pointers",
         self.at(target),
         code.len(),
         pointers.len()
      );
      for site in code.iter().take(64) {
         self.print_site(site);
      }
      for pointer in pointers.into_iter().take(64) {
         println!("   pointer at {}", self.at(pointer));
      }
   }

   fn print_site(&self, site: &x86::CodeRef) {
      println!(
         "   {}  {}   in fn {} +{:#x}",
         self.at(site.line.addr),
         site.line.text,
         self.at(site.function),
         site.line.addr - site.function
      );
   }

   fn dis(&self, addr: usize, count: usize) {
      let mapped = self
         .image
         .segments
         .iter()
         .find(|segment| segment.contains(addr))
         .map_or(0, |segment| segment.addr + segment.bytes.len() - addr);
      let Some(code) = self
         .image
         .read(addr, mapped.min(16 * count))
         .filter(|code| !code.is_empty())
      else {
         println!("{} is not mapped", self.at(addr));
         return;
      };
      let end = match self.image.function_bounds(addr) {
         Some((start, end)) => {
            println!("fn {} .. {:#x}, {} bytes", self.at(start), end, end - start);
            end
         },
         None => usize::MAX,
      };
      if self.arm64 {
         for (at, text) in arm64::disasm(code, addr, count) {
            if at >= end {
               println!("   -- end of function --");
               break;
            }
            println!("   {}  {text}", self.at(at));
         }
         return;
      }
      for line in x86::disasm(code, addr, count) {
         if line.addr >= end {
            println!("   -- end of function --");
            break;
         }
         // Calls and jumps through a pointer slot, as ELF builds make them,
         // print where the slot points.
         let bytes = &code[line.addr - addr..];
         let through = match bytes {
            [0xFF, 0x15, ..] => x86::call_target(self.image, bytes, line.addr).map(|(_, to)| to),
            [0xFF, 0x25, ..] => x86::jump_target(self.image, bytes, line.addr),
            _ => None,
         };
         match through {
            Some(to) => println!("   {}  {}   -> {to:#x}", self.at(line.addr), line.text),
            None => println!("   {}  {}", self.at(line.addr), line.text),
         }
      }
   }
}

fn modal_line(found: &locate::modal::Modal) -> String {
   format!(
      "overlay {:#x} ({} args), push {:#x}, new {:#x}, into_any {:#x}, child {:#x}, footer {:#x}, \
       div_id {:#x}, {:x?}, {:x?}",
      found.overlay_render,
      found.overlay_args,
      found.vec_push_any,
      found.modal_new,
      found.modal_into_any,
      found.modal_child_div,
      found.modal_footer_button,
      found.div_id,
      found.dismiss,
      found.layout,
   )
}
