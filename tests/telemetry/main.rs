//! The telemetry and support commands of the `wisent-errors` command line
//! (rust/src/bin/wisent-errors, docs/command-line.md), driven as a process
//! the way a product drives them, and the command line's own refusals.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis --test telemetry
//!
//! Each case is a directory of its own under `KOMPILATOR_TARGET_TMPDIR`, holding
//! The product file the case names with `--product` (example-product, app
//! example-product-cli, version 1.0.0: the documented input a product of any
//! language gives the command), a home and a temporary directory. Every run
//! is `crate::own_bin!(wisent-errors)` started with its environment
//! cleared, then given only HOME, XDG_CONFIG_HOME, XDG_STATE_HOME,
//! XDG_CACHE_HOME, XDG_DATA_HOME and TMPDIR inside the case, TZ when this
//! process has one (so the child keeps this host's local time), and
//! `WISENT_TELEMETRY_HOME` naming `<home>/telemetry`. After each step a case
//! reads back its exit status, its whole stderr and the files the command
//! left in that directory. A case appends what each run did to
//! `telemetry/report-<pid>.json` under `KOMPILATOR_TARGET_TMPDIR`, headed by the
//! source revision and the uncommitted changes, and removes its directory
//! when done.
//!
//! How this file and the files under it keep the test contract:
//!
//! - Rule 4 (the real product, the real flow): every case starts the
//!   crate's real command line as a process and reads back what it printed
//!   and what it left on disk; no case calls the library. The collector
//!   and the support service are the real ones (`WISENT_TELEMETRY_TEST_COLLECTOR`,
//!   `WISENT_TELEMETRY_TEST_APP_ID`, `WISENT_TELEMETRY_TEST_FAILING_COLLECTOR`,
//!   `WISENT_SUPPORT_TEST_URL`, `WISENT_SUPPORT_TEST_AGENT_TOKEN`); a case
//!   that needs one and is not given it fails with `blocked:` naming the
//!   variable, never passes. What is refused before anything is sent
//!   (nothing listening on the discard port, a plain-http address) needs
//!   none.
//! - Rule 8 (isolation through the environment): the variables above are
//!   the whole environment of the command. `WISENT_TELEMETRY_HOME` is the
//!   product's own override of where telemetry keeps its files;
//!   `WISENT_TELEMETRY_COLLECTOR_URL` and `WISENT_SUPPORT_URL` are its own
//!   overrides of the collector and the support service, set by the cases
//!   that reach one. The product has no other backend: no registry, no
//!   configuration file, nothing else it reads or writes. The authority's wait
//!   register each send stands in is under the case's HOME.
//! - Rule 11 (the companion support cases): support.rs drives `support
//!   report` and `support status` through the command line like every
//!   other case; the only requests it makes itself are a support agent's
//!   own (listing the tickets and replying with
//!   `WISENT_SUPPORT_TEST_AGENT_TOKEN`, read from the environment and sent
//!   in a header, never on a command line), the other side of the real flow
//!   whose reply `support status` must read back. That is the real
//!   component, not a stand-in for one.
//!
//! - Rule 9 (sentences from live answers): the command exists and runs
//!   (rust/src/bin/wisent-errors, docs/command-line.md). Every refusal,
//!   status and document the cases that need no real service assert was
//!   read from live runs of `wisent-errors` built from this tree
//!   (2026-11-21 18:43, features cli-output, telemetry and diagnosis). They
//!   were probed by hand with `env -i`, HOME, TMPDIR and
//!   WISENT_TELEMETRY_HOME under target/probe: no command, an unknown
//!   command, no `--product`, an absent and a malformed product file, each
//!   command's operands, `telemetry show`, `support report`. That build's
//!   run of this target passed those 15 cases. The 7 cases that need the
//!   real collector or support service (delivery/reached.rs and three of
//!   support.rs) did not run where these lines were written. In them, what
//!   the collector and support say is their own answer, read back as part
//!   or quoted from the service's contract, and each says so.
//! - Rule 10 (no fiction): the command was implemented first, in
//!   rust/src/bin/wisent-errors, and these cases describe what that binary
//!   does. Its sentences were read back from it as above, not written ahead
//!   of it.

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
pub const PRODUCT: &str = "example-product";
pub const APP: &str = "example-product-cli";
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

