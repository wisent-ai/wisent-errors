//! A product's command line served as tools, over a command line declared
//! by hand and real programs of the system started through the library's
//! own `Own`: what serves or follows until stopped is never a tool, no call
//! gives the argument that makes a command repeat, a call that runs hands
//! the program its words, and every refusal of the server's own a call can
//! provoke here is its tool's result, the command not run.

#[path = "../support/names.rs"]
mod names;

use names::arguments::{Action, Arg, Command};
use names::data::{Value, json};
use names::product::tools::{Tool, declare};
use names::product::{Own, Server, Surface};

/// A product naming `log tail` as following until stopped, `--every` as
/// what makes `sources sync` sync again and again, `consent allow` as a
/// person's decision and `--yes` as the switch a person confirms with.
const SURFACE: Surface = Surface {
    person_decisions: &[&["consent", "allow"]],
    confirming: &["yes"],
    serving: &[&["log", "tail"]],
    withheld: &[(&["sources", "sync"], "every")],
    ..Surface::new("example")
};

/// A command line declared by hand: a page on the loopback, an API, a
/// command that follows, one an argument makes repeat, a person's decision
/// and a removal a person confirms.
fn example() -> Command {
    let log = Command::new("log")
        .about("Records.")
        .subcommand(Command::new("list").about("One page of records.").arg(Arg::new("every").long("every").help("Every this many records.")))
        .subcommand(Command::new("tail").about("Records as they arrive, until stopped."));
    let sources = Command::new("sources").about("Sources.").subcommand(
        Command::new("sync")
            .about("Sync once.")
            .arg(Arg::new("every").long("every").help("Sync again every this many seconds, until stopped."))
            .arg(Arg::new("limit").long("limit"))
            .arg(Arg::new("dry").long("dry").action(Action::SetTrue)),
    );
    let consent = Command::new("consent").about("Consents.").subcommand(Command::new("allow").about("Give a consent.").arg(Arg::new("reader")));
    let remove = Command::new("remove").about("Remove a record.").arg(Arg::new("id")).arg(Arg::new("yes").long("yes").action(Action::SetTrue));
    Command::new("example")
        .version("1.2.3")
        .subcommand(Command::new("gui").about("The program on the loopback, until stopped."))
        .subcommand(Command::new("serve").about("The API, until stopped."))
        .subcommand(log)
        .subcommand(sources)
        .subcommand(consent)
        .subcommand(remove)
}

fn names(tools: &[Tool]) -> Vec<&str> {
    tools.iter().map(|tool| tool.name.as_str()).collect()
}

/// A server of the example command line whose tools start `program`, a
/// real program of the system, with the words a call gives.
fn server(program: &str) -> Server<Own> {
    Server::new(&SURFACE, &example(), Own::at(std::path::PathBuf::from(program)))
}

/// The result of calling `tool` with `arguments`: whether it refused, and
/// the text it said.
fn call(server: &Server<Own>, tool: &str, arguments: Value) -> (bool, String) {
    let request = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": arguments}});
    let line = server.answer(&request.to_string()).expect("a request is answered");
    let answer: Value = names::data::from_str(&line).expect("an answer is JSON");
    let result = &answer["result"];
    let refused = result["isError"].as_bool().expect("a tool's result says whether it refused");
    (refused, result["content"][0]["text"].as_str().expect("a tool's result is text").to_owned())
}

/// The server's own refusal of a call of `tool` with `arguments`, as its
/// envelope says it: the cause, the sentence and the fix.
fn refusal(server: &Server<Own>, tool: &str, arguments: Value) -> (String, String, String) {
    let (refused, text) = call(server, tool, arguments);
    assert!(refused, "{tool} was not refused: {text}");
    let envelope: Value = names::data::from_str(&text).expect("the server's refusal is its envelope");
    let field = |name: &str| match envelope[name].as_str() {
        Some(said) => said.to_owned(),
        None => panic!("the envelope holds no {name}: {text}"),
    };
    (field("cause"), field("sentence"), field("fix"))
}

/// A refusal as `refusal` answers it.
fn says(cause: &str, sentence: &str, fix: &str) -> (String, String, String) {
    (cause.to_owned(), sentence.to_owned(), fix.to_owned())
}

/// The names of the arguments `tool`'s schema lists.
fn properties(tool: &Tool) -> Vec<String> {
    let listed = tool.listed();
    listed["inputSchema"]["properties"].as_object().expect("properties").keys().cloned().collect()
}

