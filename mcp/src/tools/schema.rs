//! A tool's input schema: each argument walked from the command it calls, with
//! its value's schema and whether it is declared.

use super::*;

pub(super) fn walk(
    command: &Command,
    surface: &Surface,
    words: &mut Vec<String>,
    inherited: &[Arg],
    confirms_above: bool,
    tools: &mut Vec<Tool>,
) {
    let confirms = confirms_above
        || command.get_arguments().any(|arg| confirming(arg, surface) && (arg.is_global_set() || !command.has_subcommands()));
    let own: Vec<Arg> = command.get_arguments().filter(|arg| callable(arg, surface) && !withheld(arg, words, surface)).cloned().collect();
    let mut carried: Vec<Arg> = inherited.iter().filter(|above| own.iter().all(|arg| arg.id != above.id)).cloned().collect();
    if !command.has_subcommands() {
        carried.extend(own);
        let shown = if words.is_empty() { command.get_name().to_owned() } else { words.join(" ") };
        let person = surface.person_decisions.iter().any(|decision| decision.iter().copied().eq(words.iter().map(String::as_str)));
        tools.push(Tool {
            name: name_of(&shown),
            words: words.clone(),
            // fallback: a command declared without help is described by the words that run it
            about: command.get_about().map_or_else(|| shown.clone(), str::to_owned),
            person,
            confirms,
            confirming: surface.confirming,
            lead: surface.lead,
            args: carried,
        });
        return;
    }
    carried.extend(own.into_iter().filter(Arg::is_global_set));
    for below in command.get_subcommands() {
        let top = words.is_empty();
        words.push(below.get_name().to_owned());
        let serves = (top && SERVING.contains(&below.get_name()))
            || surface.serving.iter().any(|serving| serving.iter().copied().eq(words.iter().map(String::as_str)));
        if !below.is_hide_set() && !serves {
            walk(below, surface, words, &carried, confirms, tools);
        }
        words.pop();
    }
}

/// A tool's name from its command's words: letters, digits, `_` and `-`
/// kept, every other character (the space between words) written `_`.
pub(super) fn name_of(shown: &str) -> String {
    shown.chars().map(|letter| if letter.is_ascii_alphanumeric() || letter == '-' || letter == '_' { letter } else { '_' }).collect()
}

/// The schema of one value of `arg`: text, one of its named values when it
/// declares them.
pub(super) fn value_schema(arg: &Arg) -> Value {
    let possible: Vec<Value> =
        arg.get_possible_values().iter().filter(|value| !value.is_hide_set()).map(|value| Value::from(value.get_name())).collect();
    if possible.is_empty() { json!({"type": "string"}) } else { json!({"type": "string", "enum": possible}) }
}

pub(super) fn property(arg: &Arg) -> Value {
    let mut schema = match kind(arg) {
        Kind::Switch => json!({"type": "boolean"}),
        Kind::Count => json!({"type": "integer", "minimum": 0, "maximum": COUNT_MOST}),
        Kind::One => value_schema(arg),
        Kind::Many => json!({"type": "array", "items": value_schema(arg)}),
    };
    if let Some(map) = schema.as_object_mut() {
        if let Some(help) = arg.get_long_help().or_else(|| arg.get_help()) {
            map.push("description".to_owned(), Value::from(help));
        }
        if let (Kind::One, [default]) = (kind(arg), arg.get_default_values()) {
            map.push("default".to_owned(), Value::from(default.as_str()));
        }
    }
    schema
}

/// What a refusal of an argument's shape says the schema declares.
pub(super) fn declared(arg: &Arg) -> &'static str {
    match kind(arg) {
        Kind::Switch => "true or false",
        Kind::Count => "a whole number from 0 to 255",
        Kind::One => "text",
        Kind::Many => "a list of texts",
    }
}
