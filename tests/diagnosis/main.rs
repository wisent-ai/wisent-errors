//! `--product <file> doctor [--json]`: every functionality of
//! the crate's command line tried now on this machine for the product the
//! product file names, each said as working with what was seen, failing
//! with what failed and its fix, or not tried and why (docs/diagnosis.md);
//! and `doctor check <errors-list.json> <doctor.json>`, which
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
//!   `names::TELEMETRY_HOME`, the product's own override of where telemetry
//!   keeps its files (with `names::COLLECTOR_URL` and
//!   `names::SUPPORT_URL`, its overrides of the collector and support, set
//!   where a step names one it refuses). The product has no other backend.
//!   The doctor sends nothing, so no collector or support is reached. The
//!   files `doctor check` holds to each other are what the command's own
//!   `errors list --json` and `doctor --json` printed, each changed only
//!   where a step shows a refusal. The separate probe test exercises the
//!   public library interface for products supplying their own probes.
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
//! - The operating system's words come from the same file operations in
//!   the case's directory.

#[path = "../support/names.rs"]
mod names;

use std::path::{Path, PathBuf};
use std::process::Command;

use dane::{json, Value};
use names::{
    ARGUMENTS, BUILD, CHECK, COLLECTOR_URL, CONSENT, DELIVER, DIAGNOSE, EXCHANGE, EXPORT,
    LIBRARY_PROGRAM, PRINT, PRODUCT_FILE, READ_JSON, RECORD, REPORT, STATUS, STORE, SUPPORT_URL, TELEMETRY_HOME,
};

mod doctor;

/// A diagnosis where everything works, EXIT_SUCCESS: https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
const SUCCESS: i32 = 0;
/// A diagnosis where something fails, EXIT_FAILURE: https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
const FAILURE: i32 = 1;
/// A command line refused for its own form, as clap's usage errors exit:
/// https://docs.rs/clap/latest/clap/error/struct.Error.html#method.exit
const USAGE: i32 = 2;

use names::{EXAMPLE_APP as APP, EXAMPLE_PRODUCT as PRODUCT};

/// The case's directory, its home and its product file.
struct Case {
    root: PathBuf,
    home: PathBuf,
    product: PathBuf,
    set: Vec<(&'static str, String)>,
}

impl Case {
    fn root(name: &str) -> PathBuf {
        PathBuf::from(env!("KOMPILATOR_TARGET_TMPDIR")).join("diagnosis").join(format!("{name}-{}", std::process::id()))
    }

    fn new(name: &str) -> Self {
        let root = Self::root(name);
        if let Err(error) = std::fs::remove_dir_all(&root) {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{} is there before the case and cannot be removed: {error}", root.display());
        }
        let home = root.join("home");
        for directory in [&home, &root.join("tmp")] {
            std::fs::create_dir_all(directory).expect("the case's directories");
        }
        let product = root.join("product.json");
        std::fs::write(&product, json!({ "id": PRODUCT, "app_id": APP, "version": "1.0.0" }).to_string()).expect("the product file");
        let state = home.join("telemetry").display().to_string();
        Self { root, home, product, set: vec![(TELEMETRY_HOME, state)] }
    }

    fn set(&mut self, variable: &'static str, value: &str) {
        self.unset(variable);
        self.set.push((variable, value.to_owned()));
    }

    fn unset(&mut self, variable: &'static str) {
        self.set.retain(|(name, _)| *name != variable);
    }

    /// Run the command for the case's product.
    fn run(&self, words: &[&str]) -> (i32, String, String) {
        let product = self.product.display().to_string();
        let mut all = vec!["--product", product.as_str()];
        all.extend_from_slice(words);
        self.bare(&all)
    }

