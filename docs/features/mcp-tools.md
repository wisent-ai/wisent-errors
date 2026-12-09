# Serve a program's commands as MCP tools, or say which call or step failed

## Behaviour
`wisent-mcp` serves a program's commands as Model Context Protocol tools over standard input and output: each tool is one command of the program's own command line (`argumenty::Command`), its arguments the command's options, and a call runs the program with them. A call that names an argument the command does not take, or gives one of another type than the tool's schema, is refused before spawning any child process, naming the tool. A call that would record a person's decision or confirm a step that acts in the world is refused (`person-decides`), since an agent calls a tool. When the system does not say where the program is (`executable-unknown`), when it does not start it (`program-unrun`), when the command fails printing nothing (`program-silent`), and when a request cannot be read or an answer written (`stream-failed`), the refusal names the command, the tool, or the stream. Written from `mcp/src/lib.rs`, `mcp/src/server.rs`, `mcp/src/tools.rs`, `mcp/src/tools/schema.rs`, and `mcp/src/failures.rs`.

## Participants
- the agent: sends newline-delimited JSON-RPC 2.0 requests (`initialize`, `ping`, `tools/list`, `tools/call`) on stdin and reads responses on stdout (`mcp/src/lib.rs::serve_on`).
- the program whose commands are served: declared via `Surface` and `argumenty::Command` (`mcp/src/server.rs::Server::new`) and executed per tool call by `Own::run` (`mcp/src/lib.rs:145-163`).
- the operating system: resolves the current executable (`Own::current`, `std::env::current_exe()`), spawns child processes (`std::process::Command`), and carries stdin/stdout pipes.

## Transitions

### served
From `started` to `serving` in `mcp/src/lib.rs::serve` (`Own::current` -> `Server::new` -> `serve_on`) when the program's path is known and the stdio stream is open.
- outcome `serving`: tools declared by `mcp/src/tools.rs::declare` are served via `tools/list` and `tools/call` on locked stdin/stdout; cause `success`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `executable-unknown`: `std::env::current_exe()` fails so the executable path cannot be resolved; `status` prints the refusal to stderr and exits non-zero; cause `executable-unknown`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `stream-failed`: stdin read or stdout write fails with an I/O error other than `BrokenPipe`; `status` prints the refusal to stderr and exits non-zero; cause `stream-failed`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `cancelled`: stdin reaches EOF or stdout hits `io::ErrorKind::BrokenPipe` (`mcp/src/lib.rs:197`); `serve` returns `Ok(())` cleanly without writing partial JSON-RPC frames; cause `success`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `expiry`: not applicable — the stdio MCP server holds no session TTL, lease, or credential token of its own, so `serve_on` runs until EOF or pipe close (attempt: inspected `mcp/src/lib.rs::serve` and `serve_on`, no timer or token exists); cause `not applicable`; test `debt`
- outcome `concurrent-change`: not applicable — `serve` locks `stdin.lock()` and `stdout.lock()` exclusively in one single-threaded synchronous `serve_on` loop and holds immutable `Server` fields after `Server::new` (attempt: inspected `mcp/src/lib.rs:167-172,195`, no mutable shared state exists); cause `not applicable`; test `debt`
- outcome `nothing-left`: a `Command` declaring zero non-person subcommands serves an empty `{"tools": []}` list cleanly (`D3`); cause `success`; test `debt`

### called
From `serving` to `answered` in `mcp/src/server.rs::Server::called` and `Server::run` when a `tools/call` request names a served tool, its arguments pass `tool.command_words(arguments)`, and the child command executes.
- outcome `answered`: child exited 0 and its stdout is returned as `{"content": [{"type": "text", "text": out}], "isError": false}`; cause `success`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `argument-unknown`: call passes an argument key absent from the tool's schema; refused before spawning a child in `tool.command_words` (`mcp/src/server.rs:112-115`); cause `argument-unknown`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `argument-shape`: argument value type mismatches schema; refused before spawning a child in `tool.command_words` (`mcp/src/server.rs:112-115`); cause `argument-shape`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `person-decides`: tool is a person-decision command or carries a confirming switch; refused before spawning a child, naming the CLI command for the person to run directly; cause `person-decides`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `child-refused`: child exited non-zero and printed a refusal on stdout or stderr; `Server::run` (`mcp/src/server.rs:131-136`) relays that text verbatim with `isError: true`; cause `success`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `program-unrun`: OS failed to spawn the executable (`Process::output()` returned `Err`); cause `program-unrun`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `program-silent`: child exited non-zero or was killed by a signal without printing stdout or stderr (`mcp/src/server.rs:137-141`); cause `program-silent`; test `mcp/tests/mcp/main.rs::mcp_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `expiry`: not applicable at the MCP layer — `Own::run` (`mcp/src/lib.rs:157`) enforces no arbitrary server-side deadline (`D5`); each child command enforces its own operation/network deadline and reports expiry as `child-refused` (attempt: verified `Own::run` delegates lifetime to child process); cause `not applicable`; test `debt`
- outcome `cancelled`: client closes pipe or terminates the server while a child runs; `serve_on` stops without writing partial JSON-RPC frames and the OS reaps the child when the server exits; cause `not applicable`; test `debt`
- outcome `concurrent-change`: two MCP server instances invoking the same product run independent child processes that serialize through the target product's own database/file locking (`D4`); cause `success`; test `debt`
- outcome `nothing-left`: not applicable — every `tools/call` targets one named tool from `Server::tools` and either runs or refuses with `INVALID_PARAMS` (`mcp/src/server.rs:97-100`); cause `not applicable`; test `debt`

