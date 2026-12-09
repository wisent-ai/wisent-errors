//! A product's command line as a Model Context Protocol server:
//! `<product> mcp` answers every command of the product as a tool, over
//! standard input and output, one JSON-RPC 2.0 message a line.
//!
//! It is a layer over the command line and nothing else. The tools are
//! declared from the product's own `argumenty` command ([`tools::declare`]),
//! and a call runs that command in the product's own program, with the
//! words the [`Surface`] says make it answer in JSON, so a tool answers
//! exactly what the CLI prints and refuses exactly as it refuses: a refusal
//! is the tool's result with `isError`, carrying what the command printed,
//! never a protocol error. Protocol errors are kept for what is not a call
//! of a tool at all: a line that is no JSON, a request without a method, a
//! method or a tool this server does not have.
//!
//! A tool is called by an agent. The commands a [`Surface`] names as a
//! person's decisions are therefore not listed, and neither they nor the
//! switches it names as confirming a step can be called: see [`tools`].

// `origin!`, which build.rs writes from origins.json: every provider address
// this crate reaches is declared there, first so every module below has it.
include!(concat!(env!("OUT_DIR"), "/origins.rs"));

pub mod failures;
pub mod tools;
mod server;

use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::{Command as Process, Stdio};

use dane::{Map, Value, json};
use wisent_errors::Declared;

pub use tools::Tool;

use failures::{EXECUTABLE_UNKNOWN, PROGRAM_SILENT, PROGRAM_UNRUN, STREAM_FAILED};

/// The protocol revision this server speaks, the fleet's.
pub const PROTOCOL_VERSION: &str = "2024-11-05";

const JSONRPC: &str = "2.0";

/// The line is not JSON: JSON-RPC 2.0's parse error,
/// https://www.jsonrpc.org/specification#error_object.
pub const PARSE_ERROR: i64 = -32700;
/// The line is JSON but no request: not an object, or without a method
/// (JSON-RPC 2.0's invalid request, https://www.jsonrpc.org/specification#error_object).
pub const INVALID_REQUEST: i64 = -32600;
/// The method is not one this server answers (JSON-RPC 2.0's method not
/// found, https://www.jsonrpc.org/specification#error_object).
pub const METHOD_NOT_FOUND: i64 = -32601;
/// `tools/call` without a tool this server has, or with arguments that are
/// not an object (JSON-RPC 2.0's invalid params,
/// https://www.jsonrpc.org/specification#error_object).
pub const INVALID_PARAMS: i64 = -32602;

/// The exit status a refusal of the server's own is said with in its
/// envelope, when its cause names none: the platform's failure status
/// (https://doc.rust-lang.org/std/process/struct.ExitCode.html#associatedconstant.FAILURE).
pub const REFUSED_EXIT: i32 = 1;

const SERVED: &str = "this server answers initialize, ping, tools/list and tools/call";

/// What a product declares of its command line as tools.
#[derive(Clone, Copy)]
pub struct Surface {
    /// The product's id: its program's name, and the server's name.
    pub id: &'static str,
    /// The words before every command that make it answer in JSON
    /// (`["--json"]`); none for a product that always does.
    pub lead: &'static [&'static str],
    /// The ids of the output flags the server sets itself, which no call
    /// gives (`["json", "text"]`).
    pub output_flags: &'static [&'static str],
    /// The commands, by their words, that record a person's decision: not
    /// listed, and refused when called.
    pub person_decisions: &'static [&'static [&'static str]],
    /// The ids of the switches a command acts in the world with, which a
    /// person gives (`confirm`, `yes`): no call gives one.
    pub confirming: &'static [&'static str],
    /// The commands, by their words, that serve or follow until they are
    /// stopped (`["log", "tail"]`), beside `serve`, `mcp` and `gui`, which
    /// no product's tools hold: never a tool, since a call waits for its
    /// command's end.
    pub serving: &'static [&'static [&'static str]],
    /// The arguments, each by its command's words and its id, that make that
    /// command run until it is stopped (`(["sources", "sync"], "every")`, to
    /// sync again and again): no call gives one.
    pub withheld: &'static [(&'static [&'static str], &'static str)],
    /// What a refusal of the server's own says as a tool's result.
    pub envelope: fn(&Declared) -> Value,
}