    /// The command's status, stdout and stderr.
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
        let output = command.output().expect("the library command starts");
        let Some(status) = output.status.code() else {
            panic!("{LIBRARY_PROGRAM} {words:?} ended without a status: {:?}", output.status);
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
    format!("Error: {sentence}\nfix: {fix}\n{}\n", names::cause_line(operation, cause, page))
}

/// Every functionality the doctor says, in its order, and why it does not
/// try the ones it skips.
const SAID: [(&str, Option<&str>); 15] = [
    (ARGUMENTS, Some("it read this command line to start the diagnosis")),
    (PRODUCT_FILE, None),
    (READ_JSON, Some("the product file is read through it, so the product file's line says whether it works")),
    (CONSENT, None),
    (RECORD, None),
    (STORE, None),
    (DELIVER, None),
    (EXPORT, Some("it writes a file the user names, so only `telemetry export` writes one")),
    (BUILD, Some("it builds the envelope of a failure a product reports, so only `telemetry failure` builds one")),
    (REPORT, Some("it files a report a person at support reads, so only `support report` files one")),
    (STATUS, None),
    (EXCHANGE, None),
    (CHECK, Some("it reads the files a product's CI names, so only `doctor check` and `warnings check` read them")),
    (DIAGNOSE, Some("it is this diagnosis, which says a probe that fails without saying why in that probe's own line")),
    (PRINT, Some("the diagnosis is printed through it, so a standard output it cannot write is this command's own refusal")),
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
    use names::library::cli_output::read_json;
    use names::library::diagnosis::{diagnose, Check, Probe, State};
    use names::library::failures::CLI_OUTPUT_READ_JSON;
    use names::library::Failure;

    fn missing_file() -> PathBuf {
        Case::root("probe").join("absent.json")
    }

    // A product's probe may pass on both parts of the reader's refusal,
    // only one, or neither. In each case it must actually fail the read.
    fn probe<const DETAIL: bool, const REMEDY: bool>() -> Result<String, Failure> {
        read_json::<Value>(missing_file()).map(|value| value.to_string()).map_err(|error| {
            let values = error.values();
            let fields: Vec<_> = values.iter().map(|(name, value)| (*name, value.as_str())).collect();
            let mut failure = error.cause().failure(READ_JSON, PRODUCT, &fields);
            if !DETAIL {
                failure.detail = None;
            }
            if !REMEDY {
                failure.remedy = None;
            }
            failure
        })
    }

    let case = Case::new("probe");
    let path = missing_file();
    let shown = path.display();
    let missing = std::fs::metadata(&path).expect_err("the file is absent");
    let read = std::fs::read(&path).expect_err("the file is absent");
    let cwd = std::env::current_dir().expect("the process's working directory");
    let probes: [(Probe, Option<&str>); 4] = [
        (Probe::Run(probe::<false, false>), Some("neither a detail nor a remedy")),
        (Probe::Run(probe::<true, false>), Some("no remedy")),
        (Probe::Run(probe::<false, true>), Some("no detail")),
        (Probe::Run(probe::<true, true>), None),
    ];
    for (probe, omitted) in probes {
        let found = diagnose(&[Check { operation: &CLI_OUTPUT_READ_JSON, probe }]);
        let [finding] = found.as_slice() else { panic!("expected one finding") };
        assert_eq!(finding.operation.id, READ_JSON);
        let State::Fails(failed) = &finding.state else { panic!("the missing file must fail the probe") };
        let (point, code, cause, detail, remedy) = match omitted {
            Some(omitted) => (
                DIAGNOSE, "config", "probe-failure-unexplained",
                format!("trying {READ_JSON} for the diagnosis: its probe failed with an envelope that carries {omitted}, so the diagnosis could not say what failed or what fixes it; observed: failure_point {READ_JSON}, code not_found"),
                format!("raise the probe's failure from a declared cause of {READ_JSON}, which carries its detail and its remedy"),
            ),
            None => (
                READ_JSON, "not_found", "input-absent",
                format!("reading the JSON input {shown}: no file is at that path; observed: {shown} cannot be examined ({missing}); {} exists and holds 3 entries; the operating system answered {read}", case.root.display()),
                format!("name a file that exists, or write it first; a relative path is read from {}", cwd.display()),
            ),
        };
        let failure = failed.failure();
        assert_eq!((failure.failure_point.as_str(), failure.code.as_str()), (point, code));
        assert_eq!(failure.context.get("cause").map(String::as_str), Some(cause));
        assert_eq!(failed.detail(), detail);
        assert_eq!(failed.remedy(), remedy);
    }
    assert!(!path.exists());
}
