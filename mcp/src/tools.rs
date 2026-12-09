//! The tools a product's command line declares: one for every command a
//! caller can run to an answer, its arguments as the JSON Schema the
//! protocol lists, and a call's arguments turned back into the words of
//! that command. Nothing is listed by hand: a command added to the product
//! is a tool the next time the server starts.
//!
//! A tool is called by an agent, and an agent decides nothing a person
//! answers for. So the commands a [`Surface`] names as a person's decisions
//! are declared but not callable, and no tool takes the switches it names
//! as confirming a step, with which a command acts in the world: both are
//! refused as `person-decides`.

use argumenty::{Action, Arg, Command};
use dane::{Map, Value, json};
use wisent_errors::Declared;

use crate::Surface;
use crate::failures::{ARGUMENT_SHAPE, ARGUMENT_UNKNOWN, PERSON_DECIDES};

mod schema;
use schema::{declared, property, walk};

/// The commands that never end in an answer: each serves until the process
/// ends (`gui` the product's page on the loopback), so none is a tool.
const SERVING: &[&str] = &["serve", "mcp", "gui"];

/// The most times a counted switch is given: what `argumenty` counts in.
const COUNT_MOST: u64 = u8::MAX as u64;

/// One command of the product as a tool.
#[derive(Clone, Debug)]
pub struct Tool {
    /// The command's words joined by `_` (`filing_list`).
    pub name: String,
    /// The words after the program's name that run the command.
    pub words: Vec<String>,
    /// What the command does, as its help says it.
    pub about: String,
    /// Whether the command records a person's decision: such a tool is not
    /// listed, and a call of it is refused.
    pub person: bool,
    /// Whether the command takes a confirming switch, which no call may give.
    confirms: bool,
    /// The confirming switches' ids the surface names.
    confirming: &'static [&'static str],
    /// The words before the command that make it answer in JSON.
    lead: &'static [&'static str],
    /// The arguments the command takes: those declared global above it,
    /// then its own, in the order they were declared.
    args: Vec<Arg>,
}

/// How a call gives one argument.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Given or not: `true` passes the flag.
    Switch,
    /// Given a number of times.
    Count,
    /// One value.
    One,
    /// A list of values.
    Many,
}

fn kind(arg: &Arg) -> Kind {
    match arg.get_action() {
        Action::SetTrue | Action::SetFalse => Kind::Switch,
        Action::Count => Kind::Count,
        Action::Append => Kind::Many,
        _ => {
            let several = arg.get_num_args().is_some_and(|count| count.max_values() > 1)
                || arg.get_value_names().is_some_and(|names| names.len() > 1);
            if several { Kind::Many } else { Kind::One }
        }
    }
}

/// Whether `arg` is a switch `surface` says a person confirms a step with.
fn confirming(arg: &Arg, surface: &Surface) -> bool {
    surface.confirming.contains(&arg.get_id().as_str()) && kind(arg) == Kind::Switch
}

/// Whether a caller can give `arg`: not help or the version, not hidden,
/// not one of the output flags the server sets itself, and not the
/// confirming switch.
fn callable(arg: &Arg, surface: &Surface) -> bool {
    let ends = matches!(arg.get_action(), Action::Help | Action::HelpShort | Action::HelpLong | Action::Version);
    !ends && !arg.is_hide_set() && !surface.output_flags.contains(&arg.get_id().as_str()) && !confirming(arg, surface)
}

/// Whether `surface` withholds `arg` of the command `words` run: an argument
/// that makes that command run until it is stopped.
fn withheld(arg: &Arg, words: &[String], surface: &Surface) -> bool {
    surface.withheld.iter().any(|(command, id)| *id == arg.get_id().as_str() && command.iter().copied().eq(words.iter().map(String::as_str)))
}

/// Every tool of `command` as `surface` declares them: each command below
/// it that has no command of its own, in the order the command line
/// declares them, except `serve`, `mcp`, `gui`, the commands the surface
/// names as serving, and those hidden from help. The commands that record
/// a person's decision are among them, marked `person`.
pub fn declare(command: &Command, surface: &Surface) -> Vec<Tool> {
    let mut tools = Vec::new();
    walk(command, surface, &mut Vec::new(), &[], false, &mut tools);
    tools
}

impl Tool {
    /// The tool as `tools/list` answers it.
    pub fn listed(&self) -> Value {
        let mut properties = Map::new();
        let mut required = Vec::new();
        for arg in &self.args {
            properties.push(arg.id.clone(), property(arg));
            if arg.is_required_set() {
                required.push(Value::from(arg.id.as_str()));
            }
        }
        json!({
            "name": self.name,
            "description": self.about,
            "inputSchema": {
                "type": "object",
                "properties": Value::Object(properties),
                "required": required,
                "additionalProperties": false,
            },
        })
    }

