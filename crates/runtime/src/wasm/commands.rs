//! Slash commands wasm plugins register with `commands.register`,
//! `commands.declare` and `commands.declare-command`.
//!
//! One declared with `declare-command` runs through `invocations-handler.run`
//! when the plugin exports it, one declared with `declare` through
//! `arguments-handler.run` first, and either falls back on the other, then on
//! `commands-handler.run` with the values as one line.
//!
//! A command is run by name, and a name may carry a subcommand's path after
//! the command's, like `notes config show`, as desktop lists each leaf.
//!
//! An option marked `autocomplete`, or a parameter marked with
//! `command.suggest`, asks `option-suggestions-handler.suggest` or else
//! `suggestions-handler.suggest` for values as it is typed.

use std::{
   sync::{
      Mutex,
      Weak,
      mpsc,
   },
   time::Duration,
};

use wasmtime::component::Resource;

use crate::{
   CommandOutcome,
   CommandRefusal,
   IconSpec,
   WasmCommand,
   arguments::{
      self,
      Input,
      Invocation,
      Parameter,
      ParameterKind,
      Subcommand,
      SubcommandKind,
   },
   wasm::{
      Guest,
      bindings::sunbird::plugin::{
         commands::{
            self,
            Outcome,
         },
         types::{
            Icon,
            Place,
         },
      },
      imports::{
         icon_uri,
         next_id,
      },
      lock,
      session::Session,
   },
};

/// How long a slash command caller waits for the plugin's async `run` export.
const COMMAND_TIMEOUT: Duration = Duration::from_secs(10);
/// How long suggestions may take. Discord's list waits on them, and stays
/// empty when they come later.
const SUGGEST_TIMEOUT: Duration = Duration::from_secs(2);
/// The most suggestions Discord lists.
const MAX_SUGGESTIONS: usize = 25;

struct Registered {
   command:  WasmCommand,
   session:  Weak<Session>,
   tag:      u32,
   /// Declared with `declare-command`, so `invocations-handler` runs it
   /// before `arguments-handler`.
   invoking: bool,
}

/// What a command takes, by the function that declared it.
pub(crate) enum Takes {
   /// The text after its name, from `register`.
   Text,
   /// Parameters, from `declare`.
   Parameters(Vec<Parameter>),
   /// Parameters or subcommands, from `declare-command`.
   Shape {
      parameters:  Vec<Parameter>,
      subcommands: Vec<Subcommand>,
   },
}

static COMMANDS: Mutex<Vec<Registered>> = Mutex::new(Vec::new());

/// A registered slash command, removed when the guest drops its handle.
pub struct Command(u64);

impl Drop for Command {
   fn drop(&mut self) {
      let removed = {
         let mut commands = lock(&COMMANDS);
         commands
            .iter()
            .position(|entry| entry.command.id == self.0)
            .map(|at| commands.remove(at))
      };
      if removed.is_some()
         && let Some(platform) = crate::platform()
      {
         platform.command_removed(self.0);
      }
   }
}

impl commands::Host for Guest {
   fn register(
      &mut self,
      tag: u32,
      name: String,
      description: String,
      icon: Option<Icon>,
   ) -> Result<Resource<Command>, commands::CommandError> {
      self
         .register_command(tag, &name, description, icon, Takes::Text)
         .map_err(|err| {
            match err {
               commands::DeclareError::Taken | commands::DeclareError::InvalidParameter(_) => {
                  commands::CommandError::Taken
               },
               commands::DeclareError::NotOnThisPlatform => {
                  commands::CommandError::NotOnThisPlatform
               },
            }
         })
   }

   fn declare(
      &mut self,
      tag: u32,
      name: String,
      description: String,
      icon: Option<Icon>,
      parameters: Vec<commands::Parameter>,
   ) -> Result<Resource<Command>, commands::DeclareError> {
      let parameters = parameters.into_iter().map(Parameter::from).collect();
      let parameters =
         arguments::validate(parameters).map_err(commands::DeclareError::InvalidParameter)?;
      self.register_command(tag, &name, description, icon, Takes::Parameters(parameters))
   }

