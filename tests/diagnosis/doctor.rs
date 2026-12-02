//! The doctor cases: every functionality tried and what failed said with its
//! fix, and the findings held to the errors list.

use super::*;

pub(crate) fn doctor_tries_every_functionality_and_says_what_failed_and_its_fix() {
    let mut case = Case::new("doctor");
    let state = case.home.join("telemetry");
    let product = format!("{} names {PRODUCT} 1.0.0, app example-product-cli", case.product.display());
    let works = |observed: &str| Found::Works(observed.to_owned());

    // Everything works on a machine where nothing was answered yet.
    let working: Tried = [
        ("wisent_errors.command.product", works(&product)),
        ("wisent-errors.telemetry.consent", works("the user has not answered, so nothing is queued or sent")),
        ("wisent-errors.telemetry.record", works("0 event(s) wait to be sent")),
        ("wisent-errors.telemetry.store", works("~/telemetry can be written")),
        ("wisent-errors.telemetry.deliver", works(PUBLIC_COLLECTOR)),
        ("wisent-errors.support.status", works("no report was filed from this installation")),
        ("wisent-errors.support.exchange", works(PUBLIC_SUPPORT)),
    ];
    let (status, stdout, stderr) = case.run(&["doctor"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{stdout}");
    assert_eq!(stdout, lines(&working));
    let left: Vec<_> = std::fs::read_dir(&state).expect("the probe made the telemetry directory").collect();
    assert!(left.is_empty(), "the probe removed its file: {left:?}");

    // A consent file holding no level, and a collector and a support
    // address the product refuses: each fails with what failed and its fix.
    let consent = state.join("consent.json");
    let damaged = r#"{"level":"sometimes"}"#;
    std::fs::write(&consent, damaged).expect("the consent file");
    let (collector, support) = ("http://collector.example.invalid/api/analytics/mobile/collect", "http://support.example.invalid/v1/public/reports");
    case.set("WISENT_TELEMETRY_COLLECTOR_URL", collector);
    case.set("WISENT_SUPPORT_URL", support);
    let unset: Tried = [
        ("wisent_errors.command.product", works(&product)),
        (
            "wisent-errors.telemetry.consent",
            Found::Fails(
                "wisent-errors.telemetry.consent",
                format!("reading the telemetry consent from {path}: the file is not what telemetry wrote: level \"sometimes\" is not off, errors or usage; observed: the file holds {} bytes", damaged.len(), path = consent.display()),
                format!("answer again, in an app's settings or with `{PRODUCT} telemetry on|off`, which rewrites it, or remove {}", consent.display()),
            ),
        ),
        ("wisent-errors.telemetry.record", works("0 event(s) wait to be sent")),
        ("wisent-errors.telemetry.store", works("~/telemetry can be written")),
        (
            "wisent-errors.telemetry.deliver",
            Found::Fails(
                "wisent-errors.telemetry.deliver",
                format!("reading the collector address from WISENT_TELEMETRY_COLLECTOR_URL: a collector address must be https://, or http:// on a loopback host; observed: WISENT_TELEMETRY_COLLECTOR_URL holds {collector}"),
                "set WISENT_TELEMETRY_COLLECTOR_URL to the https:// address of the telemetry collector, or unset it".to_owned(),
            ),
        ),
        ("wisent-errors.support.status", works("no report was filed from this installation")),
        (
            "wisent-errors.support.exchange",
            Found::Fails(
                "wisent-errors.support.report",
                format!("reading the support address from WISENT_SUPPORT_URL: a support address must be https://, or http:// on a loopback host; observed: WISENT_SUPPORT_URL holds {support}"),
                "set WISENT_SUPPORT_URL to the https:// address of a support service's /v1/public/reports, or unset it".to_owned(),
            ),
        ),
    ];
    let (status, stdout, stderr) = case.run(&["doctor"]);
    assert_eq!((status, stderr.as_str()), (FAILURE, ""), "{stdout}");
    assert_eq!(stdout, lines(&unset));
    assert_eq!(std::fs::read_to_string(&consent).expect("the consent file"), damaged, "the doctor leaves the file as it was");

    // The same findings as JSON.
    let (status, stdout, stderr) = case.run(&["doctor", "--json"]);
    assert_eq!((status, stderr.as_str()), (FAILURE, ""), "{stdout}");
    assert_eq!(dane::from_str::<Value>(&stdout).expect("the doctor prints JSON"), findings(&unset));

    // A telemetry directory below a file: every functionality that keeps
    // or reads a file there fails naming it; nothing is made under the file.
    case.unset("WISENT_TELEMETRY_COLLECTOR_URL");
    case.unset("WISENT_SUPPORT_URL");
    let blocker = case.root.join("a-file");
    std::fs::write(&blocker, "not a directory").expect("the blocking file");
    let home = blocker.join("telemetry");
    case.set("WISENT_TELEMETRY_HOME", &home.display().to_string());
    let (consent, queue, probe, reports) = (home.join("consent.json"), home.join("queue"), home.join("doctor-probe.json"), home.join("support"));
    let denied = std::fs::read(&consent).expect_err("nothing is read below a file").to_string();
    let examined = std::fs::metadata(&consent).expect_err("nothing is below a file").to_string();
    let listed = std::fs::read_dir(&queue).expect_err("nothing is listed below a file").to_string();
    let made = std::fs::create_dir_all(&home).expect_err("no directory is made below a file").to_string();
    let unwritable = |what: &str, path: &Path, why: &str| {
        Found::Fails(
            "wisent-errors.telemetry.record",
            format!("keeping {what} in {}: the telemetry directory could not be written: {why}; observed: directory {}", path.display(), home.display()),
            format!("make {} writable by this user, or name a writable one with WISENT_TELEMETRY_HOME", home.display()),
        )
    };
    let below_a_file: Tried = [
        ("wisent_errors.command.product", works(&product)),
        (
            "wisent-errors.telemetry.consent",
            Found::Fails(
                "wisent-errors.telemetry.record",
                format!("reading the telemetry consent from {path}: the operating system refused the read, so what the file holds was never looked at; observed: {path} cannot be examined either: {examined}; the operating system answered {denied}", path = consent.display()),
                format!("let the user running {PRODUCT} read it (chmod u+r {path}), or remove {path} so telemetry writes it again", path = consent.display()),
            ),
        ),
        ("wisent-errors.telemetry.record", unwritable("the event queue", queue.as_path(), &listed)),
        ("wisent-errors.telemetry.store", unwritable("the doctor's probe", probe.as_path(), &made)),
        ("wisent-errors.telemetry.deliver", works(PUBLIC_COLLECTOR)),
        ("wisent-errors.support.status", unwritable("the support reports", reports.as_path(), &listed)),
        ("wisent-errors.support.exchange", works(PUBLIC_SUPPORT)),
    ];
    let (status, stdout, stderr) = case.run(&["doctor", "--json"]);
    assert_eq!((status, stderr.as_str()), (FAILURE, ""), "{stdout}");
    assert_eq!(dane::from_str::<Value>(&stdout).expect("the doctor prints JSON"), findings(&below_a_file));
    assert_eq!(std::fs::read_to_string(&blocker).expect("the blocking file"), "not a directory", "nothing was made under the file");

    // An operand the doctor does not take.
    let (status, stdout, stderr) = case.run(&["doctor", "now"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the operands of `wisent-errors doctor`: the command takes no operand, and \"now\" is more than it reads; observed: its operands were [\"now\"]",
            "drop \"now\", or quote an operand that holds spaces as one word, as in `wisent-errors --product <file> doctor [--json]`",
            "wisent_errors.command.arguments", "operand-extra", "command",
        )
    );
}

/// `doctor check` passing the doctor's own findings against its own
/// catalogue, then without its second file, with a file that is not there,
/// with files that are not what their commands print, and with findings
/// that miss a functionality, try one twice and try one the catalogue does
/// not declare.
pub(crate) fn doctor_check_holds_the_findings_to_the_errors_list() {
    let case = Case::new("doctor-check");

    // What the product's CI holds to each other: its own listing and findings.
    let (status, listing, stderr) = case.bare(&["errors", "list"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{listing}");
    let catalogue: Value = dane::from_str(&listing).expect("the listing is JSON");
    let ids: Vec<&str> = catalogue.as_array().expect("a list").iter().map(|operation| operation["operation"].as_str().expect("an id")).collect();
    assert_eq!(
        ids,
        [
            "wisent_errors.command.arguments",
            "wisent_errors.command.product",
            "wisent_errors.command.check",
            "wisent_errors.cli_output.read_json",
            "wisent_errors.cli_output.print",
            "wisent_errors.cli_output.diagnose",
            "wisent_errors.envelope.build",
            "wisent-errors.telemetry.record",
            "wisent-errors.telemetry.consent",
            "wisent-errors.telemetry.deliver",
            "wisent-errors.support.report",
            "wisent-errors.support.status",
            "wisent-errors.telemetry.export",
            "wisent-errors.telemetry.store",
            "wisent-errors.support.exchange",
        ]
    );
    assert_eq!(
        catalogue[2]["entries"],
        json!(["wisent-errors doctor check <errors-list.json> <doctor.json>", "wisent-errors warnings check <warnings-list.json>"])
    );
    let started = catalogue.as_array().expect("a list").iter().filter(|operation| operation["entries"] != json!([])).count();
    assert_eq!(started, 13, "every functionality but the store and the support exchange has an entry point");
    case.write("errors.json", &listing);
    let (status, doctor, stderr) = case.run(&["doctor", "--json"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{doctor}");
    case.write("doctor.json", &doctor);

    let (status, stdout, stderr) = case.bare(&["doctor", "check", "errors.json", "doctor.json"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{stdout}");
    assert_eq!(dane::from_str::<Value>(&stdout).expect("JSON"), json!({ "functionalities": 15, "with_entry_points": 13, "findings": 15 }));
    assert_eq!((case.read("errors.json"), case.read("doctor.json")), (listing.clone(), doctor.clone()), "the check leaves both files as they were");

    // Without the findings.
    let (status, stdout, stderr) = case.bare(&["doctor", "check", "errors.json"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the operands of `wisent-errors doctor check`: the command takes the failure catalogue `<product> errors list --json` printed and the findings `<product> doctor --json` printed and was given 1; observed: its operands were [\"errors.json\"]",
            "give the failure catalogue `<product> errors list --json` printed and the findings `<product> doctor --json` printed, as in `wisent-errors doctor check <errors-list.json> <doctor.json>`",
            "wisent_errors.command.arguments", "operand-missing", "command",
        )
    );

    // Findings that are not there: the reader of JSON inputs refuses them.
    let absent = case.root.join("absent.json");
    let missing = std::fs::metadata(&absent).expect_err("nothing is there").to_string();
    let answered = std::fs::read(&absent).expect_err("nothing is there").to_string();
    let entries = std::fs::read_dir(&case.root).expect("the case directory").count();
    let (status, stdout, stderr) = case.bare(&["doctor", "check", "errors.json", "absent.json"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            &format!("reading the JSON input absent.json: no file is at that path; observed: absent.json cannot be examined ({missing}); . exists and holds {entries} entries; the operating system answered {answered}"),
            &format!("name a file that exists, or write it first; a relative path is read from {}", case.root.display()),
            "wisent_errors.cli_output.read_json", "input-absent", "cli-output",
        )
    );

    // Findings that are not the list `doctor --json` prints.
    case.write("summary.json", r#"{"findings": []}"#);
    let (status, stdout, stderr) = case.bare(&["doctor", "check", "errors.json", "summary.json"]);
    assert_eq!((status, stdout.as_str()), (FAILURE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the doctor's findings summary.json: the document is not the list of findings `doctor --json` prints; observed: the document holds the object {\"findings\":[]}",
            "name the file `<product> doctor --json` printed, or print it again with `<product> doctor --json`",
            "wisent_errors.command.check", "input-shape-invalid", "command",
        )
    );
    assert_eq!(case.read("summary.json"), r#"{"findings": []}"#);

    // A listing whose functionality names its entry as one text.
    let mut broken = catalogue.clone();
    broken[2]["entries"] = json!("wisent-errors doctor check");
    let broken = broken.to_string();
    case.write("broken.json", &broken);
    let (status, stdout, stderr) = case.bare(&["doctor", "check", "broken.json", "doctor.json"]);
    assert_eq!((status, stdout.as_str()), (FAILURE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the failure catalogue broken.json: functionality 3 (wisent_errors.command.check)'s \"entries\" is not a list of the texts that start it; observed: functionality 3 (wisent_errors.command.check)'s \"entries\" holds the text \"wisent-errors doctor check\"",
            "name the file `<product> errors list --json` printed, or print it again with `<product> errors list --json`",
            "wisent_errors.command.check", "input-shape-invalid", "command",
        )
    );
    assert_eq!(case.read("broken.json"), broken);

    // Findings that miss the export, try consent twice and try a
    // functionality the catalogue does not declare.
    let mut incomplete: Vec<Value> = dane::from_str::<Value>(&doctor).expect("the findings").as_array().expect("a list").clone();
    incomplete.retain(|finding| finding["operation"] != "wisent-errors.telemetry.export");
    let Some(consent) = incomplete.iter().find(|finding| finding["operation"] == "wisent-errors.telemetry.consent").cloned() else {
        panic!("the doctor reports consent: {doctor}");
    };
    incomplete.push(consent);
    incomplete.push(json!({ "operation": "example-product.undeclared", "state": "skipped", "why": "it is not declared" }));
    let incomplete = Value::Array(incomplete).to_string();
    case.write("incomplete.json", &incomplete);
    let (status, stdout, stderr) = case.bare(&["doctor", "check", "errors.json", "incomplete.json"]);
    assert_eq!((status, stdout.as_str()), (FAILURE, ""), "{stderr}");
    let problems = [
        "(1) wisent-errors.telemetry.consent is checked 2 times, so the diagnosis would try it more than once and print each answer: keep one Check for it, a Probe::Run or a Probe::Skipped, and drop the others".to_owned(),
        "(2) wisent-errors.telemetry.export has an entry point and no diagnosis check: give it a Probe::Run, or a Probe::Skipped saying why it is not tried".to_owned(),
        format!("(3) example-product.undeclared is checked but the catalogue does not declare it; the catalogue declares {}: declare it in the catalogue, or drop its Check", ids.join(", ")),
    ];
    assert_eq!(
        stderr,
        refusal(
            &format!("holding the doctor's findings in incomplete.json to the functionalities errors.json declares: 3 problem(s) keep the doctor from trying each functionality once: {}; observed: 13 functionality(ies) with an entry point declared, 16 finding(s) reported", problems.join(" ")),
            "give every functionality with an entry point one diagnosis check, a probe or a skip saying why, drop a second check and every check of a functionality the catalogue does not declare, then print the findings again with `<product> doctor --json`",
            "wisent_errors.command.check", "doctor-incomplete", "command",
        )
    );
    assert_eq!((case.read("errors.json"), case.read("incomplete.json")), (listing, incomplete), "a refused check leaves both files as they were");
}
