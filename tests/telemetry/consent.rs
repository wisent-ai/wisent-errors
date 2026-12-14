//! `--product <file> telemetry level <off|errors|usage>` (and
//! its spellings `telemetry on`, the errors level, and `telemetry off`): the
//! user's answer kept in `consent.json`, and what the command refuses.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis --test telemetry consent::
//!
//! - Rule 4: the command line runs as a process (`Case::bare` in main.rs
//!   starts `crate::own_bin!(wisent-errors)` with `Command`). The one
//!   event `telemetry off` would drop is queued by `telemetry failure`,
//!   which is not a stand-in: it is the command a product written in any
//!   language runs to report the failure it met (docs/command-line.md),
//!   and the event it queues is the one an installed product's failure
//!   queues. Nothing is written into the store by hand except the states
//!   a step names (a damaged consent file, a directory in its place).
//! - Rule 5: after every step the case reads back the exit status, the whole
//!   refusal or warning on stderr, and `consent.json` and the queue on disk:
//!   a refused level writes nothing, an unconfirmed `off` leaves the consent
//!   byte-identical and the event waiting, a confirmed one removes the queue.
//! - Rule 6: every way `telemetry level` ends: each level kept, `on` and
//!   `off`, a missing and an unknown level, `off` while events wait (warned
//!   until `--yes`), a consent file telemetry did not write (replaced: the
//!   answer is its remedy), a directory where the consent file goes, a
//!   telemetry directory under a file, and no variable naming a directory
//!   at all. Writing goes through a sibling renamed over the file, so a
//!   reader never meets a half-written one and no concurrent writer can
//!   leave one. A permission error on a read-only directory and a file
//!   blocking the path are distinct failures with different remedies.

use dane::json;

use crate::{refusal, Case, FAILURE, PRODUCT, USAGE};
use crate::names::{queue_warning_doc, ARGUMENTS, CONSENT, LIBRARY_PROGRAM, STORE, TELEMETRY_HOME};
use std::os::unix::fs::PermissionsExt;

/// Queue one failure through the command, as a product reports one.
fn queue_failure(case: &mut Case) {
    case.run(&["telemetry", "failure", "example-product.pairs.import", "not_found", "--detail", "the pairs file is not there"]).succeeded();
}

