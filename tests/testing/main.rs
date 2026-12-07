//! `wisent_errors::testing`, what a product's tests hold its words to: a
//! text whole to a template whose holes owe a character and whose maybes owe
//! none, every value of a template named, lines matched each once, a
//! refusal's envelope held whole to the cause a program lists, an id two
//! functionalities declare in other words named with its functionality, and
//! a dependency's declaration held as the program would list it.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis,testing --test testing
//!
//! - Rule 4: the listing and the refusal held are the crate's real command
//!   line's (`crate::own_bin!(wisent-errors)`), run as a process with its
//!   environment cleared and a home of the case's own under
//!   `CARGO_TARGET_TMPDIR`; the envelope held is built from that refusal's
//!   words, as a product prints them under `--json`.
//! - Rule 6: each refusal of the module (a value left unnamed, an id declared
//!   in other words, a program that lists nothing) is read whole enough to
//!   name what it refuses.

#[path = "../support/names.rs"]
mod names;

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::process::Command;

use dane::Value;
use wisent_errors::failures::{ENVELOPE_BUILD, ENVELOPE_BUILD_FAILURE_POINT_ABSENT};
use wisent_errors::testing::{
    answered_as, answered_whole, assert_whole, declared_causes, each_once, fill, fill_with, held, hole, listed, named, refusal_template,
    whole, Cause, HOLE,
};

/// What `run` panicked with, which it must.
fn refusal_of(run: impl FnOnce()) -> String {
    let refused = catch_unwind(AssertUnwindSafe(run)).expect_err("it is refused");
    match (refused.downcast_ref::<String>(), refused.downcast_ref::<&str>()) {
        (Some(said), _) => said.clone(),
        (None, Some(said)) => (*said).to_owned(),
        (None, None) => panic!("the refusal says no words"),
    }
}

/// `wisent-errors <words>` in a home of the case's own: its status, stdout
/// and stderr.
fn run(case: &str, words: &[&str]) -> (i32, String, String) {
    let home = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("testing").join(format!("{case}-{}", std::process::id()));
    std::fs::create_dir_all(&home).expect("the case's home is made");
    let output = Command::new(crate::own_bin!(wisent-errors))
        .args(words)
        .env_clear()
        .env("HOME", &home)
        .env("TMPDIR", &home)
        .output()
        .expect("the wisent-errors command starts");
    std::fs::remove_dir_all(&home).expect("the case's home is removed");
    (
        output.status.code().expect("the command ends with a status"),
        String::from_utf8(output.stdout).expect("the command prints UTF-8"),
        String::from_utf8(output.stderr).expect("the command says UTF-8"),
    )
}

/// What the crate's own command line lists, as `errors list` prints it.
fn listing() -> Value {
    let (status, stdout, stderr) = run("listing", &["errors", "list"]);
    assert_eq!((status, stderr.as_str()), (0, ""), "{stdout}");
    dane::from_str(&stdout).expect("`errors list` prints JSON")
}

fn a_hole_owes_a_character_and_a_maybe_none() {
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
    assert_whole("reading {hole} at line {hole}", "reading a.json at line 3");
    let said = refusal_of(|| assert_whole("reading {hole}", "writing a.json"));
    assert!(said.contains("reading {hole}") && said.contains("writing a.json"), "{said}");
}

fn every_value_of_a_template_is_named() {
    let template = "removing {path}: {error}; observed: {path} is {state}";
    assert_eq!(fill(template, &[("path", "/a"), ("error", HOLE), ("state", "a file")]), "removing /a: {hole}; observed: /a is a file");
    let said = refusal_of(|| {
        fill(template, &[("path", "/a")]);
    });
    assert!(said.contains("{error}, {state}"), "the refusal names each placeholder left out: {said}");
    assert_eq!(fill_with(template, &[("path", "/a")], HOLE), "removing /a: {hole}; observed: /a is {hole}");
    assert_eq!(fill_with("reading {path} as {Path} or {value:?}", &[], HOLE), "reading {hole} as {Path} or {value:?}");
}