    fn shape(&self, arg: &Arg, given: &Value) -> Declared {
        Declared::new(
            &ARGUMENT_SHAPE,
            &[("tool", &self.name), ("argument", &arg.id), ("given", &given.to_string()), ("declared", declared(arg))],
        )
    }

    /// The refusal of a call only a person may make: `command` is what the
    /// person runs instead.
    fn person_decides(&self, command: &str) -> Declared {
        Declared::new(&PERSON_DECIDES, &[("tool", &self.name), ("command", command)])
    }

    /// The texts `given` holds for a value-taking `arg`.
    fn texts(&self, arg: &Arg, given: &Value) -> Result<Vec<String>, Declared> {
        match (kind(arg), given) {
            (Kind::One, Value::String(text)) => Ok(vec![text.clone()]),
            (Kind::Many, Value::Array(items)) => {
                items.iter().map(|item| item.as_str().map(str::to_owned).ok_or_else(|| self.shape(arg, given))).collect()
            }
            _ => Err(self.shape(arg, given)),
        }
    }

    /// The words one flag adds for what the call gave it.
    fn flagged(&self, arg: &Arg, given: &Value, words: &mut Vec<String>) -> Result<(), Declared> {
        let flag = match (arg.get_long(), arg.get_short()) {
            (Some(long), _) => format!("--{long}"),
            (None, Some(short)) => format!("-{short}"),
            (None, None) => return Ok(()),
        };
        match kind(arg) {
            Kind::Switch => match given {
                Value::Bool(true) => words.push(flag),
                Value::Bool(false) => {}
                _ => return Err(self.shape(arg, given)),
            },
            Kind::Count => {
                let times = given.as_u64().filter(|times| *times <= COUNT_MOST).ok_or_else(|| self.shape(arg, given))?;
                words.extend((0..times).map(|_| flag.clone()));
            }
            Kind::One if arg.get_long().is_some() => {
                // `--flag=value`, so a value that begins with a hyphen is read as the value.
                for text in self.texts(arg, given)? {
                    words.push(format!("{flag}={text}"));
                }
            }
            Kind::Many if arg.get_action() == Action::Append && arg.get_long().is_some() => {
                for text in self.texts(arg, given)? {
                    words.push(format!("{flag}={text}"));
                }
            }
            Kind::One | Kind::Many => {
                let texts = self.texts(arg, given)?;
                // Values follow the flag as words of their own here, and a
                // word that begins with a hyphen is read as a flag: a value
                // `--confirm` would give the switch no call may give.
                if texts.iter().any(|text| text.starts_with('-')) {
                    return Err(self.shape(arg, given));
                }
                if !texts.is_empty() {
                    words.push(flag);
                    words.extend(texts);
                }
            }
        }
        Ok(())
    }

    /// The words after the program's name that run this tool's command with
    /// `arguments`: the surface's lead words, the command's words, each flag
    /// given, then the positional words after `--`. A command that records
    /// a person's decision, a call that gives the confirming switch, an
    /// argument the command does not take and one of another type than its
    /// schema declares are refused here; what the command itself requires,
    /// it refuses itself.
    pub fn command_words(&self, arguments: &Map) -> Result<Vec<String>, Declared> {
        if self.person {
            return Err(self.person_decides(&self.words.join(" ")));
        }
        if let Some(switch) = self.confirming.iter().find(|switch| self.confirms && arguments.contains_key(**switch)) {
            return Err(self.person_decides(&format!("{} --{switch}", self.words.join(" "))));
        }
        if let Some(unknown) = arguments.keys().find(|name| self.args.iter().all(|arg| &arg.id != *name)) {
            let takes: Vec<&str> = self.args.iter().map(|arg| arg.id.as_str()).collect();
            let takes = if takes.is_empty() { "no argument".to_owned() } else { takes.join(", ") };
            return Err(Declared::new(&ARGUMENT_UNKNOWN, &[("tool", &self.name), ("argument", unknown), ("takes", &takes)]));
        }
        let mut words: Vec<String> = self.lead.iter().map(|word| (*word).to_owned()).collect();
        words.extend(self.words.iter().cloned());
        let given = |arg: &Arg| arguments.get(arg.id.as_str()).filter(|value| !value.is_null());
        for arg in self.args.iter().filter(|arg| !arg.is_positional()) {
            if let Some(value) = given(arg) {
                self.flagged(arg, value, &mut words)?;
            }
        }
        let mut positional: Vec<&Arg> = self.args.iter().filter(|arg| arg.is_positional()).collect();
        // A positional declared without a place comes after those with one.
        // fallback: a positional declared without a place comes after those with one
        positional.sort_by_key(|arg| arg.get_index().unwrap_or(usize::MAX));
        let mut trailing = Vec::new();
        for arg in positional {
            if let Some(value) = given(arg) {
                trailing.extend(self.texts(arg, value)?);
            }
        }
        if !trailing.is_empty() {
            words.push("--".to_owned());
            words.extend(trailing);
        }
        Ok(words)
    }
}
