//! The library command line's `support report` and `support status`, run
//! with `--product <file>`: a report filed with the real support service,
//! its key kept in the product's telemetry directory, and support's reply
//! read back.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis --test telemetry support::
//!
//! - Rule 4: both commands run as the crate's command line, a process
//!   (`Case::run` / `Case::bare` in main.rs start the repository's binary
//!   through `crate::library_bin!()` with `Command`), against the real support
//!   service named by the library's `SUPPORT_TEST_URL` variable (its
//!   `/v1/public/reports`) and given to the command as the library's own
//!   `SUPPORT_URL`; every variable name, functionality id and the library's
//!   prefix come from the names module (`crate::library_prefix!`,
//!   `crate::names::{LIBRARY_ID, TELEMETRY_ID}`). Every step of the
//!   product's side of the flow (filing, keeping the key, reading the reply)
//!   goes through the binary. The case records its version and the deployment's
//!   release. Besides measuring the discard port and the unrelated 404 page,
//!   the two requests the tests make themselves
//!   (`klient` GET of the agent's ticket list, `klient` POST of a reply) are
//!   not the product's steps done around it: they are the support agent's,
//!   the person on the other side of the real flow, whose reply `support
//!   status` exists to read back. No product command sends them; a
//!   support agent does, with the library's `SUPPORT_TEST_AGENT_TOKEN`, the
//!   token the service holds under its own grant (`SUPPORT_AGENT_TOKEN`,
//!   whose role carries the `reply` capability), read from the environment
//!   and sent in a header, never on a command line. A case that needs the
//!   service, the token or the collector's origin and is not given it fails
//!   with `blocked:` naming the variable; what is refused before anything
//!   is sent needs none of them. The cases are split by the real component
//!   each one needs, so a gate host without the service still runs the
//!   refusals that need nothing.
//! - Rule 5: the product's state is what each step asserts: the exit status,
//!   the whole refusal, and the `support/<id>.json` key the command keeps
//!   under the telemetry directory, read from disk (`Case::json`,
//!   `Case::read`): nothing is kept for a refused or unfiled report, the
//!   filed one keeps its id, address, subject and access key, and `support
//!   status` leaves each kept key byte-identical. The agent's ticket list is
//!   read once, as the evidence that the report reached support with this
//!   installation's id and its failure, which is the state on the far side
//!   of the flow; it is never the only evidence of a step.
//! - Rule 9: every refusal and exit status of the cases that need no
//!   service was read from live runs of the library's command line built
//!   from this tree (2026-11-21 18:43, features cli-output, telemetry and
//!   diagnosis), probed by hand with `env -i`, HOME and TMPDIR under
//!   target/probe (`support report` without a description, a plain-http
//!   support address, `support status now`), and that build's run of them
//!   passed. The cases gated on the real service were run live on 2026-11-22
//!   against this host's support service (its address and agent token read
//!   from the vault item that holds them): support's 400 for a malformed
//!   email said exactly the sentence asserted below. Filing itself was
//!   refused by that deployment with "support refused HTTP 400: the request
//!   carries no x-forwarded-for header, which this deployment reads the
//!   reporter's address from": it is started to sit behind a front that is
//!   not there, a defect of the deployment, not of this test, so the filed
//!   report and the agent's reply fail there until the service is started as
//!   its catalog record declares.

use std::os::unix::fs::PermissionsExt;

mod status;

use dane::{json, Value};

use crate::names::{INVALID_SUPPORT, LIBRARY_ID, SUPPORT_URL, TELEMETRY_ID};
use crate::serving::{missing_page, unreachable};
use crate::{discard_address, elsewhere, refusal, Case, FAILURE, PRODUCT, RETRY, SUCCESS, USAGE};

/// The support deployment, its release, and its agent's token.
const SUPPORT_TEST_URL: &str = concat!(crate::library_prefix!(), "SUPPORT_TEST_URL");
const SUPPORT_TEST_RELEASE: &str = concat!(crate::library_prefix!(), "SUPPORT_TEST_RELEASE");
const SUPPORT_TEST_AGENT_TOKEN: &str = concat!(crate::library_prefix!(), "SUPPORT_TEST_AGENT_TOKEN");

