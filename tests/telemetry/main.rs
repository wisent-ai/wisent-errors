//! Telemetry and support as a product runs the library command. `Case` clears
//! the environment, runs in its own directory under `KOMPILATOR_TARGET_TMPDIR`
//! and records the command, its output and its status. The product file,
//! home, temporary directory and telemetry store all belong to that case.
//!
//! The release configuration supplies the real collector address and its
//! registered app id as public deployment settings, not credentials. Only
//! cases reaching the service require those settings. The support agent's
//! separate credential is used only in its HTTP header, never given to the
//! command or copied to the report.

#[path = "../support/names.rs"]
mod names;

mod consent;
mod delivery;
mod queued;
mod store;
mod support;

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex};

use dane::{json, Value};
use names::{ARGUMENTS, LIBRARY_PROGRAM, PRODUCT_FILE};

mod case;
pub use case::{Case, Ran};

mod serving;
pub use serving::{between, collector, elsewhere, os_read};

/// A command that ran, EXIT_SUCCESS: https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
pub const SUCCESS: i32 = 0;
/// A command that failed, EXIT_FAILURE: https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
pub const FAILURE: i32 = 1;
/// A command line refused for its own form, as clap's usage errors exit:
/// https://docs.rs/clap/latest/clap/error/struct.Error.html#method.exit
pub const USAGE: i32 = 2;
/// A failure worth running again unchanged, EX_UNAVAILABLE:
/// https://man.freebsd.org/cgi/man.cgi?query=sysexits
pub const RETRY: i32 = 69;

/// The product the cases' product file names.
pub use names::{EXAMPLE_APP as APP, EXAMPLE_PRODUCT as PRODUCT};
pub const VERSION: &str = "1.0.0";

/// Every command, as the command line's refusals list them.
pub const COMMANDS: &str = "telemetry status, telemetry level, telemetry on, telemetry off, telemetry failure, telemetry command, telemetry help, telemetry show, telemetry events, telemetry export, telemetry flush, support report, support status, doctor, doctor check, errors list, errors page, warnings list, warnings page, warnings check";

/// The discard port, where nothing listens on a host that runs no discard
/// service: https://www.rfc-editor.org/rfc/rfc863
pub const DISCARD_PORT: u16 = 9;

/// The discard port on this machine's loopback.
pub fn discard_address() -> String {
    format!("http://{}:{DISCARD_PORT}", std::net::Ipv4Addr::LOCALHOST)
}

pub use names::cause_line as cause;

/// The three lines of a refusal, as the command prints them.
pub fn refusal(sentence: &str, fix: &str, operation: &str, cause_id: &str, page: &str) -> Vec<String> {
    vec![format!("Error: {sentence}"), format!("fix: {fix}"), cause(operation, cause_id, page)]
}

/// Dispatch refuses missing and unknown commands before reading a product.
#[test]
fn the_command_line_says_which_word_it_cannot_read() {
    let mut case = Case::new("command-line");

    // No command: only an option, or nothing.
    let ran = case.bare(&["--text"]);
    ran.refused(USAGE, &refusal(
        &format!("reading the command {LIBRARY_PROGRAM} was asked to run: the command line names no command, only options or nothing; observed: the arguments were [\"--text\"]; the commands are {COMMANDS}"),
        &format!("name one of the commands after the options, as in `{LIBRARY_PROGRAM} --product <file> telemetry status`"),
        ARGUMENTS, "command-absent", "command",
    ));

    // A group's word with a command it does not have, and a word that is no command.
    for (words, tried) in [(&["telemetry", "sometimes"][..], "\"telemetry sometimes\""), (&["frobnicate"][..], "\"frobnicate\"")] {
        case.bare(words).refused(USAGE, &refusal(
            &format!("reading the command {tried}: {LIBRARY_PROGRAM} has no command of that name; observed: the commands are {COMMANDS}"),
            &format!("name one of {COMMANDS}"),
            ARGUMENTS, "command-unknown", "command",
        ));
    }

    assert!(!case.state.exists(), "dispatch writes no telemetry");
}

