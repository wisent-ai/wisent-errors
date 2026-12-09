# Changelog

## Unreleased

- `wisent-mcp` 0.1.0 (`mcp/`) lives here, moved unchanged from wisent-formats with its
  test (`tests/mcp`, gate `rust-mcp`) and `docs/features/mcp-tools.md`: it takes
  `wisent-errors`, so in wisent-formats the two repositories required each other; a
  dependent takes it from this repository with `dir` `mcp`. `wisent-embed` and
  `wisent-embed-macros` are read from wisent-formats (`embed`, `embed/macros`) instead of
  from Kodeks, and `wisent-args` and `wisent-args-derive` (`args`, `args/derive`) join
  the packages read from wisent-formats.

- `stado-wait` 0.2.4 and `skarbiec-crypto` 0.1.0 are read from wisent-formats (`wait`
  and `crypto`) instead of from stado (`stado-rs/wait`) and skarbiec (`crates/crypto`);
  same versions, features and dependencies.

- Rust: the build script is the one call to `wisent_embed::build::write_origins()`, wisent-formats's
  `wisent-embed` taken as a build dependency, instead of a copy of it; the `origin!` macro it
  writes from `origins.json` is unchanged.

- `wisent_errors::testing` (feature `testing`, for a product's tests) and
  `@wisent/errors/testing` hold a product's refusals as each product's
  `tests/support/` held them in a copy of its own: `whole`, `HOLE` (one or
  more characters), `MAYBE` (any, none included), `assert_whole`,
  `each_once`, `hole`, `fill` and `fill_with`; in Rust also
  `declared_causes(bin)`, `listed`, `named`, `Cause`, `Declared`, `held`,
  `answered_as`, `answered_whole`, `refused_whole`, `refused_by` and
  `refusal_template`. Where the copies differed the stricter reading holds:
  a hole owes a character; `fill` refuses a placeholder the test gives no
  value for instead of making it a hole; an envelope holds exactly its six
  fields with the declared code, exit and retryable; a refused run says
  nothing on stderr; an id two functionalities declare in other words is
  refused until named `<operation>/<id>`; `each_once` gives each template a
  line of its own however the lines fit. `docs/guides/testing.md`; proved by
  `tests/testing/main.rs` and `tests/testing/whole.mjs`.

- Filing a support report and reading one back are network waits of `stado_wait`, said on
  stderr and listed by `stado waits`, as delivering telemetry already was.

- The Python package `wisent_errors` (`python/`) is gone, and with it the pip
  dependency form: a Python consumer moves to the Rust crate, which builds,
  renders and chains the same envelope (`Failure::new`, `Failure::or_fallback`,
  `render`, `chain`), classifies the same codes (`Code::parse`,
  `Code::or_fallback`, `Code::from_upstream_status`, `exit_code`) and holds a
  declaration to the same rules (`template_problems`, `catalogue_problems`).
  `codegen/generate.mjs` writes three runtimes, `wisent_errors.envelope.build`
  is started through Rust, JavaScript and Swift, and `ci/check.mjs` checks
  those three catalogues. The nine untested-cause entries that pointed at
  Python tests are gone with the runtime they stood for.

- A refused collector address, a refused event and an answer that is not the
  collector's now tell the user to name "the telemetry collector" and "the
  collector deployment" instead of the internal name of the service behind it.

- A write that a process dying cut short no longer leaves its
  `<file>.partial` beside the telemetry files for good: each partial names its
  writer's process, and the next write of that file or listing of the queue
  removes one whose writer is gone.

- The README and `docs/command-line.md` build the `wisent-errors` program with
  kompilator from a checkout instead of `cargo install`, and say that the
  plan compiles `cli-output` and `diagnosis`, not `telemetry`.

- A placeholder no site passes lists every name the sites pass (was: the first 40).

- `wisent_errors.inventory.list` and `node tests/inventory.mjs` are gone with
  `tests/tools/inventory.mjs`: the fleet's revision probes are played by Oko
  (`oko/rust/src/defects/closing/probes`), so no repository keeps a copy.
  `ci/check.mjs` no longer reads `tests/inventory.mjs` as a raising site, and
  `tests/tools/errors.mjs` reads `ship.check`'s `vocabulary-differs` as its
  example of a listed cause.

- `Fault`, `Fallible` and `Within` carry a failure through `?` in a program
  that reports rather than matches: `within`/`within_with` say what each
  layer was doing and keep the value they are given, so `downcast_ref` still
  finds a typed layer; `above` raises an error that `layers()` yields as
  itself; `fault!`, `fail!` and `require!` make, return and assert one, an
  error given to `fault!` staying the error it is. `{:#}` joins every layer
  with `: `, and a `main` returning one prints `Caused by:` under the
  outermost layer. Every Wisent program that took these from `anyhow` takes
  them from here.
- `wisent-errors-swift` refuses an option that takes one value when it is
  given more than once (`wisent_errors.swift_cli.arguments.option-repeated`,
  naming every value given), instead of running on the last one. Proved by
  `tests/declaration/DeclarationRuleTests.swift::test_declaration_cause_holds_one_cause_to_every_declaration_rule`,
  which now also asserts each required field left out, an unknown option, an
  option without its value and an operand.
- `tests/telemetry/support.rs` no longer posts to httpbin.org, a public
  service standing in for an address that is not support; the real
  collector's origin still provokes `support-answer-unreadable`.
- A rendered failure says its own code's summary and whose it is, so a
  failure that is not an outage no longer reads as a policy refusal of the
  request or its credentials. Proved by
  `tests/envelope/build.rs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`.
- `telemetry status` names an installation or delivery file it cannot read
  as `{"unreadable": …}` with the refusal's sentence, as `level` and `queued`
  do, instead of `null`. Proved by
  `tests/telemetry/store.rs::telemetry_status_says_every_file_as_it_finds_it`.
- Turning Swift telemetry off throws the store's refusal when the queue
  cannot be removed instead of dropping it with `try?`.
  Proved by
  `tests/telemetry/swift/ConsentAndStoreTests.swift::test_turning_off_names_a_queue_it_cannot_remove`.
- An upstream's 501 and 505 are both `config` in every runtime's catalogue.
  Proved by `tests/upstream/server-side.mjs`.

- [Unreleased (part 1)](changelog/unreleased/1/part-1.md)
- [Unreleased (part 2)](changelog/unreleased/1/part-2.md)
- [Unreleased (part 3)](changelog/unreleased/1/part-3.md)
- [Unreleased (part 4)](changelog/unreleased/1/part-4.md)