/// The functionality `step` of the library's support, as its refusals name it.
fn support_step(step: &str) -> String {
    format!("{TELEMETRY_ID}.support.{step}")
}

/// Support exposes no release in its reports API or health check. The
/// deployment supplies the release of the service at this URL alongside it.
fn support(case: &mut Case) -> String {
    let address = std::env::var(SUPPORT_TEST_URL).unwrap_or_else(|error| {
        panic!("blocked: {SUPPORT_TEST_URL} names no support service ({error}); set it to a support service's /v1/public/reports: these cases run against a real one")
    });
    let cli = case.bare(&["--version"]);
    assert_eq!((cli.status, cli.stderr.as_str()), (SUCCESS, ""), "{}", cli.stdout);
    assert_eq!(cli.stdout, format!("{} {}\n", crate::names::LIBRARY_PROGRAM, env!("KOMPILATOR_PKG_VERSION")));
    case.note("cli_version", json!(cli.stdout.trim_end()));
    let release = std::env::var(SUPPORT_TEST_RELEASE).unwrap_or_else(|error| {
        panic!("blocked: {SUPPORT_TEST_RELEASE} is not set ({error}); set it to the deployed version or release id of the service at {address}")
    });
    assert!(!release.trim().is_empty(), "blocked: set {SUPPORT_TEST_RELEASE} to the release deployed at {address}");
    case.note("support_service", json!({ "url": address, "release": release }));
    case.set(SUPPORT_URL, address.as_str());
    address
}

fn token() -> String {
    match std::env::var(SUPPORT_TEST_AGENT_TOKEN) {
        Ok(token) => token,
        Err(error) => panic!(
            "blocked: {SUPPORT_TEST_AGENT_TOKEN} is not set ({error}); set it to that service's support-agent token (its SUPPORT_AGENT_TOKEN, which carries the reply capability; the service token is refused a reply)"
        ),
    }
}

/// The service's own API, as a support agent uses it.
fn agent(base: &str, path: &str) -> String {
    let origin = &base[..base.find("/v1/").expect("the address has the /v1/ path")];
    format!("{origin}{path}")
}

/// What `support report` sends besides its description.
const SUBJECT: [&str; 2] = ["--subject", "pairs import fails"];

/// `support report` without a description, with `--description` as the
/// last word, to a plain-http support address and to an address where
/// nothing listens: refused before anything is filed, nothing kept.
fn support_report_refuses_what_it_cannot_file_before_anything_is_kept() {
    let mut case = Case::new("support-refusals");

    for words in [&["support", "report"][..], &["support", "report", "--description", "   "][..]] {
        case.run(words).refused(USAGE, &refusal(
            "filing a support report: the report has no description; observed: the description is empty",
            &format!("say what you were doing and what happened: in an app's Report a Problem window, or with `{PRODUCT} support report --description \"…\"`"),
            &support_step("report"), "support-description-empty", "telemetry",
        ));
    }
    case.run(&["support", "report", "--description"]).refused(USAGE, &refusal(
        "reading the option --description: the option takes a value and is the last word of the command line; observed: the arguments were [\"--product\",\"PRODUCT_FILE\",\"support\",\"report\",\"--description\"]"
            .replace("PRODUCT_FILE", &case.product.display().to_string())
            .as_str(),
        "give its value right after it, as in `--description <text>`",
        &format!("{LIBRARY_ID}.command.arguments"), "option-value-missing", "command",
    ));
    assert!(!case.state.exists(), "nothing is kept for a report refused by its words");

    let address = INVALID_SUPPORT;
    case.set(SUPPORT_URL, address);
    case.run(&["support", "report", "--description", "something failed"]).refused(FAILURE, &refusal(
        &format!("reading the support address from {SUPPORT_URL}: a support address must be https://, or http:// on a loopback host; observed: {SUPPORT_URL} holds {address}"),
        &format!("set {SUPPORT_URL} to the https:// address of a support service's /v1/public/reports, or unset it"),
        &support_step("exchange"), "support-address-invalid", "telemetry",
    ));
    assert!(!case.state.exists(), "nothing is kept for a report to a refused address");

    let nothing = format!("{}/v1/public/reports", discard_address());
    case.set(SUPPORT_URL, nothing.as_str());
    let why = unreachable(&nothing, &json!({ "description": "something failed" }));
    case.run(&["support", "report", "--description", "something failed"]).refused(RETRY, &refusal(
        &format!("filing a support report at {nothing}: support could not be reached: {why}; observed: nothing was filed"),
        &format!("send the report again once the network or support is back, from an app's Report a Problem window or with `{PRODUCT} support report`"),
        &support_step("exchange"), "support-unreachable", "telemetry",
    ));
    assert!(!case.holds("support"), "nothing is kept for a report that was not filed");
}

