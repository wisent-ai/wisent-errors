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
//!   line's (`crate::library_bin!()`), run as a process with its environment
//!   cleared and a home of the case's own under `KOMPILATOR_TARGET_TMPDIR`.
//!   The envelope is the CLI's answer to `--json errors page`, changed only
//!   where a step tests an altered field. The library, its functionality
//!   ids and its program are read from the names module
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
use names::library::failures::{self, ENVELOPE_BUILD, ENVELOPE_BUILD_FAILURE_POINT_ABSENT};
use names::library::testing::{
    answered_as, answered_whole, assert_whole, declared_causes, declared_causes_with_args, each_once, fill, fill_with,
    held, hole, listed, named, refusal_template, whole, Cause, HOLE,
};
use names::{ARGUMENTS, LIBRARY_ID, LIBRARY_PROGRAM};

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
    let output = Command::new(crate::library_bin!())
        .args(words)
        .env_clear()
        .current_dir(&home)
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

const OPTION_VALUES: [(&str, &str); 4] = [
    ("command", "errors page"),
    ("quoted_option", "\"--json\""),
    ("options", "none"),
    ("usage", concat!(crate::library_program!(), " errors page")),
];

fn option_cause() -> &'static Cause {
    named(declared_causes(crate::library_bin!()), &format!("{ARGUMENTS}/option-unknown"))
}

fn option_answer(case: &str) -> Value {
    let (status, stdout, stderr) = run(case, &["--json", "errors", "page"]);
    assert_eq!((status, stderr.as_str()), (2, ""), "{stdout}");
    let answer: Value = dane::from_str(&stdout).expect("the CLI prints its refusal envelope");
    assert_eq!(answer, dane::json!({
        "cause": "option-unknown", "code": "refused", "exit": status,
        "retryable": false, "sentence": option_sentence(), "fix": option_fix(),
    }));
    answer
}

fn option_sentence() -> String {
    format!("reading the options of `{LIBRARY_PROGRAM} errors page`: \"--json\" is not an option the command takes; observed: its options are none")
}

fn option_fix() -> String {
    format!("drop \"--json\", or write in its place an option the command takes, as in `{LIBRARY_PROGRAM} errors page`")
}

#[test]
fn held_holds_a_refusal_whole_to_the_cause_its_program_lists_and_names_where_it_is_not() {
    let cause = option_cause();
    let answer = option_answer("held");
    let values = OPTION_VALUES;
    assert!(held(&answer, cause, &values));
    for (field, wrong) in [
        ("exit", Value::from(1)),
        ("retryable", Value::from(true)),
        ("code", Value::from("config")),
        ("detail", Value::from("more")),
        ("fix", Value::from("run it again")),
        ("sentence", Value::from("unrecognized option")),
        ("cause", Value::from("command-absent")),
    ] {
        let mut changed = answer.clone();
        changed[field] = wrong;
        assert!(!held(&changed, cause, &values), "changed {field}: {changed}");
    }
    // A value the test leaves out is named, never made a hole.
    assert_eq!(
        refusal_of(|| {
            held(&answer, cause, &values[..3]);
        }),
        format!(
            "{:?} holds the placeholder(s) {{usage}} that {:?} gives no value for: give each its value, or {HOLE} where the run or a dependency decides it",
            "drop {quoted_option}, or write in its place an option the command takes, as in `{usage}`",
            &values[..3]
        )
    );
}

#[test]
fn answered_as_requires_the_declared_exit_and_words() {
    let cause = option_cause();
    let mut answer = option_answer("answered-as");
    answered_as("--json errors page", &answer, cause, &OPTION_VALUES);
    answer["exit"] = Value::from(1);
    assert_eq!(
        refusal_of(|| answered_as("--json errors page", &answer, cause, &OPTION_VALUES)),
        format!(
            "--json errors page is not the refusal option-unknown of {ARGUMENTS} whole: its exit is 1, and the cause declares 2\nit answered: {answer}\nexpected: {}\nfix: {}",
            option_sentence(), option_fix()
        )
    );
}

