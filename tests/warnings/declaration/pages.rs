//! Warnings on their pages: the list linking each to its entry, and the page
//! printing the section the command-line page holds.

use super::*;

/// `warnings list`, in JSON and as text, and an operand it does not take.
pub(crate) fn warnings_list_links_each_warning_to_its_page_entry() {
    let case = Case::new("list");
    let (status, stdout, stderr) = case.run(&["warnings", "list"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{stdout}");
    let listed: Value = dane::from_str(&stdout).expect("the list is JSON");
    let effect = "turning telemetry off removes the {queued} event(s) waiting in {queue}";
    let consequence = "nothing sends them afterwards and nothing brings them back, so the failures they record never reach the maintainers of {product}";
    let safeguard = "keep them with `{product} telemetry export <file>`, which writes them as they would have been sent, or send them first with `{product} telemetry flush`";
    let test = "tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events";
    let doc = format!("{PAGE}#wisent-errors-telemetry-consent-warning-queue-dropped");
    assert_eq!(
        listed,
        json!([{
            "operation": "wisent-errors.telemetry.consent",
            "entries": ["<product> telemetry on|off", "Telemetry::ask", "Telemetry::set_level"],
            "summary": "keep the level of telemetry the user chose",
            "warnings": [{
                "id": "queue-dropped",
                "hazard": "irreversible",
                "effect": effect,
                "consequence": consequence,
                "safeguard": safeguard,
                "confirm": "rerun with --yes",
                "test": test,
                "doc": doc,
            }],
        }])
    );
    assert_eq!(case.entries(), fresh(), "listing writes nothing");

    let (status, stdout, stderr) = case.run(&["--text", "warnings", "list"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{stdout}");
    let prefix = "[0].warnings[0]";
    assert_eq!(
        stdout,
        [
            "[0].entries[0]: <product> telemetry on|off".to_owned(),
            "[0].entries[1]: Telemetry::ask".to_owned(),
            "[0].entries[2]: Telemetry::set_level".to_owned(),
            "[0].operation: wisent-errors.telemetry.consent".to_owned(),
            "[0].summary: keep the level of telemetry the user chose".to_owned(),
            format!("{prefix}.confirm: rerun with --yes"),
            format!("{prefix}.consequence: {consequence}"),
            format!("{prefix}.doc: {doc}"),
            format!("{prefix}.effect: {effect}"),
            format!("{prefix}.hazard: irreversible"),
            format!("{prefix}.id: queue-dropped"),
            format!("{prefix}.safeguard: {safeguard}"),
            format!("{prefix}.test: {test}"),
            String::new(),
        ]
        .join("\n")
    );

    let (status, stdout, stderr) = case.run(&["warnings", "list", "consent"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the operands of `wisent-errors warnings list`: the command takes no operand, and \"consent\" is more than it reads; observed: its operands were [\"consent\"]",
            "drop \"consent\", or quote an operand that holds spaces as one word, as in `wisent-errors warnings list`",
            "operand-extra",
        )
    );
    assert_eq!(case.entries(), fresh(), "a refused listing writes nothing");
}

/// `warnings page` prints the section docs/command-line.md holds, whole;
/// an option it does not take is refused.
pub(crate) fn warnings_page_prints_the_section_the_command_line_page_holds() {
    let case = Case::new("page");
    let (status, stdout, stderr) = case.run(&["warnings", "page"]);
    assert_eq!((status, stderr.as_str()), (SUCCESS, ""), "{stdout}");
    let page = PathBuf::from(env!("KOMPILATOR_MANIFEST_DIR")).join("../docs/command-line.md");
    let written = std::fs::read_to_string(&page).expect("docs/command-line.md");
    let section = stdout.strip_suffix('\n').expect("the page ends its last line");
    assert!(section.starts_with("## `wisent-errors.telemetry.consent`\n"), "{section}");
    assert!(
        section.contains("\n<a id=\"wisent-errors-telemetry-consent-warning-queue-dropped\"></a>\n"),
        "the entry the listing links to is anchored: {section}"
    );
    assert!(written.contains(section), "{} holds the section the command prints:\n{section}", page.display());
    assert_eq!(case.entries(), fresh(), "the page writes nothing");

    let (status, stdout, stderr) = case.run(&["warnings", "page", "--json"]);
    assert_eq!((status, stdout.as_str()), (USAGE, ""), "{stderr}");
    assert_eq!(
        stderr,
        refusal(
            "reading the options of `wisent-errors warnings page`: \"--json\" is not an option the command takes; observed: its options are none",
            "drop \"--json\", or write in its place an option the command takes, as in `wisent-errors warnings page`",
            "option-unknown",
        )
    );
}
