//! A refusal held whole to its cause: the JSON envelope a program prints
//! under `--json` (on stdout) and an API answers, every field of it, its
//! sentence and its fix as [`whole`] reads them; and the run that printed it.

use std::process::Output;

use dane::Value;

use super::declared::{named, Cause};
use super::whole::{fill, fill_with, whole, HOLE};

/// The fields of a refusal's envelope, each once and no other.
const ENVELOPE: [&str; 6] = ["cause", "code", "exit", "fix", "retryable", "sentence"];

/// Why `answer` is not an envelope of exactly the six fields naming the cause
/// `id` with `sentence` and `fix` whole, or nothing when it is.
fn unsaid(answer: &Value, id: &str, sentence: &str, fix: &str) -> Option<String> {
    let Some(fields) = answer.as_object() else {
        return Some("it is not a JSON object".to_owned());
    };
    let mut given: Vec<&str> = fields.keys().map(String::as_str).collect();
    given.sort_unstable();
    if given != ENVELOPE {
        return Some(format!("its fields are {given:?}, and an envelope's are {ENVELOPE:?}"));
    }
    if answer["cause"].as_str() != Some(id) {
        return Some(format!("its cause is {}, not {id}", answer["cause"]));
    }
    if !answer["sentence"].as_str().is_some_and(|said| whole(sentence, said)) {
        return Some(format!("its sentence is not, whole,\n{sentence}"));
    }
    if !answer["fix"].as_str().is_some_and(|said| whole(fix, said)) {
        return Some(format!("its fix is not, whole,\n{fix}"));
    }
    None
}

/// Why `answer` is not `cause`'s envelope whole, its sentence and fix filled
/// as `sentence` and `fix`, or nothing when it is: also its code, its exit
/// status and whether it is retryable (never a usage refusal) as declared.
fn unheld(answer: &Value, cause: &Cause, sentence: &str, fix: &str) -> Option<String> {
    if let Some(why) = unsaid(answer, cause.id(), sentence, fix) {
        return Some(why);
    }
    if answer["code"].as_str() != Some(cause.code()) {
        return Some(format!("its code is {}, and the cause declares {}", answer["code"], cause.code()));
    }
    if answer["exit"].as_i64() != Some(i64::from(cause.exit())) {
        return Some(format!("its exit is {}, and the cause declares {}", answer["exit"], cause.exit()));
    }
    let retryable = cause.retryable() && !cause.usage();
    if answer["retryable"].as_bool() != Some(retryable) {
        return Some(format!("its retryable is {}, and the cause declares {retryable}", answer["retryable"]));
    }
    None
}

/// Asserts `answer` is `cause`'s envelope whole, as [`unheld`] reads it.
#[track_caller]
fn hold(what: &str, answer: &Value, cause: &Cause, sentence: &str, fix: &str) {
    if let Some(why) = unheld(answer, cause, sentence, fix) {
        panic!(
            "{what} is not the refusal {} of {} whole: {why}\nit answered: {answer}\nexpected: {sentence}\nfix: {fix}",
            cause.id(),
            cause.operation()
        );
    }
}

/// Whether `answer`, a refusal's envelope as a program prints it under
/// `--json` and its API answers it, is `cause`'s whole: exactly the fields
/// `cause`, `code`, `exit`, `fix`, `retryable` and `sentence`, the first four
/// as the cause declares them (`retryable` never true for a usage refusal),
/// and its sentence and fix [`whole`] as the declaration says them,
/// [`fill`]ed with `values`.
#[track_caller]
pub fn held(answer: &Value, cause: &Cause, values: &[(&str, &str)]) -> bool {
    unheld(answer, cause, &fill(&cause.sentence(), values), &fill(cause.fix(), values)).is_none()
}

/// Asserts `answer`, the refusal `what` answered, is `cause`'s whole, as
/// [`held`] reads it, saying where it is not.
#[track_caller]
pub fn answered_as(what: &str, answer: &Value, cause: &Cause, values: &[(&str, &str)]) {
    hold(what, answer, cause, &fill(&cause.sentence(), values), &fill(cause.fix(), values));
}

/// Asserts `answer`, the refusal `what` answered (a route of an API, whose
/// values no test knows), names a cause of `causes` and is that cause's
/// whole as [`held`] reads it, every placeholder a [`HOLE`].
#[track_caller]
pub fn answered_whole(what: &str, answer: &Value, causes: &[Cause]) {
    let id = answer["cause"].as_str().unwrap_or_else(|| panic!("{what} answered no cause: {answer}"));
    let cause = named(causes, id);
    hold(what, answer, cause, &fill_with(&cause.sentence(), &[], HOLE), &fill_with(cause.fix(), &[], HOLE));
}

/// The envelope `output`, the run of `what` under `--json`, printed: the run
/// refused, its envelope on stdout, its process ending with the exit status
/// the envelope names, and nothing said on stderr.
#[track_caller]
fn envelope(what: &str, output: &Output) -> Value {
    let (stdout, stderr) = (String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    assert!(!output.status.success(), "{what} was not refused: {stdout}");
    assert!(stderr.is_empty(), "{what} said on stderr, where a refusal under --json says nothing:\n{stderr}");
    let answer: Value = dane::from_slice(&output.stdout).unwrap_or_else(|error| panic!("{what} printed no refusal as JSON ({error}): {stdout}"));
    assert_eq!(output.status.code().map(i64::from), answer["exit"].as_i64(), "{what} ended otherwise than its refusal says: {answer}");
    answer
}

/// Asserts `output`, the run of `what` under `--json`, was refused as
/// `cause` whole: the envelope on stdout as [`answered_as`] holds it, the
/// process ending with the cause's exit status, nothing on stderr. Answers
/// the envelope.
#[track_caller]
pub fn refused_whole(what: &str, output: &Output, cause: &Cause, values: &[(&str, &str)]) -> Value {
    let answer = envelope(what, output);
    answered_as(what, &answer, cause, values);
    answer
}

/// Asserts `output`, the run of `what` under `--json`, was refused as the
/// cause `id` a dependency declares and the program does not list: the
/// envelope on stdout of exactly its six fields, naming `id`, its sentence
/// and fix [`whole`] as `sentence` and `fix`, the process ending with the
/// exit status it names, nothing on stderr. Answers the envelope.
#[track_caller]
pub fn refused_by(what: &str, output: &Output, id: &str, sentence: &str, fix: &str) -> Value {
    let answer = envelope(what, output);
    if let Some(why) = unsaid(&answer, id, sentence, fix) {
        panic!("{what} is not the refusal {id} whole: {why}\nit answered: {answer}\nexpected: {sentence}\nfix: {fix}");
    }
    answer
}

/// The line a refusal of `cause` prints where it is not JSON:
/// `<failed>: <cause>; observed: <observed>; fix: <remedy>` and its line
/// break, [`fill`]ed with `values`, to hold a printed line to with [`whole`].
#[track_caller]
pub fn refusal_template(cause: &Cause, values: &[(&str, &str)]) -> String {
    format!("{}\n", fill(&cause.refusal(), values))
}