   fn declare_command(
      &mut self,
      tag: u32,
      name: String,
      description: String,
      icon: Option<Icon>,
      shape: commands::CommandShape,
   ) -> Result<Resource<Command>, commands::DeclareError> {
      let (parameters, subcommands) = match shape {
         commands::CommandShape::Options(options) => {
            let parameters = options.into_iter().map(Parameter::from).collect();
            (arguments::validate(parameters), Ok(Vec::new()))
         },
         commands::CommandShape::Subcommands(branches) => {
            let subcommands = branches.into_iter().map(Subcommand::from).collect();
            (Ok(Vec::new()), arguments::validate_subcommands(subcommands))
         },
      };
      let parameters = parameters.map_err(commands::DeclareError::InvalidParameter)?;
      let subcommands = subcommands.map_err(commands::DeclareError::InvalidParameter)?;
      self.register_command(tag, &name, description, icon, Takes::Shape {
         parameters,
         subcommands,
      })
   }
}

impl From<commands::CommandOption> for Parameter {
   fn from(option: commands::CommandOption) -> Self {
      use commands::OptionKind as Kind;
      Self {
         name:          option.name,
         description:   option.description,
         kind:          match option.kind {
            Kind::Text => ParameterKind::Text,
            Kind::Integer => ParameterKind::Integer,
            Kind::Number => ParameterKind::Number,
            Kind::Boolean => ParameterKind::Boolean,
            Kind::User => ParameterKind::User,
            Kind::Channel => ParameterKind::Channel,
            Kind::Role => ParameterKind::Role,
            Kind::Mentionable => ParameterKind::Mentionable,
            Kind::Attachment => ParameterKind::Attachment,
         },
         required:      option.required,
         suggested:     option.autocomplete,
         choices:       option
            .choices
            .into_iter()
            .map(|choice| {
               arguments::Choice {
                  name:  choice.name,
                  value: match choice.value {
                     commands::ChoiceValue::Text(text) => arguments::Value::Text(text),
                     commands::ChoiceValue::Integer(number) => arguments::Value::Integer(number),
                     commands::ChoiceValue::Number(number) => arguments::Value::Number(number),
                  },
               }
            })
            .collect(),
         min_value:     option.min_value,
         max_value:     option.max_value,
         min_length:    option.min_length,
         max_length:    option.max_length,
         channel_types: option.channel_types,
      }
   }
}

impl From<commands::Branch> for Subcommand {
   fn from(branch: commands::Branch) -> Self {
      let leaf = |subcommand: commands::Subcommand| {
         Self {
            name:        subcommand.name,
            description: subcommand.description,
            kind:        SubcommandKind::Leaf(
               subcommand
                  .options
                  .into_iter()
                  .map(Parameter::from)
                  .collect(),
            ),
         }
      };
      match branch {
         commands::Branch::Subcommand(subcommand) => leaf(subcommand),
         commands::Branch::Group(group) => {
            Self {
               name:        group.name,
               description: group.description,
               kind:        SubcommandKind::Group(
                  group.subcommands.into_iter().map(leaf).collect(),
               ),
            }
         },
      }
   }
}

impl From<arguments::Argument> for commands::OptionArgument {
   fn from(argument: arguments::Argument) -> Self {
      Self {
         name:  argument.name,
         value: match argument.value {
            arguments::Value::Text(text) => commands::OptionValue::Text(text),
            arguments::Value::Integer(number) => commands::OptionValue::Integer(number),
            arguments::Value::Number(number) => commands::OptionValue::Number(number),
            arguments::Value::Boolean(flag) => commands::OptionValue::Boolean(flag),
            arguments::Value::User(id) => commands::OptionValue::User(id),
            arguments::Value::Channel(id) => commands::OptionValue::Channel(id),
            arguments::Value::Role(id) => commands::OptionValue::Role(id),
            arguments::Value::Mentionable(id) => commands::OptionValue::Mentionable(id),
            arguments::Value::Attachment(file) => {
               commands::OptionValue::Attachment(commands::File {
                  filename:     file.filename,
                  content_type: file.content_type,
                  bytes:        file.bytes,
               })
            },
         },
      }
   }
}

impl From<Invocation> for commands::Invocation {
   fn from(invocation: Invocation) -> Self {
      Self {
         path:      invocation.path,
         arguments: invocation
            .arguments
            .into_iter()
            .map(commands::OptionArgument::from)
            .collect(),
      }
   }
}

