//! The library's `testing` module, what a product's tests hold its words to: a
//! text whole to a template whose holes owe a character and whose maybes owe
//! none, every value of a template named, lines matched each once, a
//! refusal's envelope held whole to the cause a program lists, an id two
//! functionalities declare in other words named with its functionality, and
//! a dependency's declaration held as the program would list it.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis,testing --test testing
//!
//! - Rule 4: the listing and the refusal held are the crate's real command
//!   line's (`crate::own_bin!` of this repository's binary), run as a
//!   process with its environment cleared and a home of the case's own
//!   under `KOMPILATOR_TARGET_TMPDIR`; the envelope held is built from that
//!   refusal's words, as a product prints them under `--json`. The library,
//!   its functionality ids and its program are read from the names module
//!   (`crate::names::library`, `LIBRARY_ID`, `LIBRARY_PROGRAM`).
//! - Rule 6: each refusal of the module (a text that is not whole, a value
//!   left unnamed, an envelope that is not its cause's, an id declared in
//!   other words, a program that lists nothing) is held as its whole
//!   sentence, each naming what it refused, what it found and what fixes it.
//! - Rule 7: one test per function of the module and its story.

#[path = "../support/names.rs"]
mod names;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::process::Command;

use dane::Value;
use names::library::failures::{ENVELOPE_BUILD, ENVELOPE_BUILD_FAILURE_POINT_ABSENT};
use names::library::testing::{
    answered_as, answered_whole, assert_whole, declared_causes, each_once, fill, fill_with, held, hole, listed, named, refusal_template,
    whole, Cause, HOLE,
};
use names::{LIBRARY_ID, LIBRARY_PROGRAM};

/// What `run` panicked with, which it must.
fn refusal_of(run: impl FnOnce()) -> String {
    let refused = catch_unwind(AssertUnwindSafe(run)).expect_err("it is refused");
    match (refused.downcast_ref::<String>(), refused.downcast_ref::<&str>()) {
        (Some(said), _) => said.clone(),
        (None, Some(said)) => (*said).to_owned(),
        (None, None) => panic!("the refusal says no words"),
    }
}