/// `telemetry level` without a level or with an unknown one, each level kept
/// and read back, `off` refused until `--yes` while events wait, and a
/// telemetry directory that cannot be written.
#[test]
fn telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events() {
    let mut case = Case::new("consent");

    case.run(&["telemetry", "level"]).refused(USAGE, &refusal(
        &format!("reading the operands of `{LIBRARY_PROGRAM} telemetry level`: the command takes one level: off, errors or usage and was given none; observed: its operands were []"),
        &format!("give one level: off, errors or usage, as in `{LIBRARY_PROGRAM} --product <file> telemetry level <off|errors|usage> [--yes]`"),
        ARGUMENTS, "operand-missing", "command",
    ));
    case.run(&["telemetry", "level", "everything"]).refused(USAGE, &refusal(
        "setting the telemetry level to everything: telemetry knows the levels off, errors and usage; observed: got everything",
        "name one of off, errors or usage",
        CONSENT, "level-unknown", "telemetry",
    ));
    assert!(!case.state.exists(), "a refused level keeps nothing: {}", case.state.display());

    let status = case.run(&["telemetry", "level", "errors"]).succeeded();
    assert_eq!(status["level"], "errors");
    let consent = case.json("consent.json");
    assert_eq!(consent["level"], "errors");
    assert!(consent["answered_at"].is_string(), "{consent}");

    // One event waits; turning telemetry off would drop it.
    queue_failure(&mut case);
    assert_eq!(case.queued().len(), 1);
    let kept = case.read("consent.json");
    let queue = case.state.join("queue");
    let warned = vec![
        format!(
            "Warning: turning telemetry off removes the 1 event(s) waiting in {}; nothing sends them afterwards and nothing brings them back, so the failures they record never reach the maintainers of {PRODUCT}; nothing was done. Before confirming: keep them with `{PRODUCT} telemetry export <file>`, which writes them as they would have been sent, or send them first with `{PRODUCT} telemetry flush`. To go ahead: rerun with --yes",
            queue.display()
        ),
        format!("warning: {CONSENT}.queue-dropped; {}", queue_warning_doc()),
    ];
    for words in [&["telemetry", "off"][..], &["telemetry", "level", "off"][..]] {
        case.run(words).refused(USAGE, &warned);
        assert_eq!(case.read("consent.json"), kept, "an unconfirmed off keeps the answer as it was");
        assert_eq!(case.queued().len(), 1, "an unconfirmed off drops nothing");
    }

    let status = case.run(&["telemetry", "off", "--yes"]).succeeded();
    assert_eq!((&status["level"], &status["queued"]), (&json!("off"), &json!(0)));
    assert_eq!(case.json("consent.json")["level"], "off");
    assert!(!queue.exists(), "a confirmed off removes the queue");
    // Nothing waits now, so off asks for nothing.
    case.run(&["telemetry", "off"]).succeeded();

    assert_eq!(case.run(&["telemetry", "on"]).succeeded()["level"], "errors");
    assert_eq!(case.json("consent.json")["level"], "errors");
    assert_eq!(case.run(&["telemetry", "level", "usage"]).succeeded()["level"], "usage");
    assert_eq!(case.json("consent.json")["level"], "usage");

    // A consent file telemetry did not write (cut short, edited by hand) is
    // replaced by the answer: answering again is that file's own remedy.
    std::fs::write(case.state.join("consent.json"), "not json").expect("the damaged consent file");
    assert_eq!(case.run(&["telemetry", "level", "errors"]).succeeded()["level"], "errors");
    assert_eq!(case.json("consent.json")["level"], "errors");

    // A directory where the consent file goes: refused naming it, the
    // directory left as it was and no half-written file beside it.
    let consent = case.state.join("consent.json");
    std::fs::remove_file(&consent).expect("the consent file is removed");
    std::fs::create_dir(&consent).expect("a directory in its place");
    case.run(&["telemetry", "level", "usage"]).refused(FAILURE, &refusal(
        &format!("keeping the telemetry consent in {path}: a directory stands where telemetry keeps that file, so the file cannot be written there; observed: {path} is a directory", path = consent.display()),
        &format!("move the directory {} out of the way, and telemetry writes the file there again; or name another telemetry directory with {TELEMETRY_HOME}", consent.display()),
        STORE, "file-is-directory", "telemetry",
    ));
    assert!(consent.is_dir(), "the directory is left in place");
    assert_eq!(std::fs::read_dir(&consent).expect("the directory lists").count(), 0, "nothing was written into it");
    let partials: Vec<String> = std::fs::read_dir(&case.state).expect("the telemetry directory lists").flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).filter(|name| name.starts_with("consent.json.") && name.ends_with(".partial")).collect();
    assert!(partials.is_empty(), "no half-written file is left beside it: {partials:?}");
    std::fs::remove_dir(&consent).expect("the directory is moved out of the way");
    assert_eq!(case.run(&["telemetry", "level", "usage"]).succeeded()["level"], "usage");
    assert_eq!(case.json("consent.json")["level"], "usage");

    // A directory the user cannot write is distinct from a blocked path.
    let readonly = case.root.join("readonly");
    std::fs::create_dir(&readonly).expect("the store directory");
    std::fs::set_permissions(&readonly, std::fs::Permissions::from_mode(0o500)).expect("withdraw write access");
    case.set(TELEMETRY_HOME, &readonly);
    let denied = std::fs::File::create(readonly.join("probe")).expect_err("no write access");
    let refused = case.run(&["telemetry", "level", "errors"]);
    std::fs::set_permissions(&readonly, std::fs::Permissions::from_mode(0o700)).expect("restore write access");
    refused.refused(FAILURE, &refusal(
        &format!("keeping the telemetry consent in {}: the telemetry directory could not be written: {denied}; observed: directory {}", readonly.join("consent.json").display(), readonly.display()),
        &format!("make {} writable by this user, or name a writable one with {TELEMETRY_HOME}", readonly.display()),
        STORE, "store-unwritable", "telemetry",
    ));
    assert_eq!(std::fs::read_dir(&readonly).expect("the store").count(), 0);

    // A telemetry directory below a file cannot be made: the answer is refused
    // naming where it would have been kept.
    let blocker = case.root.join("a-file");
    std::fs::write(&blocker, "not a directory").expect("the blocking file");
    let home = blocker.join("telemetry");
    case.set(TELEMETRY_HOME, &home);
    let os = std::fs::create_dir_all(&home).expect_err("a directory under a file cannot be made").to_string();
    case.run(&["telemetry", "level", "errors"]).refused(FAILURE, &refusal(
        &format!("accessing the telemetry consent at {}: a file stands where telemetry needs a directory; observed: {} is not a directory; the operating system answered {os}", home.join("consent.json").display(), blocker.display()),
        &format!("move {} aside and create a directory there, or set {TELEMETRY_HOME} to a writable directory", blocker.display()),
        STORE, "store-path-blocked", "telemetry",
    ));
    assert_eq!(std::fs::read_to_string(&blocker).expect("the blocking file"), "not a directory");
    assert!(!home.exists(), "nothing was written below the file");

    // With no directory, the refusal says which variables telemetry reads.
    for variable in [TELEMETRY_HOME, "XDG_STATE_HOME", "HOME"] {
        case.withhold(variable);
    }
    case.run(&["telemetry", "level", "errors"]).refused(FAILURE, &refusal(
        &format!("finding where to keep the telemetry consent: telemetry keeps its files in {TELEMETRY_HOME}, else under XDG_STATE_HOME, else under HOME, and none of the three is set; observed: {TELEMETRY_HOME}, XDG_STATE_HOME and HOME are all unset in the environment {PRODUCT} ran with"),
        &format!("run {PRODUCT} with HOME set to the user's home directory, or name the directory telemetry keeps its files in with {TELEMETRY_HOME}"),
        STORE, "home-unset", "telemetry",
    ));
    assert_eq!(case.json("consent.json")["level"], "usage", "the answer kept before is left as it was");
}