fn each_line_is_matched_once() {
    // The first line fits both templates; only giving it to the second leaves each a line.
    assert!(each_once(&["{hole}", "a"], &["a", "b"]));
    assert!(!each_once(&["a", "a"], &["a", "b"]));
    assert!(!each_once(&["a"], &["a", "a"]), "a line no template matches is refused");
    assert!(!each_once(&["a", "b"], &["a"]), "a template no line matches is refused");
}

fn a_hole_of_a_record_keeps_a_value_of_its_kind() {
    assert_eq!(hole(&Value::from("4f2a"), "string"), Value::from("4f2a"));
    assert_eq!(hole(&Value::Null, "string"), Value::from("{hole}: a string expected, a null found"));
}

fn a_refusal_is_held_whole_to_the_cause_its_program_lists() {
    let causes = listed(&listing());
    let cause = named(&causes, "wisent_errors.command.arguments/option-unknown");
    assert_eq!((cause.id(), cause.code(), cause.exit(), cause.usage()), ("option-unknown", "refused", 2, true));

    let (status, stdout, stderr) = run("refused", &["errors", "page", "--json"]);
    assert_eq!((status, stdout.as_str()), (cause.exit(), ""), "{stderr}");
    let values = [("command", "errors page"), ("quoted_option", "\"--json\""), ("options", "none"), ("usage", "wisent-errors errors page")];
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
    let said = refusal_of(|| answered_as("errors page --json", &otherwise("exit", Value::from(1)), cause, &values));
    assert!(said.contains("its exit is 1, and the cause declares 2"), "{said}");
    let said = refusal_of(|| {
        held(&answer, cause, &values[..3]);
    });
    assert!(said.contains("{usage}"), "a value the test leaves out is named, never a hole: {said}");
}

fn an_id_declared_in_other_words_is_named_with_its_functionality() {
    let arguments = listing()
        .as_array()
        .expect("a list of functionalities")
        .iter()
        .find(|operation| operation["operation"] == "wisent_errors.command.arguments")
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
    assert_eq!(named(&causes, "option-unknown").operation(), "wisent_errors.command.arguments", "an id declared alike is the one cause");
    let causes = listed(&Value::Array(vec![arguments, other]));
    let said = refusal_of(|| {
        named(&causes, "option-unknown");
    });
    assert!(said.contains("`wisent_errors.command.arguments/option-unknown` or `example.other/option-unknown`"), "{said}");
    assert_eq!(named(&causes, "example.other/option-unknown").fix(), "name the option {quoted_option} as `example --help` lists it");
}

fn a_dependency_declaration_is_held_as_its_program_would_list_it() {
    let cause = Cause::from_declaration(&ENVELOPE_BUILD, &ENVELOPE_BUILD_FAILURE_POINT_ABSENT, 1);
    assert_eq!((cause.operation(), cause.id()), ("wisent_errors.envelope.build", "failure-point-absent"));
    let values = [("service", "kupiec"), ("quoted_point", "\"\""), ("fallback", "Failure::or_fallback")];
    let raised = wisent_errors::Declared::new(&ENVELOPE_BUILD_FAILURE_POINT_ABSENT, &values).to_string();
    assert_whole(&fill(&cause.refusal(), &values), &raised);
}

fn a_program_that_lists_no_causes_is_refused_with_its_words() {
    // The crate's own command line prints JSON without being asked and takes no --json.
    let said = refusal_of(|| {
        declared_causes(crate::own_bin!(wisent-errors));
    });
    assert!(said.contains("--json errors list` ended") && said.contains("the command line names no command"), "{said}");
}

#[test]
fn testing_holds_each_text_and_refusal_whole_and_refuses_what_it_cannot_hold() {
    a_hole_owes_a_character_and_a_maybe_none();
    every_value_of_a_template_is_named();
    each_line_is_matched_once();
    a_hole_of_a_record_keeps_a_value_of_its_kind();
    a_refusal_is_held_whole_to_the_cause_its_program_lists();
    an_id_declared_in_other_words_is_named_with_its_functionality();
    a_dependency_declaration_is_held_as_its_program_would_list_it();
    a_program_that_lists_no_causes_is_refused_with_its_words();
}
