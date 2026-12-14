//! `wisent-errors errors page`: every functionality the crate's command line
//! runs, as its section of a failure page renders it (`Operation::markdown`,
//! what `names::PROGRAM errors show --markdown` prints for the authority's own), each cause
//! under the class its refusal prints. The catalogue the command runs holds
//! usage causes whose code is not `usage` (every cause of
//! `wisent_errors.command.arguments` is `refused`, `input-absent` of
//! `wisent_errors.cli_output.read_json` is `not_found`): the page used to
//! say them as `Code: refused, exit 2`, a policy refusal, while their refusal
//! is the command line's own; it now says them as `Class: usage`, from the
//! one `Class` the crate names a refusal by.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis --test errors
//!
//! - Rule 4: the crate's real command line, `crate::own_bin!(wisent-errors)`,
//!   run as a process with its environment cleared and given only HOME,
//!   XDG_* and TMPDIR inside the case's own directory under
//!   `KOMPILATOR_TARGET_TMPDIR`; no case calls the library.
//! - Rule 5: the whole page is compared with the page rendered here from
//!   the declarations on disk (catalogue/failures/**/*.json, the Rust view
//!   of each part, and catalogue/codes.json for which codes are retryable),
//!   in the order the command's own `errors list` prints them; the case's
//!   directory is read back after each run: the page writes nothing.
//! - Rule 6: the command's refusals, an operand and an option it does not
//!   take, are each compared whole with their exit status.
//! - Rule 7: one test, the page command and its story.
//! - Rule 9: the page and both refusals were read from live runs of
//!   `wisent-errors` built from this tree (2026-11-21 18:43, features
//!   cli-output, telemetry and diagnosis). They were probed by hand with
//!   `env -i`, HOME and TMPDIR under target/probe (`errors page`, whose
//!   `command-absent` entry reads `Class: usage, exit 2`, and `errors page
//!   lint`), and that build's run of this target passed.

#[path = "../support/names.rs"]
mod names;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use dane::Value;

#[path = "page/reading.rs"]
mod reading;
use reading::{fresh, refusal, declared, retryable_codes, section};

/// A command that ran, EXIT_SUCCESS: https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
const SUCCESS: i32 = 0;
/// A command line refused for its own form, as clap's usage errors exit:
/// https://docs.rs/clap/latest/clap/error/struct.Error.html#method.exit
const USAGE: i32 = 2;
/// The status a retryable code exits with, EX_UNAVAILABLE:
/// https://man.freebsd.org/cgi/man.cgi?query=sysexits
const RETRY: i32 = 69;
/// The command line's own failure status, EXIT_FAILURE:
/// https://pubs.opengroup.org/onlinepubs/9799919799/functions/exit.html
const FAILURE: i32 = 1;

/// The repository, where the declarations the command is generated from live.
fn repository() -> PathBuf {
    PathBuf::from(env!("KOMPILATOR_MANIFEST_DIR")).join("..")
}

/// A directory of the case's own, holding its home and temporary directory.
struct Case {
    root: PathBuf,
}

impl Case {
    fn new(name: &str) -> Self {
        let root = PathBuf::from(env!("KOMPILATOR_TARGET_TMPDIR")).join("errors").join(format!("{name}-{}", std::process::id()));
        if let Err(error) = std::fs::remove_dir_all(&root) {
            assert_eq!(error.kind(), std::io::ErrorKind::NotFound, "{} is there before the case and cannot be removed: {error}", root.display());
        }
        for directory in ["home", "tmp"] {
            std::fs::create_dir_all(root.join(directory)).expect("the case's directories");
        }
        Self { root }
    }