impl From<commands::Parameter> for Parameter {
   fn from(parameter: commands::Parameter) -> Self {
      Self {
         name:        parameter.name,
         description: parameter.description,
         kind:        match parameter.kind {
            commands::ParameterKind::Text => ParameterKind::Text,
            commands::ParameterKind::Integer => ParameterKind::Integer,
            commands::ParameterKind::Number => ParameterKind::Number,
            commands::ParameterKind::Boolean => ParameterKind::Boolean,
            commands::ParameterKind::User => ParameterKind::User,
            commands::ParameterKind::Channel => ParameterKind::Channel,
            commands::ParameterKind::Role => ParameterKind::Role,
         },
         required:    parameter.required,
         ..Self::default()
      }
   }
}

impl From<arguments::Argument> for commands::Argument {
   fn from(argument: arguments::Argument) -> Self {
      Self {
         name:  argument.name,
         value: match argument.value {
            arguments::Value::Text(text) => commands::Value::Text(text),
            arguments::Value::Integer(number) => commands::Value::Integer(number),
            arguments::Value::Number(number) => commands::Value::Number(number),
            arguments::Value::Boolean(flag) => commands::Value::Boolean(flag),
            // Handlers built before mentionables and files take the id and
            // the file's name.
            arguments::Value::User(id) | arguments::Value::Mentionable(id) => {
               commands::Value::User(id)
            },
            arguments::Value::Channel(id) => commands::Value::Channel(id),
            arguments::Value::Role(id) => commands::Value::Role(id),
            arguments::Value::Attachment(file) => commands::Value::Text(file.filename),
         },
      }
   }
}

impl commands::HostCommand for Guest {
   fn suggest(&mut self, command: Resource<Command>, parameter: String) -> Result<(), String> {
      let id = self
         .table
         .get(&command)
         .map_err(|_| "the command is gone".to_owned())?
         .0;
      let platform = crate::platform().ok_or("commands are not on this platform")?;
      let wanted = parameter.trim().to_lowercase();
      let command = {
         let mut commands = lock(&COMMANDS);
         let entry = commands
            .iter_mut()
            .find(|entry| entry.command.id == id)
            .ok_or("the command is gone")?;
         let name = &entry.command.name;
         let found = entry
            .command
            .parameters
            .iter_mut()
            .flatten()
            .find(|declared| declared.name == wanted)
            .ok_or_else(|| format!("/{name} has no parameter {wanted:?}"))?;
         if found.kind != ParameterKind::Text {
            return Err(format!(
               "only text parameters take suggestions, not {wanted:?}"
            ));
         }
         if found.suggested {
            return Ok(());
         }
         found.suggested = true;
         let command = entry.command.clone();
         drop(commands);
         command
      };
      // The platform lists the command afresh, now suggesting.
      platform.command_removed(id);
      platform
         .command_added(&command)
         .map_err(|_| format!("/{} could not be listed again", command.name))
   }

   fn drop(&mut self, command: Resource<Command>) -> wasmtime::Result<()> {
      self.table.delete(command)?;
      Ok(())
   }
}

fn normalize_name(name: &str) -> Option<String> {
   let clean = name.trim().trim_start_matches('/').to_lowercase();
   (!clean.is_empty() && !clean.contains(char::is_whitespace)).then_some(clean)
}

impl Guest {
   pub(crate) fn register_command(
      &mut self,
      tag: u32,
      name: &str,
      description: String,
      icon: Option<Icon>,
      takes: Takes,
   ) -> Result<Resource<Command>, commands::DeclareError> {
      let platform = crate::platform().ok_or(commands::DeclareError::NotOnThisPlatform)?;
      let name = normalize_name(name)
         .filter(|name| name != crate::debug::COMMAND)
         .ok_or(commands::DeclareError::Taken)?;
      let icon = icon
         .filter(|icon| icon_uri(icon).is_none_or(|uri| self.plugin.permissions.image(uri)))
         .map(IconSpec::from);
      let id = next_id();
      let invoking = matches!(takes, Takes::Shape { .. });
      let (parameters, subcommands) = match takes {
         Takes::Text => (None, Vec::new()),
         Takes::Parameters(parameters) => (Some(parameters), Vec::new()),
         Takes::Shape {
            parameters,
            subcommands,
         } => (Some(parameters), subcommands),
      };
      let command = WasmCommand {
         id,
         name,
         description,
         icon,
         plugin: self.plugin.name.clone(),
         parameters,
         subcommands,
      };
      {
         let mut commands = lock(&COMMANDS);
         if commands.iter().any(|entry| entry.command.name == command.name) {
            return Err(commands::DeclareError::Taken);
         }
         platform.command_added(&command).map_err(|err| {
            match err {
               CommandRefusal::NotOnThisPlatform => commands::DeclareError::NotOnThisPlatform,
               CommandRefusal::Taken => commands::DeclareError::Taken,
            }
         })?;
         commands.push(Registered {
            command,
            session: self.session.clone(),
            tag,
            invoking,
         });
      }
      self.table.push(Command(id)).map_err(|_| {
         let mut commands = lock(&COMMANDS);
         commands.retain(|entry| entry.command.id != id);
         drop(commands);
         platform.command_removed(id);
         commands::DeclareError::NotOnThisPlatform
      })
   }
}

