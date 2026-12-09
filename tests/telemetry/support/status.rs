//! `support status`: support's reply read back, every kept key left as it
//! was, and a key file filing did not write named.

use super::*;
use crate::names::LIBRARY_PROGRAM;

/// `support status` with nothing filed and with an operand it does not
/// take; then, once a report is filed and a support agent replied, the
/// reply read back, every kept key left as it was.
pub(super) fn support_status_reads_back_what_support_answered() {
    let mut case = Case::new("support-status");
    let address = support();
    case.set(SUPPORT_URL, address.as_str());

    assert_eq!(case.run(&["support", "status"]).succeeded(), json!([]));
    case.run(&["support", "status", "now"]).refused(USAGE, &refusal(
        &format!("reading the operands of `{LIBRARY_PROGRAM} support status`: the command takes no operand, and \"now\" is more than it reads; observed: its operands were [\"now\"]"),
        &format!("drop \"now\", or quote an operand that holds spaces as one word, as in `{LIBRARY_PROGRAM} --product <file> support status`"),
        &format!("{LIBRARY_ID}.command.arguments"), "operand-extra", "command",
    ));
    assert!(!case.state.exists(), "status keeps nothing of its own");

    case.run(&["telemetry", "level", "errors"]).succeeded();
    case.run(&["telemetry", "failure", "example-product.pairs.import", "not_found", "--cause-id", "pairs-unreadable"]).succeeded();
    let mut words = vec!["support", "report", "--description", "example-product pairs import stops on a file that opens fine", "--with-failure"];
    words.extend(SUBJECT);
    let id = case.run(&words).succeeded()["id"].as_str().expect("support's id of the report").to_owned();
    let kept = case.read(&format!("support/{id}.json"));

    // The support agent's side: the ticket carries the installation's report.
    // A 4xx or 5xx answer is the agent's request refused, not a ticket list.
    let client = klient::blocking::Client::new();
    let listed = client
        .get(agent("/v1/support/tickets"))
        .header("x-support-token", token())
        .send()
        .and_then(klient::blocking::Response::error_for_status)
        .expect("the agent lists tickets")
        .text()
        .expect("the answer");
    let tickets: Value = dane::from_str(&listed).expect("the tickets are JSON");
    let ticket = tickets
        .as_array()
        .expect("a list")
        .iter()
        .find(|ticket| ticket["public_id"] == id.as_str())
        .expect("the report is a ticket")
        .clone();
    let report = &ticket["metadata"]["installation_report"];
    assert_eq!((&report["product"], &report["failure"]["cause_id"]), (&json!(PRODUCT), &json!("pairs-unreadable")));
    assert_eq!(report["installation"], case.json("installation.json")["id"], "the report names this installation");
    client
        .post(agent(&format!("/v1/support/tickets/{}/reply", ticket["id"].as_str().expect("the ticket id"))))
        .header("x-support-token", token())
        .header("content-type", "application/json")
        .body(json!({ "body_text": "Fixed in the next release." }).to_string())
        .send()
        .and_then(klient::blocking::Response::error_for_status)
        .expect("the agent replies");

    let reports = case.run(&["support", "status"]).succeeded();
    let Some(read) = reports.as_array().expect("a list").iter().find(|read| read["id"] == id.as_str()) else {
        panic!("the report reads back: {reports}");
    };
    assert_eq!(read["status"], "waiting_on_customer");
    assert_eq!(read.pointer("/replies/0/text"), Some(&json!("Fixed in the next release.")));
    assert_eq!(case.read(&format!("support/{id}.json")), kept, "status leaves the kept key as it was");
}

/// `support status` meeting a key file filing a report did not write, then
/// one the system will not let this user read: each refused naming the
/// file and what helps for a key (filing the report anew, or letting the
/// user read the only copy), the file left as it was. The Swift command
/// line said these sentences live (tests/telemetry/swift/SupportReportTests.swift);
/// no Rust build was run where this case was written, so its first run is
/// the first live reading of the Rust side.
pub(super) fn support_status_names_a_key_file_it_did_not_write() {
    let mut case = Case::new("support-key-unreadable");
    let stray = case.state.join("support").join("stray.json");
    std::fs::create_dir_all(case.state.join("support")).expect("the support directory");
    std::fs::write(&stray, "[]").expect("the stray key");
    let shown = stray.display().to_string();
    case.run(&["support", "status"]).refused(FAILURE, &refusal(
        &format!("reading a support report's key from {shown}: the file is not the key filing a report kept: it is not a JSON object; observed: the file holds 2 bytes"),
        &format!("remove {shown} and file the report again, with `{PRODUCT} support report` or from an app's Report a Problem window, which keeps the new report's key; the replies to the report that file held the key of cannot be read without that key"),
        &format!("{TELEMETRY_ID}.telemetry.store"), "support-key-unreadable", "telemetry",
    ));
    assert_eq!(case.read("support/stray.json"), "[]", "the damaged key is left as it was");

    // The same key, readable to no one:
    // https://pubs.opengroup.org/onlinepubs/9799919799/utilities/chmod.html
    std::fs::set_permissions(&stray, std::fs::Permissions::from_mode(0o000)).expect("its permissions can be withdrawn");
    let denied = std::fs::read(&stray).expect_err("the key is refused to this user").to_string();
    let ran = case.run(&["support", "status"]);
    // Owner read and write, given back so the case can be removed.
    std::fs::set_permissions(&stray, std::fs::Permissions::from_mode(0o600)).expect("its permissions can be given back");
    ran.refused(FAILURE, &refusal(
        &format!("reading a support report's key from {shown}: the operating system refused the read, so the key it keeps for the report was never looked at; observed: {shown} is a file of 2 bytes; the operating system answered {denied}"),
        &format!("let the user running {PRODUCT} read it (chmod u+r {shown}): it holds the only copy of the report's key, which reads its replies; nothing in {PRODUCT} writes it again, so if it cannot be read, remove {shown} and file the report again with `{PRODUCT} support report` or from an app's Report a Problem window"),
        &format!("{TELEMETRY_ID}.telemetry.store"), "support-key-read-refused", "telemetry",
    ));
    assert_eq!(case.read("support/stray.json"), "[]", "the unread key is left as it was");
}