#[test]
fn answered_whole_requires_a_complete_sentence_even_without_known_values() {
    let causes = declared_causes(crate::library_bin!());
    let mut answer = option_answer("answered-whole");
    answered_whole("--json errors page", &answer, causes);
    // Unlike the final hole, the start of the sentence must match literally.
    answer["sentence"] = Value::from(format!("unexpected: {}", option_sentence()));
    let sentence = format!("reading the options of `{LIBRARY_PROGRAM} {{hole}}`: {{hole}} is not an option the command takes; observed: its options are {{hole}}");
    let fix = "drop {hole}, or write in its place an option the command takes, as in `{hole}`";
    assert_eq!(
        refusal_of(|| answered_whole("--json errors page", &answer, causes)),
        format!("--json errors page is not the refusal option-unknown of {ARGUMENTS} whole: its sentence is not, whole,\n{sentence}\nit answered: {answer}\nexpected: {sentence}\nfix: {fix}")
    );
}

#[test]
fn refusal_template_keeps_the_whole_line_and_its_line_break() {
    let cause = option_cause();
    let answer = option_answer("template");
    let sentence = answer["sentence"].as_str().expect("the refusal's sentence");
    let fix = answer["fix"].as_str().expect("the refusal's fix");
    assert_eq!(refusal_template(cause, &OPTION_VALUES), format!("{sentence}; fix: {fix}\n"));
    assert_eq!(
        refusal_of(|| { refusal_template(cause, &OPTION_VALUES[..3]); }),
        format!(
            "{:?} holds the placeholder(s) {{usage}} that {:?} gives no value for: give each its value, or {HOLE} where the run or a dependency decides it",
            format!("reading the options of `{LIBRARY_PROGRAM} {{command}}`: {{quoted_option}} is not an option the command takes; observed: its options are {{options}}; fix: drop {{quoted_option}}, or write in its place an option the command takes, as in `{{usage}}`"),
            &OPTION_VALUES[..3]
        )
    );
    let (status, stdout, stderr) = run("refused", &["errors", "page", "--json"]);
    assert_eq!((status, stdout.as_str()), (2, ""), "{stderr}");
    let cause_line = names::cause_line(ARGUMENTS, "option-unknown", "command");
    assert_eq!(stderr, format!("Error: {sentence}\nfix: {fix}\n{cause_line}\n"));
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
fn declared_causes_discovers_the_catalogue_or_reports_why_the_program_refused() {
    let operations = [
        &failures::COMMAND_ARGUMENTS, &failures::COMMAND_PRODUCT, &failures::COMMAND_CHECK,
        &failures::CLI_OUTPUT_READ_JSON, &failures::CLI_OUTPUT_PRINT, &failures::CLI_OUTPUT_DIAGNOSE,
        &failures::ENVELOPE_BUILD, &failures::TELEMETRY_RECORD, &failures::TELEMETRY_CONSENT,
        &failures::TELEMETRY_DELIVER, &failures::SUPPORT_REPORT, &failures::SUPPORT_STATUS,
        &failures::TELEMETRY_EXPORT, &failures::TELEMETRY_STORE, &failures::SUPPORT_EXCHANGE,
    ];
    let expected: Vec<_> = operations.into_iter().flat_map(|operation| {
        operation.causes.iter().map(move |cause| Cause::from_declaration(operation, cause, 1))
    }).collect();
    let discovered = declared_causes(crate::library_bin!());
    assert_eq!(discovered, expected.as_slice());
    let cause = named(discovered, "option-unknown");
    assert_eq!((cause.operation(), cause.id(), cause.code(), cause.exit(), cause.usage(), cause.retryable()),
               (ARGUMENTS, "option-unknown", "refused", 2, true, false));

    // The same program under a command that takes no --json option must
    // report its own refusal, not return the cached successful listing.
    let bin = crate::library_bin!();
    let cause_line = names::cause_line(ARGUMENTS, "option-unknown", "command");
    assert_eq!(
        refusal_of(|| { declared_causes_with_args(bin, &["errors", "page"]); }),
        format!(
            "`{bin} errors page --json errors list` ended exit status: 2; observed: Error: {}\nfix: {}\n{cause_line}\nfix: run the program with arguments that accept `--json errors list` and print its catalogue on standard output",
            option_sentence(), option_fix()
        )
    );
}
