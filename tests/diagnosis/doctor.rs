//! The doctor cases: every functionality tried and what failed said with its
//! fix, and the findings held to the errors list.

use super::*;

pub(crate) fn doctor_tries_every_functionality_and_says_what_failed_and_its_fix() {
    let mut case = Case::new("doctor");
    let state = case.home.join("telemetry");
    let product = format!("{} names {PRODUCT} 1.0.0, app {APP}", case.product.display());
    let works = |observed: &str| Found::Works(observed.to_owned());
    let collector_message = format!("events go to {}, named by {LIBRARY_PROGRAM}", names::PUBLIC_COLLECTOR);
    let support_message = format!("reports go to {}, named by {LIBRARY_PROGRAM}", names::PUBLIC_SUPPORT);

    // Everything works on a machine where nothing was answered yet.
    let working: Tried = [
        (PRODUCT_FILE, works(&product)),
        (CONSENT, works("the user has not answered, so nothing is queued or sent")),
        (RECORD, works("0 event(s) wait to be sent")),
        (STORE, works("~/telemetry can be written")),
        (DELIVER, works(&collector_message)),
        (STATUS, works("no report was filed from this installation")),
        (EXCHANGE, works(&support_message)),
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
    let (collector, support) = (names::INVALID_COLLECTOR, names::INVALID_SUPPORT);
    case.set(COLLECTOR_URL, collector);
    case.set(SUPPORT_URL, support);
    let unset: Tried = [
        (PRODUCT_FILE, works(&product)),
        (
            CONSENT,
            Found::Fails(
                CONSENT,
                format!("reading the telemetry consent from {path}: the file is not what telemetry wrote: level \"sometimes\" is not off, errors or usage; observed: the file holds {} bytes", damaged.len(), path = consent.display()),
                format!("answer again, in an app's settings or with `{PRODUCT} telemetry on|off`, which rewrites it, or remove {}", consent.display()),
            ),
        ),
        (RECORD, works("0 event(s) wait to be sent")),
        (STORE, works("~/telemetry can be written")),
        (
            DELIVER,
            Found::Fails(
                DELIVER,
                format!("reading the collector address from {COLLECTOR_URL}: a collector address must be https://, or http:// on a loopback host; observed: {COLLECTOR_URL} holds {collector}"),
                format!("set {COLLECTOR_URL} to the https:// address of the telemetry collector, or unset it"),
            ),
        ),
        (STATUS, works("no report was filed from this installation")),
        (
            EXCHANGE,
            Found::Fails(
                REPORT,
                format!("reading the support address from {SUPPORT_URL}: a support address must be https://, or http:// on a loopback host; observed: {SUPPORT_URL} holds {support}"),
                format!("set {SUPPORT_URL} to the https:// address of a support service's /v1/public/reports, or unset it"),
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
    case.unset(COLLECTOR_URL);
    case.unset(SUPPORT_URL);
    let blocker = case.root.join("a-file");
    std::fs::write(&blocker, "not a directory").expect("the blocking file");
    let home = blocker.join("telemetry");
    case.set(TELEMETRY_HOME, &home.display().to_string());
    let (consent, queue, probe, reports) = (home.join("consent.json"), home.join("queue"), home.join("doctor-probe.json"), home.join("support"));
    let blocked = |what: &str, path: &Path, error: std::io::Error| {
        Found::Fails(
            RECORD,
            format!("accessing {what} at {}: a file stands where telemetry needs a directory; observed: {} is not a directory; the operating system answered {error}", path.display(), blocker.display()),
            format!("move {} aside and create a directory there, or set {TELEMETRY_HOME} to a writable directory", blocker.display()),
        )
    };
    let below_a_file: Tried = [
        (PRODUCT_FILE, works(&product)),
        (CONSENT, blocked("the telemetry consent", &consent, std::fs::read(&consent).expect_err("no consent below a file"))),
        (RECORD, blocked("the event queue", &queue, std::fs::read_dir(&queue).expect_err("no queue below a file"))),
        (STORE, blocked("the doctor's probe", &probe, std::fs::create_dir_all(&home).expect_err("no directory below a file"))),
        (DELIVER, works(&collector_message)),
        (STATUS, blocked("the support reports", &reports, std::fs::read_dir(&reports).expect_err("no reports below a file"))),
        (EXCHANGE, works(&support_message)),
    ];
    let (status, stdout, stderr) = case.run(&["doctor", "--json"]);
    assert_eq!((status, stderr.as_str()), (FAILURE, ""), "{stdout}");
    assert_eq!(dane::from_str::<Value>(&stdout).expect("the doctor prints JSON"), findings(&below_a_file));
    assert_eq!(std::fs::read_to_string(&blocker).expect("the blocking file"), "not a directory", "nothing was made under the file");

    // Follow the remedy without touching the obstructing file.
    case.set(TELEMETRY_HOME, &case.home.join("telemetry").display().to_string());
    std::fs::remove_file(state.join("consent.json")).expect("remove the earlier damaged consent");
    let (status, stdout, stderr) = case.run(&["doctor", "--json"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{stdout}");
    assert_eq!(dane::from_str::<Value>(&stdout).expect("the doctor prints JSON"), findings(&working));
    assert_eq!(std::fs::read_to_string(&blocker).expect("the blocking file"), "not a directory");

    // An operand the doctor does not take.
    let (status, stdout, stderr) = case.run(&["doctor", "now"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            &format!("reading the operands of `{LIBRARY_PROGRAM} doctor`: the command takes no operand, and \"now\" is more than it reads; observed: its operands were [\"now\"]"),
            &format!("drop \"now\", or quote an operand that holds spaces as one word, as in `{LIBRARY_PROGRAM} --product <file> doctor [--json]`"),
            ARGUMENTS, "operand-extra", "command",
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
            ARGUMENTS, PRODUCT_FILE, CHECK, READ_JSON, PRINT, DIAGNOSE, BUILD,
            RECORD, CONSENT, DELIVER, REPORT, STATUS, EXPORT, STORE, EXCHANGE,
        ]
    );
    assert_eq!(
        catalogue[2]["entries"],
        json!([format!("{LIBRARY_PROGRAM} doctor check <errors-list.json> <doctor.json>"), format!("{LIBRARY_PROGRAM} warnings check <warnings-list.json>")])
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
            &format!("reading the operands of `{LIBRARY_PROGRAM} doctor check`: the command takes the failure catalogue `<product> errors list --json` printed and the findings `<product> doctor --json` printed and was given 1; observed: its operands were [\"errors.json\"]"),
            &format!("give the failure catalogue `<product> errors list --json` printed and the findings `<product> doctor --json` printed, as in `{LIBRARY_PROGRAM} doctor check <errors-list.json> <doctor.json>`"),
            ARGUMENTS, "operand-missing", "command",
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
            &format!("name a file that exists, or write it first; a relative path is read from {}", case.root.canonicalize().expect("the working directory resolves").display()),
            READ_JSON, "input-absent", "cli-output",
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
            CHECK, "input-shape-invalid", "command",
        )
    );
    assert_eq!(case.read("summary.json"), r#"{"findings": []}"#);

    // A listing whose functionality names its entry as one text.
    let mut broken = catalogue.clone();
    broken[2]["entries"] = json!(format!("{LIBRARY_PROGRAM} doctor check"));
    let broken = broken.to_string();
    case.write("broken.json", &broken);
    let (status, stdout, stderr) = case.bare(&["doctor", "check", "broken.json", "doctor.json"]);
    assert_eq!((status, stdout.as_str()), (FAILURE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            &format!("reading the failure catalogue broken.json: functionality 3 ({CHECK})'s \"entries\" is not a list of the texts that start it; observed: functionality 3 ({CHECK})'s \"entries\" holds the text \"{LIBRARY_PROGRAM} doctor check\""),
            "name the file `<product> errors list --json` printed, or print it again with `<product> errors list --json`",
            CHECK, "input-shape-invalid", "command",
        )
    );
    assert_eq!(case.read("broken.json"), broken);

    // Findings that miss the export, try consent twice and try a
    // functionality the catalogue does not declare.
    let mut incomplete: Vec<Value> = dane::from_str::<Value>(&doctor).expect("the findings").as_array().expect("a list").clone();
    incomplete.retain(|finding| finding["operation"] != EXPORT);
    let Some(consent) = incomplete.iter().find(|finding| finding["operation"] == CONSENT).cloned() else {
        panic!("the doctor reports consent: {doctor}");
    };
    incomplete.push(consent);
    let undeclared = format!("{PRODUCT}.undeclared");
    incomplete.push(json!({ "operation": undeclared, "state": "skipped", "why": "it is not declared" }));
    let incomplete = Value::Array(incomplete).to_string();
    case.write("incomplete.json", &incomplete);
    let (status, stdout, stderr) = case.bare(&["doctor", "check", "errors.json", "incomplete.json"]);
    assert_eq!((status, stdout.as_str()), (FAILURE, ""), "{stderr}");
    let problems = [
        format!("(1) {CONSENT} is checked 2 times, so the diagnosis would try it more than once and print each answer: keep one Check for it, a Probe::Run or a Probe::Skipped, and drop the others"),
        format!("(2) {EXPORT} has an entry point and no diagnosis check: give it a Probe::Run, or a Probe::Skipped saying why it is not tried"),
        format!("(3) {undeclared} is checked but the catalogue does not declare it; the catalogue declares {}: declare it in the catalogue, or drop its Check", ids.join(", ")),
    ];
    assert_eq!(
        stderr,
        refusal(
            &format!("holding the doctor's findings in incomplete.json to the functionalities errors.json declares: 3 problem(s) keep the doctor from trying each functionality once: {}; observed: 13 functionality(ies) with an entry point declared, 16 finding(s) reported", problems.join(" ")),
            "give every functionality with an entry point one diagnosis check, a probe or a skip saying why, drop a second check and every check of a functionality the catalogue does not declare, then print the findings again with `<product> doctor --json`",
            CHECK, "doctor-incomplete", "command",
        )
    );
    assert_eq!((case.read("errors.json"), case.read("incomplete.json")), (listing, incomplete), "a refused check leaves both files as they were");
}
