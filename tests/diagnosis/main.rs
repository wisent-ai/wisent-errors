//! `wisent-errors --product <file> doctor [--json]`: every functionality of
//! the crate's command line tried now on this machine for the product the
//! product file names, each said as working with what was seen, failing
//! with what failed and its fix, or not tried and why (docs/diagnosis.md);
//! and `wisent-errors doctor check <errors-list.json> <doctor.json>`, which
//! a product's CI runs to hold what its `doctor --json` printed to the
//! functionalities its `errors list --json` declares.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis --test diagnosis
//!
//! - Rule 4: both are the crate's real command line,
//!   `crate::own_bin!(wisent-errors)`, run as a process with its
//!   environment cleared and given only HOME, XDG_CONFIG_HOME,
//!   XDG_STATE_HOME, XDG_CACHE_HOME, XDG_DATA_HOME and TMPDIR inside the
//!   case's own directory under `KOMPILATOR_TARGET_TMPDIR`, and
//!   `WISENT_TELEMETRY_HOME`, the product's own override of where telemetry
//!   keeps its files (with `WISENT_TELEMETRY_COLLECTOR_URL` and
//!   `WISENT_SUPPORT_URL`, its overrides of the collector and support, set
//!   where a step names one it refuses). The product has no other backend.
//!   The doctor sends nothing, so no collector or support is reached. The
//!   files `doctor check` holds to each other are what the command's own
//!   `errors list --json` and `doctor --json` printed, each changed only
//!   where a step shows a refusal. No case calls the library.
//! - Rule 5: each step reads back the exit status, the whole output or the
//!   whole three-line refusal, and the files on disk: the doctor's probe of
//!   the store leaves the directory it made and nothing in it, a damaged
//!   consent file is left byte-identical, a store below a file is left with
//!   nothing created under the file, and every file `doctor check` reads is
//!   left as it was.
//! - Rule 7: one test per command, each its story: the doctor working,
//!   failing for a user's settings, failing for a store it cannot write, in
//!   JSON, and refusing an operand; `doctor check` passing the doctor's own
//!   findings, then each refusal it can give.
//! - Rule 9: every line, refusal and status here was read from live runs of
//!   `wisent-errors` built from this tree (2026-11-21 18:43, features
//!   cli-output, telemetry and diagnosis). They were probed by hand with
//!   `env -i`, HOME, TMPDIR and WISENT_TELEMETRY_HOME under target/probe
//!   (`doctor` over a fresh store, `doctor check` short of an operand), and
//!   that build's run of this target passed both cases. What the operating
//!   system answers is asked of it the same way in this process.

#[path = "../support/names.rs"]
mod names;

use std::path::{Path, PathBuf};
use std::process::Command;

use dane::{json, Value};

mod doctor;

/// A diagnosis where everything works, EXIT_SUCCESS: https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
const SUCCESS: i32 = 0;
/// A diagnosis where something fails, EXIT_FAILURE: https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
const FAILURE: i32 = 1;
/// A command line refused for its own form, as clap's usage errors exit:
/// https://docs.rs/clap/latest/clap/error/struct.Error.html#method.exit
const USAGE: i32 = 2;

const PRODUCT: &str = "example-product";