/// The line a refusal of `operation`'s `cause` ends with: the declared
/// cause and its entry on its page under docs/errors/.
pub fn cause(operation: &str, cause: &str, page: &str) -> String {
    format!(
        "cause: {operation}.{cause}; https://github.com/wisent-ai/wisent-errors/blob/main/docs/errors/{page}.md#{}-{cause}",
        operation.replace('.', "-")
    )
}

/// The three lines of a refusal, as the command prints them.
pub fn refusal(sentence: &str, fix: &str, operation: &str, cause_id: &str, page: &str) -> Vec<String> {
    vec![format!("Error: {sentence}"), format!("fix: {fix}"), cause(operation, cause_id, page)]
}

/// The command line itself (`wisent-errors [--product <file>] <command>`):
/// no command, one it does not have, an option the command does not take,
/// `--product` with no file, no product, a product file that is absent or
/// names a field wrongly (left as it was, and no telemetry written), and
/// The product file it reads.
#[test]
fn the_command_line_says_which_word_it_cannot_read() {
    let mut case = Case::new("command-line");
    let arguments = "wisent_errors.command.arguments";
    let product = "wisent_errors.command.product";

    // No command: only an option, or nothing.
    let ran = case.bare(&["--text"]);
    ran.refused(USAGE, &refusal(
        &format!("reading the command wisent-errors was asked to run: the command line names no command, only options or nothing; observed: the arguments were [\"--text\"]; the commands are {COMMANDS}"),
        "name one of the commands after the options, as in `wisent-errors --product <file> telemetry status`",
        arguments, "command-absent", "command",
    ));

    // A group's word with a command it does not have, and a word that is no command.
    for (words, tried) in [(&["telemetry", "sometimes"][..], "\"telemetry sometimes\""), (&["frobnicate"][..], "\"frobnicate\"")] {
        case.bare(words).refused(USAGE, &refusal(
            &format!("reading the command {tried}: wisent-errors has no command of that name; observed: the commands are {COMMANDS}"),
            &format!("name one of {COMMANDS}"),
            arguments, "command-unknown", "command",
        ));
    }

    // An option the command does not take.
    case.run(&["doctor", "--colour"]).refused(USAGE, &refusal(
        "reading the options of `wisent-errors doctor`: \"--colour\" is not an option the command takes; observed: its options are --json",
        "drop \"--colour\", or write in its place an option the command takes, as in `wisent-errors --product <file> doctor [--json]`",
        arguments, "option-unknown", "command",
    ));

    // --product as the last word.
    case.bare(&["telemetry", "status", "--product"]).refused(USAGE, &refusal(
        "reading the option --product: the option takes a value and is the last word of the command line; observed: the arguments were [\"telemetry\",\"status\",\"--product\"]",
        "give its value right after it, as in `--product <file>`",
        arguments, "option-value-missing", "command",
    ));

    // A command that speaks for a product, with no product named.
    case.bare(&["telemetry", "status"]).refused(USAGE, &refusal(
        "running `wisent-errors telemetry status`: the command speaks for a product and no --product names the product's file; observed: the arguments were [\"telemetry\",\"status\"]",
        "name the product's file before the command, as in `wisent-errors --product product.json telemetry status`: a JSON object with its id, app_id and version",
        product, "product-unnamed", "command",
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
        "wisent_errors.cli_output.read_json", "input-absent", "cli-output",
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
            product, "product-field-invalid", "command",
        ));
        assert_eq!(std::fs::read_to_string(&case.product).expect("the product file"), written, "the refused file is left as it was");
    }
    assert!(!case.state.exists(), "no refused command line wrote any telemetry: {}", case.state.display());

    // The product file the command reads: its product is the one status names.
    std::fs::write(&case.product, example).expect("the product file");
    let status = case.run(&["telemetry", "status"]).succeeded();
    assert_eq!((&status["product"], &status["app_id"]), (&json!(PRODUCT), &json!(APP)));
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
            "collector": std::env::var("WISENT_TELEMETRY_TEST_COLLECTOR").ok(),
            "app_id": std::env::var("WISENT_TELEMETRY_TEST_APP_ID").ok(),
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