## Class questions

### outcome-completeness
In `mcp/src/lib.rs::Own::run` (lines 145-163), each child command runs with `Stdio::null()` and is awaited to completion via `process.output()`, leaving no background child process, temp file, or open pipe after `Server::run` returns. In `mcp/src/lib.rs::serve` (lines 193-200), `stdin.lock()` and `stdout.lock()` drop automatically on return, and `serve_on` writes complete newline-delimited frames (`writeln!` + `flush`), so an abrupt process exit leaves no partial state in any store; the OS closes pipes and reaps any in-flight child.

### human-in-flow
`wisent-mcp` never initiates a human wait or prompts interactively: `Own::run` (`mcp/src/lib.rs:148,154-156`) binds stdin to `Stdio::null()`, removes `USER`, `LOGNAME`, and `<PRODUCT>_PERSON`, and sets `<PRODUCT>_AGENT=mcp`, while `mcp/src/tools.rs` refuses `person_decisions` and `confirming` switches synchronously with `person-decides` (`mcp/src/server.rs:112-115`). Not applicable for wait-channel, wait-expiry, person-frustration, or wait-log because no transition blocks waiting for a person; the refusal prints the exact CLI command for the person to run directly in their own terminal if they choose.

### every-variant
`wisent-mcp` is a generic library crate (`mcp/src/lib.rs`), not a closed catalog of products: `mcp/src/tools.rs::declare` traverses every subcommand and option of the caller's `argumenty::Command` recursively and filters by `mcp/src/lib.rs::Surface` (`person_decisions`, `confirming`, `serving`, `withheld`), so every command a product declares is automatically covered without a hand-maintained list. Not applicable for a Stado capability family when a participant fails to answer: `Own::current` resolves `std::env::current_exe()` and `Own::run` spawns it directly via the OS (`std::process::Command`), surfacing OS failures as `executable-unknown`, `program-unrun`, or `stream-failed`.

### identity-model
One served server is one running process of the binary identified by `Surface.id` and `Own::current` (`mcp/src/lib.rs:64,130-135`); one tool is one subcommand path declared from `argumenty::Command`; one call is one JSON-RPC `tools/call` request. `wisent-mcp` holds no user account, login, provider account, or session of its own — `Own::run` (`mcp/src/lib.rs:154-156`) explicitly strips terminal user identity (`USER`, `LOGNAME`, `<PRODUCT>_PERSON`) and sets `<PRODUCT>_AGENT=mcp`, delegating all account, grant, and credential checks to the invoked child command.

### impossibility-after-attempt
In `mcp/src/server.rs::Server::run` (lines 112-118), `tool.command_words(arguments)` validates every argument and person-decision rule and returns `Err(refusal)` before `self.program.run(&words)` is invoked, so refused calls start zero child processes. The `not applicable` claims (`served` `expiry` and `concurrent-change`; `called` `expiry` and `nothing-left`) follow directly from code inspection of `mcp/src/lib.rs::serve_on` (single-threaded synchronous loop over locked stdio with immutable `Server` fields and no session token/timer) and `Server::called` (single named tool lookup).

### user-alternative-path
Because every tool is derived 1:1 from the product's CLI (`D2`), a person can always bypass MCP and run `<product> <subcommand>` directly in their shell — where their own terminal identity is kept and confirming or person-decision commands are allowed — or opt out of exposing specific commands/flags to agents by listing them in `Surface.person_decisions`, `Surface.confirming`, or `Surface.withheld` at `Server::new` (`served` transition, `mcp/src/lib.rs:61-88`).

### observability
Every `called` outcome (success `result`, JSON-RPC protocol `error`, or tool `isError: true` refusal formatted by `mcp/src/lib.rs::envelope` naming cause, code, exit, sentence, and fix) is written as one JSON-RPC 2.0 line to `stdout` in `mcp/src/lib.rs::serve_on` (lines 183-184). Transport-level `served` refusals (`executable-unknown`, `stream-failed`) are printed to `stderr` in `mcp/src/lib.rs::status` (line 216). `wisent-mcp` writes no separate log file; the MCP client retains the stdio transcript and each child command writes to its own product log.

## Decisions
- `D1` [taken-by-session 2026-12-01] A call that would record a person's decision is refused (`person-decides`). Why: an agent calls a tool, and a person's decision taken by an agent is not the person's.
- `D2` [taken-by-session 2026-12-01] Tools are declared directly from the program's own `argumenty::Command`. Why: a tool and its CLI command cannot then drift on accepted arguments or types.
- `D3` [taken-by-session 2026-12-05] A command tree with zero agent-callable subcommands serves an empty `tools/list` (`nothing-left`) rather than refusing startup. Why: `initialize` and `ping` remain healthy and an agent receives an explicit empty tool set instead of a broken transport.
- `D4` [taken-by-session 2026-12-05] `serve_on` processes requests synchronously one at a time on exclusive `stdin.lock()`/`stdout.lock()`, with no internal concurrency cap; concurrent calls across multiple server processes rely on the target product's own locking. Why: stdio JSON-RPC frames cannot interleave safely and child products already own their state locks.
- `D5` [taken-by-session 2026-12-05] `Own::run` imposes no artificial server-side timeout on child commands. Why: long-running product commands own their own deadlines and termination semantics; an arbitrary wrapper timeout would corrupt or prematurely abort valid work.