/// Whether any wasm plugin currently holds a registered slash command.
#[must_use]
pub fn has_commands() -> bool {
   !lock(&COMMANDS).is_empty()
}

/// What a command is run with: the text after its name for a `register`ed
/// command, else its subcommand's path and its parameters' values.
enum Run {
   Text(String),
   Invoked(Invocation),
}

impl Run {
   fn of(command: &WasmCommand, path: &[String], input: Input<'_>) -> Result<Self, String> {
      match (&command.parameters, input) {
         (None, Input::Typed(text)) if path.is_empty() => Ok(Self::Text(text.trim().to_owned())),
         (None, Input::Picked(picked)) if path.is_empty() => {
            Ok(Self::Text(arguments::joined(&picked)))
         },
         (parameters, input) => {
            arguments::invoke(
               parameters.as_deref().unwrap_or_default(),
               &command.subcommands,
               path,
               input,
            )
            .map(Self::Invoked)
         },
      }
   }
}

/// The command `name` names, with the subcommand path after it.
fn named(name: &str) -> Option<(String, Vec<String>)> {
   let (command, path) = arguments::split_name(name);
   Some((normalize_name(&command)?, path))
}

/// Runs the wasm slash command `name` with `input` in `channel`, toasting its
/// reply, or why `input` does not fit the command's parameters. Returns `None`
/// when no wasm plugin registered `name`.
///
/// `name` may carry a subcommand's path after the command's name, like
/// `notes config show`, and typed text after it may name the rest.
#[must_use]
pub fn run(name: &str, input: Input<'_>, channel: Option<u64>) -> Option<CommandOutcome> {
   let (clean, path) = named(name)?;
   let (session, tag, command, invoking) = lock(&COMMANDS)
      .iter()
      .find(|entry| entry.command.name == clean)
      .and_then(|entry| {
         Some((
            entry.session.upgrade()?,
            entry.tag,
            entry.command.clone(),
            entry.invoking,
         ))
      })?;
   let run = match Run::of(&command, &path, input) {
      Ok(run) => run,
      Err(why) => {
         crate::toast(&format!("/{clean}: {why}"));
         return Some(CommandOutcome::Nothing);
      },
   };
   let guild = channel
      .and_then(|channel| crate::store::channel_guild(&crate::state()?.files_dir(), channel));
   let place = Place { channel, guild };
   let (tx, rx) = mpsc::sync_channel(1);
   session.run(Box::new(move |accessor, instance| {
      Box::pin(async move {
         let result = match run {
            Run::Invoked(invocation) => {
               match (
                  &instance.invocations,
                  &instance.arguments,
                  &instance.commands,
               ) {
                  (Some(handler), arguments, _) if invoking || arguments.is_none() => {
                     handler
                        .call_run(accessor, tag, invocation.into(), place)
                        .await
                  },
                  (_, Some(handler), _) if invocation.path.is_empty() => {
                     let arguments = invocation
                        .arguments
                        .into_iter()
                        .map(commands::Argument::from)
                        .collect();
                     handler.call_run(accessor, tag, arguments, place).await
                  },
                  (_, _, Some(handler)) => {
                     let text = line(&invocation);
                     handler.call_run(accessor, tag, text, place).await
                  },
                  (_, _, None) => Ok(Outcome::None),
               }
            },
            Run::Text(text) => {
               match &instance.commands {
                  Some(handler) => handler.call_run(accessor, tag, text, place).await,
                  None => Ok(Outcome::None),
               }
            },
         };
         let _ = tx.send(result.as_ref().ok().cloned());
         result.map(|_| ())
      })
   }));
   Some(match rx.recv_timeout(COMMAND_TIMEOUT).ok().flatten() {
      Some(Outcome::Send(text)) if !text.is_empty() => CommandOutcome::Send(text),
      Some(Outcome::Reply(reply)) => {
         if !reply.is_empty() {
            crate::toast(&reply);
         }
         CommandOutcome::Nothing
      },
      Some(Outcome::None | Outcome::Send(_)) | None => {
         CommandOutcome::Nothing
      },
   })
}