/// The case's directory, its home and its product file.
struct Case {
    root: PathBuf,
    home: PathBuf,
    product: PathBuf,
    set: Vec<(&'static str, String)>,
}

impl Case {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("KOMPILATOR_TARGET_TMPDIR")).join("diagnosis").join(format!("{name}-{}", std::process::id()));
        if let Err(error) = std::fs::remove_dir_all(&root) {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{} is there before the case and cannot be removed: {error}", root.display());
        }
        let home = root.join("home");
        for directory in [&home, &root.join("tmp")] {
            std::fs::create_dir_all(directory).expect("the case's directories");
        }
        let product = root.join("product.json");
        std::fs::write(&product, json!({ "id": PRODUCT, "app_id": "example-product-cli", "version": "1.0.0" }).to_string()).expect("the product file");
        let state = home.join("telemetry").display().to_string();
        Self { root, home, product, set: vec![("WISENT_TELEMETRY_HOME", state)] }
    }

    fn set(&mut self, variable: &'static str, value: &str) {
        self.unset(variable);
        self.set.push((variable, value.to_owned()));
    }

    fn unset(&mut self, variable: &'static str) {
        self.set.retain(|(name, _)| *name != variable);
    }

    /// `wisent-errors --product <the case's file> <words>`.
    fn run(&self, words: &[&str]) -> (i32, String, String) {
        let product = self.product.display().to_string();
        let mut all = vec!["--product", product.as_str()];
        all.extend_from_slice(words);
        self.bare(&all)
    }

    /// `wisent-errors <words>`: its status, stdout and stderr.
    fn bare(&self, words: &[&str]) -> (i32, String, String) {
        let mut command = Command::new(crate::own_bin!(wisent-errors));
        command
            .args(words)
            .current_dir(&self.root)
            .env_clear()
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", self.home.join(".config"))
            .env("XDG_STATE_HOME", self.home.join(".local/state"))
            .env("XDG_CACHE_HOME", self.home.join(".cache"))
            .env("XDG_DATA_HOME", self.home.join(".local/share"))
            .env("TMPDIR", self.root.join("tmp"));
        for (variable, value) in &self.set {
            command.env(variable, value);
        }
        let output = command.output().expect("the wisent-errors command starts");
        let Some(status) = output.status.code() else {
            panic!("wisent-errors {words:?} ended without a status: {:?}", output.status);
        };
        (
            status,
            String::from_utf8(output.stdout).expect("the command prints UTF-8"),
            String::from_utf8(output.stderr).expect("the command says UTF-8"),
        )
    }

    /// The file `name` in the case's directory, as text.
    fn read(&self, name: &str) -> String {
        let path = self.root.join(name);
        match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => panic!("{} cannot be read: {error}", path.display()),
        }
    }

    fn write(&self, name: &str, text: &str) {
        std::fs::write(self.root.join(name), text).expect("a file of the case");
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        // A panic here, while a failed test unwinds, would abort the run.
        if let Err(error) = std::fs::remove_dir_all(&self.root) {
            eprintln!("the case directory {} could not be removed: {error}", self.root.display());
        }
    }
}

/// The three lines of a refusal, each ending its line.
fn refusal(sentence: &str, fix: &str, operation: &str, cause: &str, page: &str) -> String {
    format!(
        "Error: {sentence}\nfix: {fix}\ncause: {operation}.{cause}; https://github.com/wisent-ai/wisent-errors/blob/main/docs/errors/{page}.md#{}-{cause}\n",
        operation.replace('.', "-")
    )
}

/// Every functionality the doctor says, in its order, and why it does not
/// try the ones it skips.
const SAID: [(&str, Option<&str>); 15] = [
    ("wisent_errors.command.arguments", Some("it read this command line to start the diagnosis")),
    ("wisent_errors.command.product", None),
    ("wisent_errors.cli_output.read_json", Some("the product file is read through it, so the product file's line says whether it works")),
    ("wisent-errors.telemetry.consent", None),
    ("wisent-errors.telemetry.record", None),
    ("wisent-errors.telemetry.store", None),
    ("wisent-errors.telemetry.deliver", None),
    ("wisent-errors.telemetry.export", Some("it writes a file the user names, so only `telemetry export` writes one")),
    ("wisent_errors.envelope.build", Some("it builds the envelope of a failure a product reports, so only `telemetry failure` builds one")),
    ("wisent-errors.support.report", Some("it files a report a person at support reads, so only `support report` files one")),
    ("wisent-errors.support.status", None),
    ("wisent-errors.support.exchange", None),
    ("wisent_errors.command.check", Some("it reads the files a product's CI names, so only `doctor check` and `warnings check` read them")),
    ("wisent_errors.cli_output.diagnose", Some("it is this diagnosis, which says a probe that fails without saying why in that probe's own line")),
    ("wisent_errors.cli_output.print", Some("the diagnosis is printed through it, so a standard output it cannot write is this command's own refusal")),
];

