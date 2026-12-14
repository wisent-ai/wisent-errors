//! The causes a built program declares, as its `errors list --json` lists
//! them, read once per test process; and the one cause a test names.

use std::ops::Deref;
use std::process::Command;
use std::sync::{Mutex, PoisonError};

use dane::Value;

/// One cause as a program's `errors list --json` lists it, with the
/// functionality that declares it: every word its refusal says and every
/// field of the envelope it prints, as anyone who runs the program reads
/// them. Its sentence and fix are templates; [`super::fill`] fills them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cause {
    operation: String,
    id: String,
    code: String,
    exit: i32,
    retryable: bool,
    usage: bool,
    failed: String,
    cause: String,
    observed: String,
    remedy: String,
}

impl Cause {
    /// The cause `cause` of the functionality `operation`, as the program
    /// whose own failure status is `failure_exit` lists it: a dependency's
    /// declaration read from its library (the runtime's, a rules
    /// program's), where the program under test does not list it.
    pub fn from_declaration(operation: &crate::Operation, cause: &crate::Cause, failure_exit: i32) -> Self {
        Self {
            operation: operation.id.to_owned(),
            id: cause.id.to_owned(),
            code: cause.code.as_str().to_owned(),
            exit: cause.exit_code(failure_exit),
            retryable: cause.code.retryable(),
            usage: cause.usage,
            failed: cause.failed.to_owned(),
            cause: cause.cause.to_owned(),
            observed: cause.observed.to_owned(),
            remedy: cause.remedy.to_owned(),
        }
    }

    /// The functionality that declares it: `doradca.invoice.chase`.
    pub fn operation(&self) -> &str {
        &self.operation
    }

    /// Its id, as a refusal names it.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Its code: `refused`, `not_found`, …
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The exit status a refusal of it ends with.
    pub fn exit(&self) -> i32 {
        self.exit
    }

    /// Whether its code is one asking again unchanged can get past.
    pub fn retryable(&self) -> bool {
        self.retryable
    }

    /// Whether it refuses the command line itself.
    pub fn usage(&self) -> bool {
        self.usage
    }

    /// The template of the sentence its refusal says:
    /// `<failed>: <cause>; observed: <observed>`.
    pub fn sentence(&self) -> String {
        format!("{}: {}; observed: {}", self.failed, self.cause, self.observed)
    }

    /// The template of its fix: `<remedy>`.
    pub fn fix(&self) -> &str {
        &self.remedy
    }

    /// The template of the line its refusal prints: `<sentence>; fix: <remedy>`.
    pub fn refusal(&self) -> String {
        format!("{}; fix: {}", self.sentence(), self.remedy)
    }

    /// Whether `other` refuses in the same words with the same envelope,
    /// whichever functionality declares it.
    fn says_as(&self, other: &Cause) -> bool {
        (self.code.as_str(), self.exit, self.retryable, self.usage, self.failed.as_str(), self.cause.as_str(), self.observed.as_str(), self.remedy.as_str())
            == (other.code.as_str(), other.exit, other.retryable, other.usage, other.failed.as_str(), other.cause.as_str(), other.observed.as_str(), other.remedy.as_str())
    }
}

/// Every cause of every functionality `listing` declares: the JSON a
/// program's `errors list --json` prints, a list of functionalities each
/// naming its `operation` and its `causes`.
#[track_caller]
pub fn listed(listing: &Value) -> Vec<Cause> {
    let operations = listing
        .as_array()
        .unwrap_or_else(|| panic!("an `errors list --json` listing is a list of functionalities, and this is not: {listing}"));
    let mut causes = Vec::new();
    for operation in operations {
        let declaring = text(operation, "operation");
        let declared = operation["causes"]
            .as_array()
            .unwrap_or_else(|| panic!("the functionality {declaring} lists no causes: {operation}"));
        for cause in declared {
            let flag = |field: &str| cause[field].as_bool().unwrap_or_else(|| panic!("a cause of {declaring} lists no {field} as true or false: {cause}"));
            causes.push(Cause {
                operation: declaring.to_owned(),
                id: text(cause, "id").to_owned(),
                code: text(cause, "code").to_owned(),
                exit: exit(declaring, cause),
                retryable: flag("retryable"),
                usage: flag("usage"),
                failed: text(cause, "failed").to_owned(),
                cause: text(cause, "cause").to_owned(),
                observed: text(cause, "observed").to_owned(),
                remedy: text(cause, "remedy").to_owned(),
            });
        }
    }
    causes
}

/// The text `entry` lists under `field`.
#[track_caller]
fn text<'a>(entry: &'a Value, field: &str) -> &'a str {
    entry[field].as_str().unwrap_or_else(|| panic!("the listing gives no {field} as text in {entry}"))
}

/// The exit status a cause of `declaring` lists.
#[track_caller]
fn exit(declaring: &str, cause: &Value) -> i32 {
    match cause["exit"].as_i64().map(i32::try_from) {
        Some(Ok(exit)) => exit,
        _ => panic!("a cause of {declaring} lists no exit status a process can end with: {cause}"),
    }
}