/// `invocation` as the text typed after the command's name: the subcommand's
/// path, then the values.
fn line(invocation: &Invocation) -> String {
   let values = arguments::joined(&invocation.arguments);
   invocation
      .path
      .iter()
      .map(String::as_str)
      .chain((!values.is_empty()).then_some(values.as_str()))
      .collect::<Vec<_>>()
      .join(" ")
}

/// A value suggested for a parameter: what the list shows, and what the
/// parameter takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Suggestion {
   pub label: String,
   pub value: String,
}

/// Asks the wasm plugin behind `name` for values of `parameter`.
///
/// `name` may carry a subcommand's path, as [`run`]'s does. `typed` is in the
/// parameter and the other parameters hold `arguments`. `None` when no wasm
/// plugin suggests for that parameter, or the plugin took too long.
#[must_use]
pub fn suggest(
   name: &str,
   parameter: &str,
   typed: String,
   arguments: Vec<arguments::Argument>,
   channel: Option<u64>,
) -> Option<Vec<Suggestion>> {
   let (clean, path) = named(name)?;
   let (session, tag) = lock(&COMMANDS)
      .iter()
      .find(|entry| entry.command.name == clean)
      .filter(|entry| {
         arguments::parameters_at(
            entry.command.parameters.as_deref().unwrap_or_default(),
            &entry.command.subcommands,
            &path,
         )
         .is_some_and(|parameters| {
            parameters
               .iter()
               .any(|declared| declared.name == parameter && declared.suggested)
         })
      })
      .and_then(|entry| Some((entry.session.upgrade()?, entry.tag)))?;
   let guild = channel
      .and_then(|channel| crate::store::channel_guild(&crate::state()?.files_dir(), channel));
   let place = Place { channel, guild };
   let parameter = parameter.to_owned();
   let (tx, rx) = mpsc::sync_channel(1);
   session.run(Box::new(move |accessor, instance| {
      Box::pin(async move {
         let result = match (&instance.option_hints, &instance.suggestions) {
            (Some(handler), _) => {
               let invocation = Invocation { path, arguments };
               handler
                  .call_suggest(accessor, tag, invocation.into(), parameter, typed, place)
                  .await
            },
            (None, Some(handler)) => {
               let arguments = arguments
                  .into_iter()
                  .map(commands::Argument::from)
                  .collect();
               handler
                  .call_suggest(accessor, tag, parameter, typed, arguments, place)
                  .await
            },
            (None, None) => {
               let _ = tx.send(None);
               return Ok(());
            },
         };
         let _ = tx.send(result.as_ref().ok().cloned());
         result.map(|_| ())
      })
   }));
   let suggestions = rx.recv_timeout(SUGGEST_TIMEOUT).ok().flatten()?;
   Some(
      suggestions
         .into_iter()
         .take(MAX_SUGGESTIONS)
         .map(|suggestion| {
            Suggestion {
               label: suggestion.label,
               value: suggestion.value,
            }
         })
         .collect(),
   )
}

#[cfg(test)]
mod tests {
   use super::*;

   fn option(name: &str, kind: commands::OptionKind) -> commands::CommandOption {
      commands::CommandOption {
         name: name.to_owned(),
         description: String::new(),
         kind,
         required: true,
         choices: Vec::new(),
         min_value: None,
         max_value: None,
         min_length: None,
         max_length: None,
         channel_types: Vec::new(),
         autocomplete: false,
      }
   }

   fn leaf(name: &str, options: Vec<commands::CommandOption>) -> commands::Subcommand {
      commands::Subcommand {
         name: name.to_owned(),
         description: String::new(),
         options,
      }
   }

   fn notes() -> WasmCommand {
      let subcommands = arguments::validate_subcommands(
         [
            commands::Branch::Subcommand(leaf("add", vec![commands::CommandOption {
               autocomplete: true,
               ..option("text", commands::OptionKind::Text)
            }])),
            commands::Branch::Group(commands::SubcommandGroup {
               name:        "config".to_owned(),
               description: String::new(),
               subcommands: vec![leaf("show", vec![option(
                  "who",
                  commands::OptionKind::Mentionable,
               )])],
            }),
         ]
         .into_iter()
         .map(Subcommand::from)
         .collect(),
      )
      .unwrap();
      WasmCommand {
         id: 1,
         name: "notes".to_owned(),
         description: String::new(),
         icon: None,
         plugin: "test".to_owned(),
         parameters: Some(Vec::new()),
         subcommands,
      }
   }