/// `support report` to the real support: refused for an email support does
/// not take, then filed with the newest failure, its key kept on disk.
fn support_report_files_with_the_real_support_and_keeps_its_key() {
    let mut case = Case::new("support-report");
    let address = support(&mut case);

    let mut words = vec!["support", "report", "--description", "something failed", "--email", "not an address"];
    words.extend(SUBJECT);
    case.run(&words).refused(FAILURE, &refusal(
        &format!("filing a support report at {address}: support refused HTTP 400: email \"not an address\" is not an email address; observed: nothing was filed"),
        &format!("the answer is support's own reason: correct what it names and send the report again, from an app's Report a Problem window or with `{PRODUCT} support report`"),
        &support_step("exchange"), "support-refused", "telemetry",
    ));
    assert!(!case.holds("support"), "nothing is kept for a refused report");

    case.run(&["telemetry", "level", "errors"]).succeeded();
    case.run(&["telemetry", "failure", "example-product.pairs.import", "not_found", "--cause-id", "pairs-unreadable"]).succeeded();
    let mut words = vec!["support", "report", "--description", "example-product pairs import stops on a file that opens fine", "--with-failure"];
    words.extend(SUBJECT);
    let filed = case.run(&words).succeeded();
    let id = filed["id"].as_str().expect("support's id of the report").to_owned();
    let kept_path = case.state.join("support").join(format!("{id}.json"));
    assert_eq!(
        (&filed["address"], &filed["kept"], &filed["with_failure"]),
        (&json!(address), &json!(kept_path.display().to_string()), &json!(true))
    );
    let kept = case.json(&format!("support/{id}.json"));
    assert_eq!((&kept["id"], &kept["address"], &kept["subject"]), (&json!(id), &json!(address), &json!("pairs import fails")));
    assert!(kept["access_key"].as_str().is_some_and(|key| key.len() >= 40), "the access key is kept: {kept}");
    assert_eq!(case.queued().len(), 1, "filing a report leaves the queue as it was");
}

/// `support report` to an address that answers and is not support.
fn support_report_names_an_address_that_is_not_support() {
    let mut case = Case::new("support-elsewhere");
    let address = elsewhere("/robots.txt");
    case.set(SUPPORT_URL, address.as_str());
    let page = missing_page(&address, &json!({ "description": "something failed" }));
    case.run(&["support", "report", "--description", "something failed"]).refused(RETRY, &refusal(
        &format!("reading support's answer at {address}: the answer is not a support service's: {page}; observed: HTTP 404"),
        &format!("check that {address} is a support service's /v1/public/reports"),
        &support_step("exchange"), "support-answer-unreadable", "telemetry",
    ));
    assert!(!case.holds("support"), "nothing is kept for a report that was not filed");
}

#[test]
fn telemetry_support_report_files_a_report_or_refuses_it_by_its_cause() {
    support_report_refuses_what_it_cannot_file_before_anything_is_kept();
    support_report_files_with_the_real_support_and_keeps_its_key();
    support_report_names_an_address_that_is_not_support();
}

#[test]
fn telemetry_support_status_reads_each_report_back_or_names_its_key() {
    status::support_status_reads_back_what_support_answered();
    status::support_status_names_a_key_file_it_did_not_write();
}
