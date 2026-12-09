//! The refusals of a product's Model Context Protocol surface: a call whose
//! arguments are not the tool's, and the product's own program not run to
//! an answer. Each names the test that provokes it, this crate's own
//! (`tests/mcp`), whose name the sector runtime's suite shares
//! (`wisent-sector/tests/mcp`). `executable-unknown` and `stream-failed`
//! come only from the system (no path to the running program, a standard
//! output closed under the server), which no local state provokes.

use wisent_errors::{Cause, Code, Operation};

/// The page every cause is an anchored line on.
pub const DOCS: &str = concat!(origin!("wisent.com"), "/docs/mcp/refusals");

pub static ARGUMENT_UNKNOWN: Cause = Cause {
    id: "argument-unknown",
    code: Code::Refused,
    usage: true,
    exit: None,
    failed: "calling the tool {tool}",
    cause: "the call names an argument the command does not take",
    observed: "argument {argument}; the tool takes: {takes}",
    remedy: "pass only the arguments tools/list declares for {tool}",
    test: "tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest",
};

pub static ARGUMENT_SHAPE: Cause = Cause {
    id: "argument-shape",
    code: Code::Refused,
    usage: true,
    exit: None,
    failed: "calling the tool {tool}",
    cause: "an argument is not of the type the tool's schema declares",
    observed: "{argument} was {given}",
    remedy: "pass {argument} as {declared}",
    test: "tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest",
};

pub static PERSON_DECIDES: Cause = Cause {
    id: "person-decides",
    code: Code::Refused,
    usage: false,
    exit: None,
    failed: "calling the tool {tool}",
    cause: "the call would record a person's decision or confirm a step that acts in the world, and a tool is called by an agent",
    observed: "`{command}`",
    remedy: "have the person who answers for it run that command themselves",
    test: "tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest",
};

pub static EXECUTABLE_UNKNOWN: Cause = Cause {
    id: "executable-unknown",
    code: Code::Config,
    usage: false,
    exit: None,
    failed: "serving {product}'s commands as tools",
    cause: "the system does not say where the program serving them is, and every tool runs that program",
    observed: "{answer}",
    remedy: "start {product} by the path of its installed program",
    test: "tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest",
};

pub static PROGRAM_UNRUN: Cause = Cause {
    id: "program-unrun",
    code: Code::Config,
    usage: false,
    exit: None,
    failed: "running `{command}` for the tool {tool}",
    cause: "the system did not start {product}'s program",
    observed: "{answer}",
    remedy: "run `{command}` in a terminal to read what the system says, and install {product} again when its program is gone",
    test: "tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest",
};

pub static PROGRAM_SILENT: Cause = Cause {
    id: "program-silent",
    code: Code::Refused,
    usage: false,
    exit: None,
    failed: "running `{command}` for the tool {tool}",
    cause: "the command ended without success and printed nothing",
    observed: "{status}",
    remedy: "run `{command}` in a terminal to read how it ends there",
    test: "tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest",
};

pub static STREAM_FAILED: Cause = Cause {
    id: "stream-failed",
    code: Code::Config,
    usage: false,
    exit: None,
    failed: "serving {product}'s commands as tools over standard input and output",
    cause: "a request could not be read or an answer could not be written",
    observed: "{answer}",
    remedy: "start `{product} mcp` again from the client that speaks to it",
    test: "tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest",
};

/// The causes of the server itself, in the order a catalogue lists them.
pub const CAUSES: &[&Cause] =
    &[&ARGUMENT_UNKNOWN, &ARGUMENT_SHAPE, &PERSON_DECIDES, &EXECUTABLE_UNKNOWN, &PROGRAM_UNRUN, &PROGRAM_SILENT, &STREAM_FAILED];

/// `<product> mcp` as a product lists it among its own functionalities.
pub static MCP: Operation = Operation {
    id: "wisent_mcp.serve",
    entries: &["<product> mcp", "wisent_mcp::serve", "wisent_mcp::run"],
    uses: &[],
    summary: "answer every command of the product as a Model Context Protocol tool over standard input and output",
    docs: DOCS,
    causes: CAUSES,
    warnings: &[],
};