   fn invoked(run: Result<Run, String>) -> Invocation {
      match run {
         Ok(Run::Invoked(invocation)) => invocation,
         Ok(Run::Text(text)) => panic!("ran as text {text:?}"),
         Err(why) => panic!("{why}"),
      }
   }

   #[test]
   fn options_keep_every_field() {
      let parameter = Parameter::from(commands::CommandOption {
         choices: vec![commands::Choice {
            name:  "Low".to_owned(),
            value: commands::ChoiceValue::Integer(1),
         }],
         min_value: Some(0.0),
         ..option("level", commands::OptionKind::Integer)
      });
      assert_eq!(parameter.kind, ParameterKind::Integer);
      assert_eq!(parameter.choices[0].value, arguments::Value::Integer(1));
      assert_eq!(parameter.min_value, Some(0.0));
      let suggested = Parameter::from(commands::CommandOption {
         autocomplete: true,
         max_length: Some(3),
         ..option("tag", commands::OptionKind::Text)
      });
      assert!(suggested.suggested);
      assert_eq!(suggested.max_length, Some(3));
      let channel = Parameter::from(commands::CommandOption {
         channel_types: vec![2],
         ..option("in", commands::OptionKind::Channel)
      });
      assert_eq!(channel.channel_types, [2]);
   }

   #[test]
   fn runs_by_leaf_name_or_typed_path() {
      let command = notes();
      let (name, path) = named("Notes config show").unwrap();
      assert_eq!(name, "notes");
      let picked = vec![arguments::Argument {
         name:  "who".to_owned(),
         value: arguments::Value::Role(7),
      }];
      let invocation = invoked(Run::of(&command, &path, Input::Picked(picked)));
      assert_eq!(invocation.path, ["config", "show"]);
      assert_eq!(
         invocation.arguments[0].value,
         arguments::Value::Mentionable(7)
      );
      let typed = invoked(Run::of(&command, &[], Input::Typed("add hello there")));
      assert_eq!(typed.path, ["add"]);
      assert_eq!(line(&typed), "add hello there");
      let partial = invoked(Run::of(
         &command,
         &["config".to_owned()],
         Input::Typed("show 7"),
      ));
      assert_eq!(partial.path, ["config", "show"]);
      assert!(Run::of(&command, &[], Input::Typed("remove")).is_err());
      assert!(Run::of(&command, &[], Input::Picked(Vec::new())).is_err());
      let suggested = arguments::parameters_at(&[], &command.subcommands, &["add".to_owned()]);
      assert!(suggested.is_some_and(|parameters| parameters[0].suggested));
   }

   #[test]
   fn registered_text_commands_take_the_line() {
      let command = WasmCommand {
         parameters: None,
         subcommands: Vec::new(),
         ..notes()
      };
      assert!(matches!(
         Run::of(&command, &[], Input::Typed(" hi there ")),
         Ok(Run::Text(text)) if text == "hi there"
      ));
      assert!(Run::of(&command, &["add".to_owned()], Input::Typed("")).is_err());
   }

   #[test]
   fn values_map_down_for_old_handlers() {
      let file = arguments::Value::Attachment(arguments::Attachment {
         filename:     "a.png".to_owned(),
         content_type: "image/png".to_owned(),
         bytes:        vec![1],
      });
      let argument = |value| {
         arguments::Argument {
            name: "x".to_owned(),
            value,
         }
      };
      assert!(matches!(
         commands::OptionArgument::from(argument(file.clone())).value,
         commands::OptionValue::Attachment(commands::File { filename, bytes, .. })
            if filename == "a.png" && bytes == [1]
      ));
      assert!(matches!(
         commands::OptionArgument::from(argument(arguments::Value::Mentionable(3))).value,
         commands::OptionValue::Mentionable(3)
      ));
      assert!(matches!(
         commands::Argument::from(argument(file)).value,
         commands::Value::Text(name) if name == "a.png"
      ));
      assert!(matches!(
         commands::Argument::from(argument(arguments::Value::Mentionable(3))).value,
         commands::Value::User(3)
      ));
   }
}