impl Surface {
    /// The surface of `id`, a product that always answers in JSON and has no
    /// decision only a person takes.
    pub const fn new(id: &'static str) -> Surface {
        Surface { id, lead: &[], output_flags: &[], person_decisions: &[], confirming: &[], serving: &[], withheld: &[], envelope }
    }
}

/// A refusal as the one envelope Wisent's command lines print with
/// `--json`: its cause, code, exit status, sentence and fix.
pub fn envelope(declared: &Declared) -> Value {
    json!({
        "cause": declared.cause.id,
        "code": declared.cause.code.as_str(),
        "exit": declared.exit_code(REFUSED_EXIT),
        "sentence": declared.sentence(),
        "fix": declared.fix(),
    })
}

/// What one run of the product's command line left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ran {
    /// The status it ended with; none when a signal ended it.
    pub status: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// The product's command line, run with the words after its name.
pub trait Program {
    fn run(&self, words: &[String]) -> std::io::Result<Ran>;
}

/// The product's own program: the executable serving the tools, and the
/// product's environment prefix when known (`PLON` for `plon`).
pub struct Own(PathBuf, Option<String>);

impl Own {
    /// The executable this process runs, which is `surface`'s product's.
    pub fn current(surface: &Surface) -> Result<Own, Declared> {
        let prefix = surface.id.to_ascii_uppercase().replace('-', "_");
        std::env::current_exe()
            .map(|path| Own(path, Some(prefix)))
            .map_err(|error| Declared::new(&EXECUTABLE_UNKNOWN, &[("product", surface.id), ("answer", &error.to_string())]))
    }

    /// The product's program at `path`: the tools of one build served by a
    /// process that is not that build.
    pub fn at(path: PathBuf) -> Own {
        Own(path, None)
    }
}

impl Program for Own {
    fn run(&self, words: &[String]) -> std::io::Result<Ran> {
        // No input: a command that would ask its terminal reads the end of it.
        let mut process = Process::new(&self.0);
        process.args(words).stdin(Stdio::null());
        // A tool is called by an agent, never the person at the terminal: a
        // product names its actor from the login name or `<PRODUCT>_PERSON`,
        // so neither reaches the command, and `<PRODUCT>_AGENT` names the
        // agent, so a step only a person takes is refused as the product
        // refuses an agent.
        if let Some(prefix) = &self.1 {
            process.env_remove("USER").env_remove("LOGNAME").env_remove(format!("{prefix}_PERSON")).env(format!("{prefix}_AGENT"), "mcp");
        }
        let output = stado_wait::output(&mut process)?;
        Ok(Ran {
            status: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}

/// The tools of one product and the program that runs them.
pub struct Server<P: Program> {
    surface: Surface,
    version: String,
    tools: Vec<Tool>,
    program: P,
}

/// Answer every request line of `input` on `output`, until `input` ends.
/// Blank lines are skipped.
pub fn serve_on<P: Program>(server: &Server<P>, input: impl BufRead, mut output: impl Write) -> std::io::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        if let Some(answer) = server.answer(&line) {
            writeln!(output, "{answer}")?;
            output.flush()?;
        }
    }
    Ok(())
}

/// `<product> mcp`: serve the tools of `command` over standard input and
/// output until the client closes them, each call run in this program. A
/// client that leaves (the pipe closed) ends the serving without a refusal.
pub fn serve(surface: &Surface, command: &argumenty::Command) -> Result<(), Declared> {
    let server = Server::new(surface, command, Own::current(surface)?);
    match serve_on(&server, std::io::stdin().lock(), std::io::stdout().lock()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(Declared::new(&STREAM_FAILED, &[("product", surface.id), ("answer", &error.to_string())])),
    }
}

/// `<product> mcp` for a product's `main`: serve, and say what ended the
/// serving on stderr, since stdout carries the protocol. The exit status
/// is the refusal's.
pub fn run(surface: &Surface, command: &argumenty::Command) -> std::process::ExitCode {
    // fallback: a status past what an exit code holds is still a failure, which exit code 1 states
    std::process::ExitCode::from(u8::try_from(status(surface, command)).unwrap_or(1))
}

/// What [`run`] does, for a `main` that exits with a status of its own
/// making: 0 once the client left, else the refusal's.
pub fn status(surface: &Surface, command: &argumenty::Command) -> i32 {
    match serve(surface, command) {
        Ok(()) => 0,
        Err(refusal) => {
            eprintln!("{refusal}");
            refusal.exit_code(REFUSED_EXIT)
        }
    }
}