#[test]
fn what_runs_until_stopped_is_no_tool() {
    let tools = declare(&example(), &SURFACE);
    assert_eq!(names(&tools), ["log_list", "sources_sync", "consent_allow", "remove"]);
    assert_eq!(properties(&tools[1]), ["limit", "dry"], "no call gives sources sync --every");
    // Withheld from the command it repeats only: another command's --every is a tool's.
    assert_eq!(properties(&tools[0]), ["every"]);
}

#[test]
fn gui_and_serve_are_no_tools_of_any_product() {
    let tools = declare(&example(), &Surface::new("example"));
    assert_eq!(names(&tools), ["log_list", "log_tail", "sources_sync", "consent_allow", "remove"]);
}

#[test]
fn mcp_refuses_what_it_cannot_do_and_does_the_rest() {
    // Done: `echo` prints the words it was started with, so what the tool says is the command line the call made.
    let answered = server("/bin/echo");
    assert_eq!(call(&answered, "sources_sync", json!({"limit": "5", "dry": true})), (false, "sources sync --limit=5 --dry".to_owned()));

    // The argument that would repeat the sync is no tool's.
    assert_eq!(
        refusal(&answered, "sources_sync", json!({"every": "60"})),
        says(
            "argument-unknown",
            "calling the tool sources_sync: the call names an argument the command does not take; observed: argument every; the tool takes: limit, dry",
            "pass only the arguments tools/list declares for sources_sync",
        )
    );
    // A switch given as text.
    assert_eq!(
        refusal(&answered, "sources_sync", json!({"dry": "yes"})),
        says(
            "argument-shape",
            "calling the tool sources_sync: an argument is not of the type the tool's schema declares; observed: dry was \"yes\"",
            "pass dry as true or false",
        )
    );
    // A person's decision, and the switch a person confirms with: each names the command the person runs instead.
    let decides = "the call would record a person's decision or confirm a step that acts in the world, and a tool is called by an agent";
    let themselves = "have the person who answers for it run that command themselves";
    assert_eq!(
        refusal(&answered, "consent_allow", json!({"reader": "ana"})),
        says("person-decides", &format!("calling the tool consent_allow: {decides}; observed: `consent allow`"), themselves)
    );
    assert_eq!(
        refusal(&answered, "remove", json!({"id": "r1", "yes": true})),
        says("person-decides", &format!("calling the tool remove: {decides}; observed: `remove --yes`"), themselves)
    );
    // Each refusal above is the server's own envelope: had the program run, the text would be what `echo` printed.

    // No program stands at the path, so the system starts none; what it says of that is what the same start says here.
    let nowhere = "/nonexistent/example-program";
    let system_said = std::process::Command::new(nowhere).spawn().expect_err("no program stands there").to_string();
    assert_eq!(
        refusal(&server(nowhere), "log_list", json!({})),
        says(
            "program-unrun",
            &format!("running `example log list` for the tool log_list: the system did not start example's program; observed: {system_said}"),
            "run `example log list` in a terminal to read what the system says, and install example again when its program is gone",
        )
    );
    // `false` ends with the status 1 and says nothing.
    assert_eq!(
        refusal(&server("/usr/bin/false"), "log_list", json!({})),
        says(
            "program-silent",
            "running `example log list` for the tool log_list: the command ended without success and printed nothing; observed: exit status 1",
            "run `example log list` in a terminal to read how it ends there",
        )
    );
    // child-refused: `ls` is started with the command's words as files to list, which are not there; it fails and
    // says why on its standard error, and the tool's result relays that text, as the same `ls` run here says it.
    let refusing = server("/bin/ls");
    let direct = std::process::Command::new("/bin/ls").args(["log", "list"]).output().expect("ls starts");
    assert_eq!(call(&refusing, "log_list", json!({})), (true, String::from_utf8_lossy(&direct.stderr).trim().to_owned()));

    // A command that serves until stopped is no tool to call: the call is refused as naming none, with the tools there are.
    let request = json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "log_tail", "arguments": {}}});
    let answer: Value = names::data::from_str(&answered.answer(&request.to_string()).expect("answered")).expect("JSON");
    assert_eq!(
        answer["error"],
        json!({"code": names::product::INVALID_PARAMS, "message": "unknown tool: log_tail; example serves log_list, sources_sync, consent_allow, remove"})
    );
}
