//! Holding a text whole where some of its words are written by the run, a
//! dependency, the system or the clock rather than by the product: the
//! expected text is a template whose [`HOLE`] and [`MAYBE`] marks stand for
//! those words, and every other character must be the text's own, in order,
//! from its first character to its last. The JavaScript runtime holds a text
//! to a template the same way (`@wisent/errors/testing`).

use crate::operation::{parts, unfilled, Part};

/// What a template writes where the run, a dependency, the system or the
/// clock says words the test cannot know: at least one character.
pub const HOLE: &str = "{hole}";

/// What a template writes where a dependency may or may not put words around
/// the product's own (the context a library adds to an error it passes up):
/// any run of characters, none at all included.
pub const MAYBE: &str = "{maybe}";

/// One piece of a template as [`whole`] reads it.
enum Token {
    Character(char),
    /// The one character a [`HOLE`] owes.
    One,
    /// Any run of characters, none included.
    Any,
}

/// `template` as the characters it says and the marks between them.
fn tokens(template: &str) -> Vec<Token> {
    let mut found = Vec::with_capacity(template.len());
    let mut rest = template;
    loop {
        let next = [(rest.find(HOLE), HOLE), (rest.find(MAYBE), MAYBE)]
            .into_iter()
            .filter_map(|(at, mark)| at.map(|at| (at, mark)))
            .min_by_key(|(at, _)| *at);
        let Some((at, mark)) = next else {
            found.extend(rest.chars().map(Token::Character));
            return found;
        };
        found.extend(rest[..at].chars().map(Token::Character));
        if mark == HOLE {
            found.push(Token::One);
        }
        found.push(Token::Any);
        rest = &rest[at + mark.len()..];
    }
}

/// Whether `said` is `template` whole: every character of the template but
/// its marks, in order, the first at the start of `said` and the last at its
/// end; each [`HOLE`] one or more characters, each [`MAYBE`] any run,
/// however the marks must be placed for the rest to line up.
pub fn whole(template: &str, said: &str) -> bool {
    let pattern = tokens(template);
    let text: Vec<char> = said.chars().collect();
    let (mut at, mut read) = (0, 0);
    // The last `Any` passed, and where in the text the run it stands for ends.
    let mut widest: Option<(usize, usize)> = None;
    while read < text.len() {
        match pattern.get(at) {
            Some(Token::Any) => {
                widest = Some((at, read));
                at += 1;
                continue;
            }
            Some(Token::One) => {
                at += 1;
                read += 1;
                continue;
            }
            Some(Token::Character(character)) if *character == text[read] => {
                at += 1;
                read += 1;
                continue;
            }
            _ => {}
        }
        // The rest does not line up: let the last `Any` take one character more.
        let Some((any, until)) = widest else { return false };
        at = any + 1;
        read = until + 1;
        widest = Some((any, until + 1));
    }
    pattern[at..].iter().all(|token| matches!(token, Token::Any))
}

/// `said` is `template` whole, as [`whole`] reads it.
#[track_caller]
pub fn assert_whole(template: &str, said: &str) {
    assert!(
        whole(template, said),
        "the text is not, whole,\n{template}\n(each {HOLE} one or more characters and each {MAYBE} any run of the words of the run, a dependency, the system or the clock); it is:\n{said}"
    );
}

/// Whether `said` holds exactly one line [`whole`] as each of `templates`, in
/// any order, and no other. A line two templates match is given to whichever
/// leaves every template a line of its own.
pub fn each_once<T: AsRef<str>, S: AsRef<str>>(templates: &[T], said: &[S]) -> bool {
    if templates.len() != said.len() {
        return false;
    }
    let fits: Vec<Vec<usize>> = templates
        .iter()
        .map(|template| (0..said.len()).filter(|line| whole(template.as_ref(), said[*line].as_ref())).collect())
        .collect();
    let mut held_by: Vec<Option<usize>> = vec![None; said.len()];
    (0..templates.len()).all(|template| place(template, &fits, &mut held_by, &mut vec![false; said.len()]))
}

/// Whether `template` takes a line of its own among those it `fits`, moving
/// the template that holds one to another line it fits where that frees it.
fn place(template: usize, fits: &[Vec<usize>], held_by: &mut [Option<usize>], tried: &mut [bool]) -> bool {
    for &line in &fits[template] {
        if tried[line] {
            continue;
        }
        tried[line] = true;
        let holder = held_by[line];
        if holder.is_none_or(|other| place(other, fits, held_by, tried)) {
            held_by[line] = Some(template);
            return true;
        }
    }
    false
}

/// `template` with each `{name}` placeholder the value `values` gives it, as
/// the program's renderer fills it. A placeholder `values` gives no value for
/// is refused, naming it: the test names every value, and says [`HOLE`] for
/// one the run or a dependency decides.
#[track_caller]
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let unnamed = unfilled(&[template], values);
    assert!(
        unnamed.is_empty(),
        "{template:?} holds the placeholder(s) {} that {values:?} gives no value for: give each its value, or {HOLE} where the run or a dependency decides it",
        unnamed.iter().map(|name| format!("{{{name}}}")).collect::<Vec<_>>().join(", ")
    );
    crate::operation::fill(template, values)
}

/// `template` with each `{name}` placeholder the value `values` gives it, and
/// every other one `other`: [`HOLE`] for a refusal whose values no test
/// knows. Text the renderer does not read as a placeholder (`{Path}`,
/// `{value:?}`) stays as written.
pub fn fill_with(template: &str, values: &[(&str, &str)], other: &str) -> String {
    let mut filled = String::with_capacity(template.len());
    for part in parts(template) {
        match part {
            // fallback: a placeholder `values` gives no value for takes `other`, the stand-in the caller named for exactly that case (HOLE for a refusal whose values no test knows).
            Part::Placeholder(name) => filled.push_str(values.iter().find(|(key, _)| *key == name).map_or(other, |(_, value)| *value)),
            Part::Text(text) | Part::Malformed(text) | Part::Unclosed(text) => filled.push_str(text),
            Part::Unopened => filled.push('}'),
        }
    }
    filled
}

/// The value a whole JSON record expects where the run, a dependency, the
/// system or the clock says it (an id drawn, a moment, a provider's word):
/// `value` itself when it is of the JSON `kind` (`null`, `boolean`, `number`,
/// `string`, `array`, `object`), else a text naming both kinds, so the record
/// compared whole fails there.
pub fn hole(value: &dane::Value, kind: &str) -> dane::Value {
    let found = match value {
        dane::Value::Null => "null",
        dane::Value::Bool(_) => "boolean",
        dane::Value::Number(_) => "number",
        dane::Value::String(_) => "string",
        dane::Value::Array(_) => "array",
        dane::Value::Object(_) => "object",
    };
    if found == kind {
        value.clone()
    } else {
        dane::Value::String(format!("{HOLE}: a {kind} expected, a {found} found"))
    }
}