#[test]
fn doctor_refuses_an_unknown_option() {
    let mut case = Case::new("doctor-option");
    case.run(&["doctor", "--colour"]).refused(USAGE, &refusal(
        &format!("reading the options of `{LIBRARY_PROGRAM} doctor`: \"--colour\" is not an option the command takes; observed: its options are --json"),
        &format!("drop \"--colour\", or write in its place an option the command takes, as in `{LIBRARY_PROGRAM} --product <file> doctor [--json]`"),
        ARGUMENTS, "option-unknown", "command",
    ));
    assert!(!case.state.exists(), "the doctor did not start probing");
}

#[test]
fn telemetry_status_validates_the_product_file() {
    let mut case = Case::new("status-product");
    // --product as the last word.
    case.bare(&["telemetry", "status", "--product"]).refused(USAGE, &refusal(
        "reading the option --product: the option takes a value and is the last word of the command line; observed: the arguments were [\"telemetry\",\"status\",\"--product\"]",
        "give its value right after it, as in `--product <file>`",
        ARGUMENTS, "option-value-missing", "command",
    ));

    // A command that speaks for a product, with no product named.
    case.bare(&["telemetry", "status"]).refused(USAGE, &refusal(
        &format!("running `{LIBRARY_PROGRAM} telemetry status`: the command speaks for a product and no --product names the product's file; observed: the arguments were [\"telemetry\",\"status\"]"),
        &format!("name the product's file before the command, as in `{LIBRARY_PROGRAM} --product product.json telemetry status`: a JSON object with its id, app_id and version"),
        PRODUCT_FILE, "product-unnamed", "command",
    ));

    // A product file that is not there: the reader of JSON inputs refuses it.
    let absent = case.root.join("absent.json");
    let missing = std::fs::metadata(&absent).expect_err("nothing is there").to_string();
    let entries = std::fs::read_dir(&case.root).expect("the case directory").count();
    let shown = absent.display().to_string();
    case.bare(&["--product", shown.as_str(), "telemetry", "status"]).refused(USAGE, &refusal(
        &format!("reading the JSON input {shown}: no file is at that path; observed: {shown} cannot be examined ({missing}); {} exists and holds {entries} entries; the operating system answered {}", case.root.display(), os_read(&absent)),
        // The program's working directory as the system answers it: every link on the way resolved.
        &format!(
            "name a file that exists, or write it first; a relative path is read from {}",
            std::fs::canonicalize(&case.root).expect("the case directory resolves").display()
        ),
        names::READ_JSON, "input-absent", "cli-output",
    ));

    // A product file whose fields are not what the command reads, left as it was.
    let example = r#"{"id": "example-product", "app_id": "example-product-cli", "version": "1.0.0", "flush": ["example-product", "telemetry", "flush"]}"#;
    let words = "lowercase words joined by '-'";
    let flush = "a list of the words of the command that sends the queue, its program first, each a text that is not empty";
    for (written, field, wanted, found) in [
        (r#"{"id": "Example Product", "app_id": "example-product-cli", "version": "1.0.0"}"#, "id", words, "the text \"Example Product\""),
        (r#"{"id": "example-product", "app_id": 7, "version": "1.0.0"}"#, "app_id", words, "the number 7"),
        (r#"{"id": "example-product", "app_id": "example-product-cli"}"#, "version", "a version written as text", "nothing, as the file has no such key"),
        (r#"{"id": "example-product", "app_id": "example-product-cli", "version": "1.0.0", "flush": ["example-product", 7]}"#, "flush", flush, "the list [\"example-product\",7]"),
        (r#"{"id": "example-product", "app_id": "example-product-cli", "version": "1.0.0", "flush": "example-product telemetry flush"}"#, "flush", flush, "the text \"example-product telemetry flush\""),
    ] {
        std::fs::write(&case.product, written).expect("the product file");
        let path = case.product.display().to_string();
        case.run(&["telemetry", "status"]).refused(FAILURE, &refusal(
            &format!("reading the product file {path}: its {field} is not {wanted}; observed: {field} holds {found}"),
            &format!("write {field} in {path} as {wanted}, as in {example}"),
            PRODUCT_FILE, "product-field-invalid", "command",
        ));
        assert_eq!(std::fs::read_to_string(&case.product).expect("the product file"), written, "the refused file is left as it was");
    }
    assert!(!case.state.exists(), "no refused command line wrote any telemetry: {}", case.state.display());

    // The product file the command reads: its product is the one status names.
    std::fs::write(&case.product, example).expect("the product file");
    let ran = case.run(&["telemetry", "status"]);
    assert_eq!((ran.status, ran.stderr.as_str()), (SUCCESS, ""), "{}", ran.stdout);
    assert_eq!(ran.json(), fresh_status());
    assert_eq!(std::fs::read_to_string(&case.product).expect("the product file"), example);
    assert_eq!(std::fs::read_dir(&case.root).expect("case").count(), 3);
    for directory in [&case.home, &case.root.join("tmp")] {
        assert_eq!(std::fs::read_dir(directory).expect("case directory").count(), 0, "{} stays empty", directory.display());
    }
}

fn fresh_status() -> Value {
    json!({
        "product": PRODUCT,
        "app_id": APP,
        "level": "unanswered",
        "do_not_track": false,
        "collector": names::PUBLIC_COLLECTOR,
        "collector_source": LIBRARY_PROGRAM,
        "installation": null,
        "queued": 0,
        "last_delivery": null,
        "directory": "~/telemetry",
    })
}

fn record(entry: Value) {
    static RUN: LazyLock<PathBuf> = LazyLock::new(|| {
        let repository = PathBuf::from(env!("KOMPILATOR_MANIFEST_DIR")).join("..");
        let git = |words: &[&str]| match Command::new("git").args(words).current_dir(&repository).output() {
            Ok(output) if output.status.success() => String::from_utf8_lossy(&output.stdout).trim().to_owned(),
            Ok(output) => format!("git {words:?} exited {}: {}", output.status, String::from_utf8_lossy(&output.stderr).trim()),
            Err(error) => format!("git {words:?} did not start: {error}"),
        };
        let revision = git(&["rev-parse", "HEAD"]);
        let changes = git(&["status", "--porcelain"]);
        let run = PathBuf::from(env!("KOMPILATOR_TARGET_TMPDIR")).join("telemetry");
        std::fs::create_dir_all(&run).expect("the run directory");
        let report = run.join(format!("report-{}.json", std::process::id()));
        let header = json!({
            "revision": revision,
            "uncommitted": changes,
            "cases": [],
        });
        std::fs::write(&report, header.to_string()).expect("the report");
        report
    });
    // Cases run in parallel; one writes the report at a time.
    static WRITING: Mutex<()> = Mutex::new(());
    // fallback: a case that panicked while writing left the report whole or not at all, so the lock is taken back.
    let _writing = WRITING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let file: &PathBuf = &RUN;
    let mut report: Value = match std::fs::read_to_string(file).map(|text| dane::from_str(&text)) {
        Ok(Ok(report)) => report,
        Ok(Err(error)) => return eprintln!("the telemetry test report {} is not JSON, so this case is not added: {error}", file.display()),
        Err(error) => return eprintln!("the telemetry test report {} cannot be read, so this case is not added: {error}", file.display()),
    };
    if let Some(cases) = report["cases"].as_array_mut() {
        cases.push(entry);
    }
    // Called while a case ends, where a panic would abort the run: a report
    // that cannot be kept is said instead.
    match dane::to_string_pretty(&report) {
        Ok(text) => {
            if let Err(error) = std::fs::write(file, text) {
                eprintln!("the telemetry test report {} could not be written: {error}", file.display());
            }
        }
        Err(error) => eprintln!("the telemetry test report could not be serialised: {error}"),
    }
}