/// Every cause of every functionality the built program `bin` declares, as
/// its `--json errors list` lists them, read once per test process and
/// program. The program runs with nothing of the test's environment but
/// `PATH=/usr/bin:/bin` and a `HOME` of its own, removed once it ends.
#[track_caller]
pub fn declared_causes(bin: &str) -> &'static [Cause] {
    declared_causes_with_args(bin, &[])
}

/// Discover a catalogue when the program needs arguments before
/// `--json errors list`, for example to select a command group. Each
/// distinct invocation has its own listing.
#[track_caller]
pub fn declared_causes_with_args(bin: &str, prefix: &[&str]) -> &'static [Cause] {
    type Listing = (String, Vec<String>, &'static [Cause]);
    static LISTINGS: Mutex<Vec<Listing>> = Mutex::new(Vec::new());
    // fallback: a lock another test's panic poisoned still guards whole listings only, since a listing is pushed
    // once it is whole, so the guard it holds is taken as it stands.
    let mut listings = LISTINGS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((_, _, causes)) = listings.iter().find(|(program, args, _)| program == bin && args.as_slice() == prefix) {
        return *causes;
    }
    let causes: &'static [Cause] = Vec::leak(listed(&listing_of(bin, prefix, listings.len())));
    listings.push((bin.to_owned(), prefix.iter().map(|word| (*word).to_owned()).collect(), causes));
    causes
}

/// What `bin [prefix] --json errors list` prints in a home of its own.
#[track_caller]
fn listing_of(bin: &str, prefix: &[&str], index: usize) -> Value {
    let command = || std::iter::once(bin).chain(prefix.iter().copied()).chain(["--json", "errors", "list"]).collect::<Vec<_>>().join(" ");
    let home = std::env::temp_dir().join(format!("wisent-errors-listing-{}-{index}", std::process::id()));
    // lifetime: the home `errors list` runs in, made for that one run and removed as soon as it ends.
    std::fs::create_dir_all(&home).unwrap_or_else(|error| panic!("the home {} that `{bin} errors list` runs in cannot be made: {error}", home.display()));
    let ran = Command::new(bin)
        .args(prefix)
        .args(["--json", "errors", "list"])
        .env_clear()
        .env("HOME", &home)
        .env("PATH", "/usr/bin:/bin")
        .output();
    if let Err(error) = std::fs::remove_dir_all(&home) {
        panic!("the home {} that `{bin} errors list` ran in cannot be removed: {error}", home.display());
    }
    let output = ran.unwrap_or_else(|error| panic!("the built program {bin} cannot be started: {error}"));
    if !output.status.success() {
        let said = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        let observed = match said.trim_end() {
            "" => "the program wrote nothing to standard output or standard error",
            words => words,
        };
        panic!(
            "`{}` ended {}; observed: {observed}\nfix: run the program with arguments that accept `--json errors list` and print its catalogue on standard output",
            command(), output.status
        );
    }
    dane::from_slice(&output.stdout)
        .unwrap_or_else(|error| panic!("`{}` printed no JSON ({error}): {}", command(), String::from_utf8_lossy(&output.stdout)))
}

/// The one cause of `causes` that `name` names: its id, or
/// `<operation>/<id>` for the one a functionality declares. An id several
/// functionalities declare in other words, or with another envelope, is
/// refused until the test names which it means.
#[track_caller]
pub fn named<'a>(causes: &'a [Cause], name: &str) -> &'a Cause {
    found(causes, name).unwrap_or_else(|why| panic!("{why}"))
}

/// The one cause of `causes` that `name` names, as [`named`] reads it, or
/// why there is none.
fn found<'a>(causes: &'a [Cause], name: &str) -> Result<&'a Cause, String> {
    let (operation, id) = match name.rsplit_once('/') {
        Some((operation, id)) => (Some(operation), id),
        None => (None, name),
    };
    let mut declaring = causes.iter().filter(|cause| cause.id == id && operation.is_none_or(|operation| cause.operation == operation));
    let Some(first) = declaring.next() else {
        return Err(format!("none of the {} causes listed is {name}", causes.len()));
    };
    match declaring.find(|other| !other.says_as(first)) {
        Some(other) => Err(format!(
            "{} and {} both declare the cause {id}, in other words or with another envelope: name the one meant, `{}/{id}` or `{}/{id}`",
            first.operation, other.operation, first.operation, other.operation
        )),
        None => Ok(first),
    }
}

/// A cause the built program `bin` declares, named as [`named`] reads a
/// name: built where it is written (`static`), read from the program's
/// listing the first time it is used, and used as the [`Cause`] it names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Declared {
    bin: &'static str,
    name: &'static str,
}

impl Declared {
    /// The cause `name` of the built program `bin`.
    pub const fn new(bin: &'static str, name: &'static str) -> Self {
        Self { bin, name }
    }

    /// The name it was given: an id, or `<operation>/<id>`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The cause it names, from the program's listing.
    #[track_caller]
    pub fn cause(&self) -> &'static Cause {
        found(declared_causes(self.bin), self.name).unwrap_or_else(|why| panic!("`{} --json errors list`: {why}", self.bin))
    }
}

impl Deref for Declared {
    type Target = Cause;

    fn deref(&self) -> &Cause {
        self.cause()
    }
}