/// What one tried functionality was found to be.
enum Found {
    Works(String),
    /// Its failure point, detail and remedy; every failure here is `config`.
    Fails(&'static str, String, String),
}

/// The finding of each functionality the doctor tries.
type Tried = [(&'static str, Found); 7];

fn found<'a>(tried: &'a Tried, id: &str) -> &'a Found {
    match tried.iter().find(|(name, _)| *name == id) {
        Some((_, found)) => found,
        None => panic!("the case names no finding for {id}"),
    }
}

/// The doctor's lines, as it prints them without `--json`.
fn lines(tried: &Tried) -> String {
    let said: Vec<String> = SAID
        .iter()
        .map(|(id, skipped)| match skipped {
            Some(why) => format!("skipped {id}: {why}"),
            None => match found(tried, id) {
                Found::Works(observed) => format!("ok      {id}: {observed}"),
                Found::Fails(_, detail, remedy) => format!("failed  {id}: {detail}; fix: {remedy}"),
            },
        })
        .collect();
    format!("{}\n", said.join("\n"))
}

/// The doctor's findings, as `--json` prints them.
fn findings(tried: &Tried) -> Value {
    Value::Array(
        SAID.iter()
            .map(|(id, skipped)| match skipped {
                Some(why) => json!({ "operation": id, "state": "skipped", "why": why }),
                None => match found(tried, id) {
                    Found::Works(observed) => json!({ "operation": id, "state": "works", "observed": observed }),
                    Found::Fails(point, detail, remedy) => json!({ "operation": id, "state": "fails", "failure_point": point, "error_code": "config", "detail": detail, "remedy": remedy }),
                },
            })
            .collect(),
    )
}

const PUBLIC_COLLECTOR: &str = "events go to https://telemetry.wisent.com/api/analytics/mobile/collect, named by wisent-errors";
const PUBLIC_SUPPORT: &str = "reports go to https://support.wisent.com/v1/public/reports, named by wisent-errors";

#[test]
fn doctor_tries_every_functionality_and_says_what_failed_and_its_fix() {
    doctor::doctor_tries_every_functionality_and_says_what_failed_and_its_fix();
}

#[test]
fn doctor_check_holds_the_findings_to_the_errors_list() {
    doctor::doctor_check_holds_the_findings_to_the_errors_list();
}

/// A probe that fails with an envelope carrying no remedy, or neither a
/// detail nor a remedy: the diagnosis says it as its own refusal, naming the
/// functionality and what the envelope lacks, so every failure it prints
/// says what failed and what fixes it. A probe that says both is kept as it
/// failed.
#[test]
fn a_probe_failing_without_saying_why_is_refused() {
    use wisent_errors::diagnosis::{diagnose, Check, Probe, State};
    use wisent_errors::failures::CLI_OUTPUT_READ_JSON;
    use wisent_errors::{Code, Failure};

    fn bare() -> Result<String, Failure> {
        Err(Failure::new("example.probe", Code::Unknown, "example-product").expect("a valid envelope"))
    }
    fn detailed() -> Result<String, Failure> {
        let mut failure = Failure::new("example.probe", Code::Unknown, "example-product").expect("a valid envelope");
        failure.detail = Some("reading the example: it is not there".to_owned());
        Err(failure)
    }
    fn explained() -> Result<String, Failure> {
        let mut failure = Failure::new("example.probe", Code::Config, "example-product").expect("a valid envelope");
        failure.detail = Some("reading the example: it is not there".to_owned());
        failure.remedy = Some("write the example".to_owned());
        Err(failure)
    }
    for (probe, missing) in [(bare as fn() -> Result<String, Failure>, "neither a detail nor a remedy"), (detailed, "no remedy")] {
        let found = diagnose(&[Check { operation: &CLI_OUTPUT_READ_JSON, probe: Probe::Run(probe) }]);
        let State::Fails(failed) = &found[0].state else { panic!("a failing probe was not said as failing") };
        assert!(failed.detail().contains(&format!("carries {missing}, so the diagnosis could not say what failed or what fixes it")), "{}", failed.detail());
        assert!(failed.detail().contains(CLI_OUTPUT_READ_JSON.id), "the refusal names the functionality: {}", failed.detail());
        assert!(failed.remedy().contains("raise the probe's failure from a declared cause"), "{}", failed.remedy());
        assert_eq!(failed.failure().context.get("cause").map(String::as_str), Some("probe-failure-unexplained"), "{:?}", failed.failure().context);
    }
    let found = diagnose(&[Check { operation: &CLI_OUTPUT_READ_JSON, probe: Probe::Run(explained) }]);
    let State::Fails(failed) = &found[0].state else { panic!("a failing probe was not said as failing") };
    assert_eq!((failed.detail(), failed.remedy()), ("reading the example: it is not there", "write the example"), "a probe that says both is kept as it failed");
}
