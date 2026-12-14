# Holding a product's refusals in its tests: `testing`

What a product's tests hold its words to, in one place instead of a copy in
every `tests/support/`: Rust `wisent_errors::testing` (feature `testing`,
compiled for the tests only) and JavaScript `@wisent/errors/testing`.

```toml
[dev-dependencies]
wisent-errors = { git = "https://github.com/wisent-ai/wisent-errors", version = "2.6", features = ["testing"] }
```

```
npm  "@wisent/errors": "github:wisent-ai/wisent-errors#semver:^2.6.39"
```

## A text held whole

`whole(template, said)` (JS `whole`) is true when `said` is `template` from its
first character to its last, where the template marks the words the test
cannot know:

| mark | stands for |
|---|---|
| `HOLE`, `{hole}` | one or more characters: an operating system's error, a moment, an id a dependency draws |
| `MAYBE`, `{maybe}` | any run of characters, none included: words a dependency may or may not put around the product's own |

Every placing of the marks is tried, so a hole may hold the words that follow
it. `assert_whole(template, said)` (JS `assertWhole(template, said, shown)`)
says both texts when they differ; `each_once(templates, said)` (JS
`eachOnce`) is true when every line matches exactly one template and every
template one line, in any order; `hole(value, kind)` keeps a JSON value of the
kind expected and puts a naming text in place of any other, so a record
compared whole fails there.

## Every value named

`fill(template, values)` fills each `{name}` as the program's renderer does,
and refuses a template with a placeholder `values` leaves out, naming it. A
test names every value; for one the run or a dependency decides it says
`HOLE`:

```rust
fill(&cause.sentence(), &[("path", &path), ("error", HOLE)])
```

`fill_with(template, values, other)` (JS `fillWith`) puts `other` in every
placeholder `values` leaves out, for a refusal whose values no test knows.

## A refusal held to its cause (Rust)

`wisent_errors::Declared::to_json(failure_exit)` serializes a raised refusal
into the six fields below. Use the program's ordinary failure status for
`failure_exit`; usage and retryable causes use their own status.

`declared_causes(bin)` runs `<bin> --json errors list` once per test process,
with nothing of the test's environment but `PATH=/usr/bin:/bin` and a home of
its own, and answers every cause it lists. For a program that needs arguments
before `--json errors list`, use `declared_causes_with_args(bin, &["group"])`.
Each argument list is cached separately. `listed(&listing)` reads a listing
already in hand. A `Cause` gives its `operation()`, `id()`, `code()`, `exit()`,
`retryable()`, `usage()`, and the templates `sentence()`
(`<failed>: <cause>; observed: <observed>`), `fix()` and `refusal()`
(`<sentence>; fix: <remedy>`).

`named(causes, name)` is the one cause `name` names: its id, or
`<operation>/<id>`. An id several functionalities declare in other words, or
with another envelope, is refused until the test names the one it means.
`Declared::new(bin, name)` is that name built where it is written (a
`static`), read from the program the first time it is used, and used as the
`Cause` it names. A product's support module names its own program once:

```rust
pub use wisent_errors::testing::Declared;

/// The refusal `name` of the built program, as tests/support/declared.rs names it.
#[allow(non_snake_case)]
pub const fn Declared(name: &'static str) -> Declared {
    Declared::new(crate::own_bin!(), name)
}
```

| call | holds |
|---|---|
| `held(&answer, &CAUSE, values) -> bool` | the envelope has exactly `cause`, `code`, `exit`, `fix`, `retryable` and `sentence`; the first four as the cause declares them (`retryable` never true for a usage refusal); its sentence and fix `whole` as declared, `fill`ed with `values` |
| `answered_as(what, &answer, &CAUSE, values)` | the same, asserted, saying which field differs |
| `answered_whole(what, &answer, causes)` | the cause the answer names, each placeholder a hole: for a route whose values no test knows |
| `refused_whole(what, &output, &CAUSE, values) -> Value` | the run refused, nothing on stderr, its stdout the envelope as `answered_as` holds it, its status the envelope's exit |
| `refused_by(what, &output, id, sentence, fix) -> Value` | a cause a dependency declares and the program does not list: the six fields, `id`, the sentence and fix `whole`, the status the envelope's exit, nothing on stderr |
| `refusal_template(&CAUSE, values)` | the line a refusal prints where it is not JSON, `<sentence>; fix: <remedy>` and its line break, to hold with `whole` |

`Cause::from_declaration(&OPERATION, &CAUSE, failure_exit)` is a dependency's
declaration, read from its library, as the program would list it.

Tests: `tests/testing/main.rs` and `tests/testing/whole.mjs`.