/// The library's command line run with `words` in a home of the case's own: its status, stdout
/// and stderr.
fn run(case: &str, words: &[&str]) -> (i32, String, String) {
    let home = PathBuf::from(env!("KOMPILATOR_TARGET_TMPDIR")).join("testing").join(format!("{case}-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("the case's home is made");
    let output = Command::new(crate::own_bin!(wisent-errors))
        .args(words)
        .env_clear()
        .env("HOME", &home)
        .env("TMPDIR", &home)
        .output()
        .expect("the library's command line starts");
    std::fs::remove_dir_all(&home).expect("the case's home is removed");
    (
        output.status.code().expect("the command ends with a status"),
        String::from_utf8(output.stdout).expect("the command prints UTF-8"),
        String::from_utf8(output.stderr).expect("the command says UTF-8"),
    )
}

/// What the crate's own command line lists, as `errors list` prints it, run
/// in the home of `case`.
fn listing(case: &str) -> Value {
    let (status, stdout, stderr) = run(case, &["errors", "list"]);
    assert_eq!((status, stderr.as_str()), (0, ""), "{stdout}");
    dane::from_str(&stdout).expect("`errors list` prints JSON")
}

#[test]
fn whole_holds_a_text_to_its_template_a_hole_owing_a_character_and_a_maybe_none() {
    assert!(!whole("removing {hole}: done", "removing : done"), "a hole stands for at least one character");
    assert!(whole("removing {maybe}: done", "removing : done"));
    assert!(whole("removing {maybe}: done", "removing the cache: done"));
    // Words a hole takes may hold what follows it: every placing is tried.
    assert!(whole("{hole}; fix: {hole}", "a; fix: b; fix: c"));
    assert!(whole("{hole}x{hole}", "xxa"));
    assert!(whole("łódź {hole} ż", "łódź ó ż"));
    assert!(!whole("{hole}", ""));
    assert!(!whole("done", "done\n"), "the text ends where the template ends");
    assert!(!whole("done", "not done"), "the text starts where the template starts");
}

#[test]
fn assert_whole_passes_a_whole_text_and_refuses_another_naming_both() {
    assert_whole("reading {hole} at line {hole}", "reading a.json at line 3");
    assert_eq!(
        refusal_of(|| assert_whole("reading {hole}", "writing a.json")),
        "the text is not, whole,\nreading {hole}\n(each {hole} one or more characters and each {maybe} any run of the words of the run, a dependency, the system or the clock); it is:\nwriting a.json"
    );
}

#[test]
fn fill_names_every_value_and_refuses_a_template_value_left_out() {
    let template = "removing {path}: {error}; observed: {path} is {state}";
    assert_eq!(fill(template, &[("path", "/a"), ("error", HOLE), ("state", "a file")]), "removing /a: {hole}; observed: /a is a file");
    assert_eq!(
        refusal_of(|| {
            fill(template, &[("path", "/a")]);
        }),
        r#""removing {path}: {error}; observed: {path} is {state}" holds the placeholder(s) {error}, {state} that [("path", "/a")] gives no value for: give each its value, or {hole} where the run or a dependency decides it"#
    );
}

#[test]
fn fill_with_gives_every_value_left_out_the_stand_in_and_keeps_what_is_no_placeholder() {
    let template = "removing {path}: {error}; observed: {path} is {state}";
    assert_eq!(fill_with(template, &[("path", "/a")], HOLE), "removing /a: {hole}; observed: /a is {hole}");
    assert_eq!(fill_with("reading {path} as {Path} or {value:?}", &[], HOLE), "reading {hole} as {Path} or {value:?}");
}

#[test]
fn each_once_matches_every_line_to_a_template_of_its_own() {
    // The first line fits both templates; only giving it to the second leaves each a line.
    assert!(each_once(&["{hole}", "a"], &["a", "b"]));
    assert!(!each_once(&["a", "a"], &["a", "b"]));
    assert!(!each_once(&["a"], &["a", "a"]), "a line no template matches is refused");
    assert!(!each_once(&["a", "b"], &["a"]), "a template no line matches is refused");
}

#[test]
fn hole_keeps_a_value_of_its_kind_and_names_both_kinds_otherwise() {
    assert_eq!(hole(&Value::from("4f2a"), "string"), Value::from("4f2a"));
    assert_eq!(hole(&Value::Null, "string"), Value::from("{hole}: a string expected, a null found"));
}

#[test]
fn held_holds_a_refusal_whole_to_the_cause_its_program_lists_and_names_where_it_is_not() {
    let causes = listed(&listing("held-listing"));
    let cause = named(&causes, &format!("{LIBRARY_ID}.command.arguments/option-unknown"));
    assert_eq!((cause.id(), cause.code(), cause.exit(), cause.usage()), ("option-unknown", "refused", 2, true));

    let (status, stdout, stderr) = run("refused", &["errors", "page", "--json"]);
    assert_eq!((status, stdout.as_str()), (cause.exit(), ""), "{stderr}");
    let usage = format!("{LIBRARY_PROGRAM} errors page");
    let values = [("command", "errors page"), ("quoted_option", "\"--json\""), ("options", "none"), ("usage", usage.as_str())];
    let mut lines = stderr.lines();
    let (sentence, fix) = (lines.next().expect("the refusal's sentence"), lines.next().expect("the refusal's fix"));
    assert_whole(&format!("Error: {}", fill(&cause.sentence(), &values)), sentence);
    assert_whole(&format!("fix: {}", fill(cause.fix(), &values)), fix);
    assert_whole(&refusal_template(cause, &values), &format!("{}; fix: {}\n", &sentence["Error: ".len()..], &fix["fix: ".len()..]));

    // The envelope a product prints of that refusal under --json, and each field held.
    let answer = dane::json!({
        "cause": cause.id(),
        "code": cause.code(),
        "exit": status,
        "retryable": false,
        "sentence": &sentence["Error: ".len()..],
        "fix": &fix["fix: ".len()..],
    });
    assert!(held(&answer, cause, &values));
    answered_as("errors page --json", &answer, cause, &values);
    answered_whole("errors page --json", &answer, std::slice::from_ref(cause));
    let otherwise = |field: &str, value: Value| {
        let mut changed = answer.clone();
        changed[field] = value;
        changed
    };
    assert!(!held(&otherwise("exit", Value::from(1)), cause, &values), "an exit the cause does not declare");
    assert!(!held(&otherwise("retryable", Value::from(true)), cause, &values), "a usage refusal is never retryable");
    assert!(!held(&otherwise("code", Value::from("config")), cause, &values), "a code the cause does not declare");
    assert!(!held(&otherwise("detail", Value::from("more")), cause, &values), "a field an envelope does not hold");
    assert!(!held(&otherwise("fix", Value::from("run it again")), cause, &values), "a fix in other words");
    let exited = otherwise("exit", Value::from(1));
    assert_eq!(
        refusal_of(|| answered_as("errors page --json", &exited, cause, &values)),
        format!(
            "errors page --json is not the refusal {} of {} whole: its exit is 1, and the cause declares {}\nit answered: {exited}\nexpected: {}\nfix: {}",
            cause.id(),
            cause.operation(),
            cause.exit(),
            fill(&cause.sentence(), &values),
            fill(cause.fix(), &values)
        )
    );
    // A value the test leaves out is named, never made a hole.
    assert_eq!(
        refusal_of(|| {
            held(&answer, cause, &values[..3]);
        }),
        format!(
            "{:?} holds the placeholder(s) {{usage}} that {:?} gives no value for: give each its value, or {HOLE} where the run or a dependency decides it",
            cause.fix(),
            &values[..3]
        )
    );
}

#[test]
fn named_names_an_id_declared_in_other_words_with_its_functionality() {
    let arguments_id = format!("{LIBRARY_ID}.command.arguments");
    let arguments = listing("named-listing")
        .as_array()
        .expect("a list of functionalities")
        .iter()
        .find(|operation| operation["operation"] == arguments_id.as_str())
        .expect("the command line's arguments are listed")
        .clone();
    let mut alike = arguments.clone();
    alike["operation"] = Value::from("example.alike");
    let mut other = arguments.clone();
    other["operation"] = Value::from("example.other");
    for cause in other["causes"].as_array_mut().expect("its causes") {
        cause["remedy"] = Value::from("name the option {quoted_option} as `example --help` lists it");
    }
    let causes = listed(&Value::Array(vec![arguments.clone(), alike]));
    assert_eq!(named(&causes, "option-unknown").operation(), arguments_id, "an id declared alike is the one cause");
    let causes = listed(&Value::Array(vec![arguments, other]));
    assert_eq!(
        refusal_of(|| {
            named(&causes, "option-unknown");
        }),
        format!("{arguments_id} and example.other both declare the cause option-unknown, in other words or with another envelope: name the one meant, `{arguments_id}/option-unknown` or `example.other/option-unknown`")
    );
    assert_eq!(named(&causes, "example.other/option-unknown").fix(), "name the option {quoted_option} as `example --help` lists it");
}

#[test]
fn from_declaration_holds_a_dependency_declaration_as_its_program_would_list_it() {
    let cause = Cause::from_declaration(&ENVELOPE_BUILD, &ENVELOPE_BUILD_FAILURE_POINT_ABSENT, 1);
    let build = format!("{LIBRARY_ID}.envelope.build");
    assert_eq!((cause.operation(), cause.id()), (build.as_str(), "failure-point-absent"));
    let values = [("service", "example-service"), ("quoted_point", "\"\""), ("fallback", "Failure::or_fallback")];
    let raised = names::library::Declared::new(&ENVELOPE_BUILD_FAILURE_POINT_ABSENT, &values).to_string();
    assert_whole(&fill(&cause.refusal(), &values), &raised);
}

#[test]
fn declared_causes_refuses_a_program_that_lists_nothing_with_its_words() {
    // The crate's own command line prints JSON without being asked and takes no --json.
    let bin = crate::own_bin!(wisent-errors);
    let home = PathBuf::from(env!("KOMPILATOR_TARGET_TMPDIR")).join("testing").join(format!("unlisted-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("the case's home is made");
    // The run declared_causes makes, in the environment it gives it, so its words are the ones its refusal quotes.
    let ran = Command::new(bin)
        .args(["--json", "errors", "list"])
        .env_clear()
        .env("HOME", &home)
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("the library's command line starts");
    std::fs::remove_dir_all(&home).expect("the case's home is removed");
    assert!(!ran.status.success(), "the command line refuses --json");
    assert_eq!(
        refusal_of(|| {
            declared_causes(bin);
        }),
        format!(
            "`{bin} --json errors list` ended {}: {}{}",
            ran.status,
            String::from_utf8_lossy(&ran.stdout),
            String::from_utf8_lossy(&ran.stderr)
        )
    );
}
