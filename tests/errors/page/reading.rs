//! How the page cases read the catalogue and the page: a fresh checkout, a
//! refusal, the declared parts, retryable codes, and a page's sections.

use super::*;

/// What a fresh case holds: its home and its temporary directory, empty.
pub(crate) fn fresh() -> Vec<String> {
    vec!["home".to_owned(), "tmp".to_owned()]
}

/// The three lines of a refusal of `wisent_errors.command.arguments`.
pub(crate) fn refusal(sentence: &str, fix: &str, cause: &str) -> String {
    format!(
        "Error: {sentence}\nfix: {fix}\ncause: wisent_errors.command.arguments.{cause}; https://github.com/wisent-ai/wisent-errors/blob/main/docs/errors/command.md#wisent_errors-command-arguments-{cause}\n"
    )
}

/// Every JSON part under `directory`, at any depth.
pub(crate) fn parts(directory: &Path, found: &mut Vec<Value>) {
    for entry in std::fs::read_dir(directory).expect("catalogue/failures/ lists") {
        let path = entry.expect("an entry of catalogue/failures/").path();
        if path.is_dir() {
            parts(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "json") {
            let text = std::fs::read_to_string(&path).expect("a part reads");
            match dane::from_str(&text) {
                Ok(part) => found.push(part),
                Err(error) => panic!("{} is JSON: {error}", path.display()),
            }
        }
    }
}

/// Each functionality the Rust runtime declares, by its id, as its part on
/// disk declares it.
pub(crate) fn declared() -> HashMap<String, Value> {
    let mut found = Vec::new();
    parts(&repository().join("catalogue/failures"), &mut found);
    let mut operations = HashMap::new();
    for part in found {
        for operation in part["operations"].as_array().expect("a part lists its operations") {
            let runtimes = operation["runtimes"].as_array().expect("an operation names its runtimes");
            if runtimes.iter().any(|runtime| runtime == "rust") {
                let id = operation["id"].as_str().expect("an operation's id").to_owned();
                operations.insert(id, operation.clone());
            }
        }
    }
    operations
}

/// The codes running the same command again can help, as catalogue/codes.json declares them.
pub(crate) fn retryable_codes() -> Vec<String> {
    let text = std::fs::read_to_string(repository().join("catalogue/codes.json")).expect("catalogue/codes.json reads");
    let codes: Value = dane::from_str(&text).expect("catalogue/codes.json is JSON");
    codes["codes"]
        .as_array()
        .expect("the vocabulary lists its codes")
        .iter()
        .filter(|code| code["retryable"] == true)
        .map(|code| code["code"].as_str().expect("a code's name").to_owned())
        .collect()
}

/// `items` as the page lists them, each in backquotes, or `none`.
pub(crate) fn listed(items: &[&str], none: &str) -> String {
    if items.is_empty() {
        return none.to_owned();
    }
    items.iter().map(|item| format!("`{item}`")).collect::<Vec<_>>().join(", ")
}

/// The texts of `value`, a list of strings.
pub(crate) fn texts(value: &Value) -> Vec<&str> {
    value.as_array().expect("a list").iter().map(|item| item.as_str().expect("a text")).collect()
}

/// The section of the page `operation`, as its part declares it, holds.
pub(crate) fn section(operation: &Value, retryable: &[String]) -> String {
    let id = operation["id"].as_str().expect("an id");
    let entries = match &operation["entries"] {
        Value::Object(per_runtime) => texts(&per_runtime["rust"]),
        list => texts(list),
    };
    let uses = texts(&operation["uses"]);
    let causes: Vec<&Value> = operation["causes"]
        .as_array()
        .expect("an operation lists its causes")
        .iter()
        .filter(|cause| cause["tests"]["rust"].is_string())
        .collect();
    let mut text = format!(
        "## `{id}`\n\n{}\n\nStarted through: {}. Uses: {}. Failure catalogue `{id}`: {} declared cause(s) of its own.\n",
        operation["summary"].as_str().expect("a summary"),
        listed(&entries, "run only by the functionalities that use it"),
        listed(&uses, "none"),
        causes.len()
    );
    for cause in causes {
        let field = |name: &str| match cause[name].as_str() {
            Some(text) => text,
            None => panic!("{id}: a cause's {name} is text"),
        };
        let usage = cause["usage"] == true;
        let code = field("code");
        let (class, again) = if usage { ("usage", false) } else { (code, retryable.iter().any(|listed| listed == code)) };
        let exit = if usage {
            USAGE
        } else if let Some(declared) = cause["exit"].as_i64() {
            i32::try_from(declared).expect("an exit status")
        } else if again {
            RETRY
        } else {
            FAILURE
        };
        let retry = if again { "retrying unchanged can help" } else { "retrying unchanged will not help" };
        text.push_str(&format!(
            "\n<a id=\"{anchor}-{cause_id}\"></a>\n\n### `{id}.{cause_id}`\n\n- **What failed:** {failed}\n- **Cause:** {why}\n- **Observed state shown:** {observed}\n- **Fix:** {remedy}\n- **Class:** `{class}`, exit {exit}; {retry}\n- **Test:** `{test}`\n",
            anchor = id.replace('.', "-"),
            cause_id = field("id"),
            failed = field("failed"),
            why = field("cause"),
            observed = field("observed"),
            remedy = field("remedy"),
            test = cause["tests"]["rust"].as_str().expect("the Rust test"),
        ));
    }
    text
}