    /// `wisent-errors <words>`: its status, stdout and stderr.
    fn run(&self, words: &[&str]) -> (i32, String, String) {
        let home = self.root.join("home");
        let output = Command::new(crate::own_bin!(wisent-errors))
            .args(words)
            .current_dir(&self.root)
            .env_clear()
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_STATE_HOME", home.join(".local/state"))
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("XDG_DATA_HOME", home.join(".local/share"))
            .env("TMPDIR", self.root.join("tmp"))
            .output()
            .expect("the wisent-errors command starts");
        let Some(status) = output.status.code() else {
            panic!("wisent-errors {words:?} ended without a status: {:?}", output.status);
        };
        (
            status,
            String::from_utf8(output.stdout).expect("the command prints UTF-8"),
            String::from_utf8(output.stderr).expect("the command says UTF-8"),
        )
    }

    /// Every entry below the case's directory, by its path inside it.
    fn entries(&self) -> Vec<String> {
        let mut found = Vec::new();
        let mut pending = vec![self.root.clone()];
        while let Some(directory) = pending.pop() {
            for entry in std::fs::read_dir(&directory).expect("a directory of the case") {
                let path = entry.expect("an entry of the case").path();
                if path.is_dir() {
                    pending.push(path.clone());
                }
                found.push(path.strip_prefix(&self.root).expect("inside the case").display().to_string());
            }
        }
        found.sort();
        found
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

/// `errors page` says each cause under the class its refusal prints, a
/// usage cause as `usage` whatever code it carries; an operand and an
/// option it does not take are refused.
#[test]
fn errors_page_says_each_cause_under_the_class_its_refusal_prints() {
    let case = Case::new("page");

    // The order the command runs its functionalities in, as it lists them.
    let (status, listing, stderr) = case.run(&["errors", "list"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{listing}");
    let listing: Value = dane::from_str(&listing).expect("`errors list` prints JSON");
    let order: Vec<&str> = listing
        .as_array()
        .expect("a list of functionalities")
        .iter()
        .map(|operation| operation["operation"].as_str().expect("a functionality's id"))
        .collect();

    let (status, page, stderr) = case.run(&["errors", "page"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{page}");
    let declared = declared();
    let retryable = retryable_codes();
    let sections: Vec<String> = order
        .iter()
        .map(|id| match declared.get(*id) {
            Some(operation) => section(operation, &retryable),
            None => panic!("no part declares {id}"),
        })
        .collect();
    assert_eq!(page, format!("{}\n", sections.join("\n").trim_end()));
    assert_eq!(case.entries(), fresh(), "the page writes nothing");

    // The defect this page had: a usage cause said under its code.
    let arguments = &declared["wisent_errors.command.arguments"];
    let absent = arguments["causes"]
        .as_array()
        .expect("its causes")
        .iter()
        .find(|cause| cause["id"] == "command-absent")
        .expect("wisent_errors.command.arguments declares command-absent");
    assert_eq!((absent["usage"].clone(), absent["code"].clone()), (Value::Bool(true), Value::from("refused")), "a usage cause carrying a code of its own");
    let entry = page
        .split("### `wisent_errors.command.arguments.command-absent`")
        .nth(1)
        .expect("the page holds command-absent");
    assert!(entry.contains("\n- **Class:** `usage`, exit 2; retrying unchanged will not help\n"), "{entry}");
    assert!(!page.contains("`refused`, exit 2"), "no usage cause is said under its code:\n{page}");

    // An operand the page does not take.
    let (status, stdout, stderr) = case.run(&["errors", "page", "lint"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the operands of `wisent-errors errors page`: the command takes no operand, and \"lint\" is more than it reads; observed: its operands were [\"lint\"]",
            "drop \"lint\", or quote an operand that holds spaces as one word, as in `wisent-errors errors page`",
            "operand-extra",
        )
    );
    assert_eq!(case.entries(), fresh(), "a refused page writes nothing");

    // An option the page does not take.
    let (status, stdout, stderr) = case.run(&["errors", "page", "--json"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the options of `wisent-errors errors page`: \"--json\" is not an option the command takes; observed: its options are none",
            "drop \"--json\", or write in its place an option the command takes, as in `wisent-errors errors page`",
            "option-unknown",
        )
    );
    assert_eq!(case.entries(), fresh(), "a refused page writes nothing");
}
