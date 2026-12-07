<!-- wisent-banner:start -->
<p align="center">
  <img src="assets/readme-banner.webp" alt="wisent-errors by Wisent" width="100%">
</p>
<!-- wisent-banner:end -->

<!-- wisent-readme-signals:start -->
[![Source](https://img.shields.io/badge/GitHub-Source-181717?logo=github)](https://github.com/wisent-ai/wisent-errors) [![Issues](https://img.shields.io/badge/GitHub-Issues-181717?logo=github)](https://github.com/wisent-ai/wisent-errors/issues) [![Wisent](https://img.shields.io/badge/Wisent-Website-0B0B0B)](https://wisent.com) [![Discord](https://img.shields.io/badge/Discord-Join-5865F2?logo=discord&logoColor=white)](https://discord.gg/qRjpkthq54) [![LinkedIn](https://img.shields.io/badge/LinkedIn-Follow-0A66C2?logo=linkedin&logoColor=white)](https://www.linkedin.com/company/wisent-ai/) [![X](https://img.shields.io/badge/X-Follow-000000?logo=x&logoColor=white)](https://x.com/wisentai) [![Enterprise](https://img.shields.io/badge/Enterprise-Book%20a%20call-0B0B0B?logo=calendly)](https://calendly.com/lbartoszcze)
<!-- wisent-readme-signals:end -->

# wisent-errors

One failure envelope for the whole fleet: one vocabulary, one shape, one place to
look a code up. Three runtimes -- Rust, JavaScript, Swift -- generated from
one catalogue and proven byte-identical to each other.

## The envelope

```json
{
  "failure_point": "brama.dispatch.bounded-rotation",
  "error_code": "rate_limit",
  "service": "brama",
  "impact": "one model request",
  "severity": "warning",
  "retryable": true,
  "outage": false,
  "detail": "all bounded 'claude-code' credentials unavailable for agent",
  "remedy": "wait for the provider's rate window to reset, or add a bounded credential for the agent",
  "cause": {
    "failure_point": "brama.gateway.oauth-refresh",
    "error_code": "auth",
    "service": "brama",
    "impact": "one credential refresh",
    "severity": "warning",
    "retryable": false,
    "outage": false,
    "detail": "invalid_grant -- Refresh token not found or invalid",
    "remedy": "sign the subscription's account in again: the provider no longer honours the stored refresh token"
  }
}
```

`cause` is the one field this package adds to what the fleet already had, and it
is the whole point. Three layers independently dropped the reason they were
given: a launcher that skipped a subscription with a bare `continue`, a refresh
that logged a status without the body, a credential write that reported failure
without the error. `cause` makes the nesting explicit, so the sentence that
actually explains the outage — here, Anthropic's `invalid_grant` — travels with
the failure instead of being reconstructed by hand.

`detail` and `impact` are optional and serialize as `null`; `failure_point` is
a dotted lowercase path of one segment or more, and a malformed one is refused
naming the segment and the character that broke it. Why each rule is what it
is: [docs/maintaining/history.md](docs/maintaining/history.md).

`remedy` is what would fix it: the command to run, the declaration to change,
the dependency to bring back. A refusal that names what failed and why but not
what fixes it leaves its reader to rediscover the fix, which is the same work
the refusal was supposed to save. It is `null` only where nothing the reader
does can help, and the key is always present, like `detail`.

## Every functionality declares how it fails

"Operation did not succeed" is a failure nobody analysed. The analysis belongs
to the functionality, done once, for every cause it can meet — including the
ones nobody has met yet, because whoever meets one first has nothing else to
go on. The unit is the functionality, not the command: one command runs
several functionalities (a registry read, a store write, a connection to a
host), and many run with no command at all — a worker's loop, an API route, a
desktop screen, a routine. `wisent_errors::operation` is where it is written
down; an `Operation` is one functionality, named by its failure point:

```rust
use wisent_errors::{Cause, Code, Operation};

pub static FLEET_UNDECLARED: Cause = Cause {
    id: "fleet-undeclared",
    code: Code::Refused,
    usage: false,
    exit: None,
    failed: "placing '{name}' in fleet '{fleet}'",
    cause: "the registry declares no fleet named '{fleet}'",
    observed: "declared fleets: {declared}",
    remedy: "declare it with `stado fleet create {fleet}`, or name a declared fleet with --fleet",
    test: "tests/fleet/enroll_failures.rs::enroll_refuses_an_undeclared_fleet",
};

pub static ENROLL: Operation = Operation {
    id: "stado.fleet.enroll",
    entries: &["stado fleet enroll", "Desktop: Hosts → Enroll a machine"],
    uses: &[&REGISTRY_WRITE, &HOST_CONNECT],
    summary: "register a machine verified over SSH",
    docs: "https://stado.wisent.com/docs/cli/fleet",
    causes: &[&FLEET_UNDECLARED /* , every cause of its own steps */],
    warnings: &[],
};
```

`entries` are every way the functionality is started and `uses` the
functionalities it runs. One declaration gives the refusal, the raised error,
the envelope, the exit status and the listing, and every runtime holds it to
the same rules; all of it is in [docs/guides/declaring.md](docs/guides/declaring.md).

### The lint a product runs

`ci/error-standard.mjs` holds a product's tree to the same standard: `scan`
refuses a generic error sentence in its source, `catalogue` applies the
declaration rules to its `errors list --json` and, with `--repository`, reads
its tests and raising sites; what each refuses is in
[docs/maintaining/layout-and-checks.md](docs/maintaining/layout-and-checks.md#the-lint-a-product-runs).
Warnings are declared beside causes: [docs/guides/warnings.md](docs/guides/warnings.md).

### Holding refusals in a product's tests, behind `testing`

The Rust crate's `testing` feature (`wisent_errors::testing`) and
`@wisent/errors/testing` are what a product's tests hold its words to: a
text whole to a template whose `{hole}` stands for words the run decides,
every value of a declaration named, and in Rust a refusal's envelope held
whole to the cause the built program's `errors list --json` declares:
[docs/guides/testing.md](docs/guides/testing.md).

## Reporting a failure must never fail

An error path that throws takes the diagnosis with it, which is how hours of an
outage end up with no record of why. Two products hold that invariant explicitly,
so the package does too:

```js
import { failureOrFallback } from '@wisent/errors';

// Never throws. An unknown code becomes `unknown`, a malformed failure point is
// kept verbatim because an operator still needs it, and each violation is
// recorded in `context` under a `wisent_errors.` key -- so the defect travels in
// the data instead of becoming an exception raised inside a `catch`.
const envelope = failureOrFallback({ failurePoint: whatever, code: maybe, service });
```

`failure()` and `Failure::new` stay strict, for call sites that want to fail loud.
`codeOrFallback` / `Code::or_fallback` / `Code.orFallback` coerce one code
without throwing; three products wrote that coercion by hand during their
migration, which is the duplication this package exists to remove.

An envelope carries its `detail` whole: `failure()`, `Failure::detail` and the
fallback builders strip only the whitespace around it, because a cut detail is a
cut diagnosis. The package has no trim and no width: a product that printed a
detail into a narrower place cut off the part that said why.

## Use it

```js
import { failure, raise, render } from '@wisent/errors';

raise({
  failurePoint: 'brama.dispatch.bounded-rotation',
  code: 'rate_limit',
  service: 'brama',
  impact: 'one model request',
  detail: providerText,
  cause: refreshFailure,          // optional, recursive
  context: { subscription: id },  // optional, scalars only
});
```

```rust
use wisent_errors::{Code, Failure};

let refused = Failure::new("brama.gateway.oauth-refresh", Code::Auth, "brama")?
    .impact("one credential refresh")
    .detail(provider_text)
    .with_context("subscription", id);
```

The Rust crate's `telemetry` feature and the Swift package's `WisentTelemetry`
report what failed on a user's machine, with the user's consent and with the
home directory and host name taken out, file a user's support report, and
count the frustration signals only a client sees; every event they can send is
declared once in `telemetry::EVENTS`. The contracts are
[docs/telemetry.md](docs/telemetry.md), [docs/support.md](docs/support.md) and
[docs/guides/swift-reporter.md](docs/guides/swift-reporter.md); `tests/telemetry/` runs both
clients against the real collector and a real `wisent-customer-support`, the
Rust one through the `wisent-errors` command line below.

The `diagnosis` feature is a product's `doctor`: one `diagnosis::Check` per
functionality of its failure catalogue, tried now or skipped with why, and
`diagnosis::problems` fails the product's test when a functionality has no
check ([docs/diagnosis.md](docs/diagnosis.md)).

`Code::from_upstream_status` / `fromUpstreamStatus` / `Code.fromUpstream(status:)`
classify an HTTP status the same way in all three. A 5xx is `infra_down` and
never `not_found`: collapsing server errors into "nothing there" is what let a
storage outage read as an empty queue. A 402 Payment Required is `auth`: the
vendor refuses the account the credential belongs to until it pays, and
repeating the call repeats the refusal (`node --test
tests/upstream/payment-required.mjs`).

`render` prints one line: the code's summary, whose the failure is (the
catalogue's `whose` for that code, the same in every runtime), whether retrying
helps, then the envelope. What `whose` says per code, and what the package
leaves to each product: [docs/maintaining/history.md](docs/maintaining/history.md).

### CLI output, behind `cli-output`

The Rust crate also carries what every Wisent CLI prints and reads, off by
default so the envelope stays dependency-free. With
`features = ["cli-output"]`, `wisent_errors::cli_output` gives
`read_json(path)` (each refusal a declared cause of
`wisent_errors.cli_output.read_json`: the file absent, a directory, not
readable, not JSON with the line and column, cut short, or JSON of the wrong
shape with the type it was read as), `output(&value, text)` (pretty JSON, or
with `text` one `path: value` line per field from the same document; a result
JSON cannot hold and a closed standard output are declared causes too, never a
panic) and `text_lines`, the flattening behind it: keys joined with `.`, array
items as `[index]`, `-` for null and for an empty array or object.

### The command line: `wisent-errors`

The crate's own program carries the telemetry and support commands every
product CLI carries from it, for the product a JSON file names (its `id`,
`app_id`, `version` and, optionally, the `flush` command that sends its
queue), so a product written in any language reports through it; a `doctor`
over those functionalities; and its declared warnings:

kompilator builds it from a checkout with the features `pakiety.json`
compiles (`cli-output` and `diagnosis`); the `telemetry` commands below need
a plan that also compiles `telemetry`, which this `pakiety.json` does not:

```sh
git clone https://github.com/wisent-ai/wisent-errors
kompilator build --package-dir wisent-errors/rust --release --bin wisent-errors
wisent-errors --product product.json telemetry level errors
wisent-errors --product product.json telemetry failure example-product.pairs.import not_found --detail "…"
wisent-errors --product product.json telemetry flush
wisent-errors --product product.json doctor
```

Every command, what it prints, each refusal and its exit status:
[docs/command-line.md](docs/command-line.md).

### The installed CLI, from a Mac app: `WisentProgram`

The Swift package's `WisentProgram` finds a product's installed CLI only where
its release installer puts it, admits it only when the fleet signed it, and
runs it once in a process group of its own; how is in
[docs/guides/installed-program.md](docs/guides/installed-program.md).

### The Swift package's command line: `wisent-errors-swift`

The package's executable drives its three libraries the way an app drives
them: `envelope build|read`, `declaration cause|check`, `telemetry
status|set|failure|show|flush|settings`, `support report|status` and
`program run <name> [-- <arguments>]`. Each refusal is a declared cause
(`catalogue/failures/swift-cli.json`), printed in the same three lines as the
package's other commands and exiting with the cause's status. The Swift tests
run it as a process from the products directory `swift test` builds it into:

```sh
swift build --product wisent-errors-swift
.build/debug/wisent-errors-swift envelope build --point stado.fleet.enroll --code refused --service stado
.build/debug/wisent-errors-swift program run stado -- --version
```

Every command, what it prints and its refusals:
[docs/guides/swift-reporter.md](docs/guides/swift-reporter.md#the-command-line-wisent-errors-swift).

## Layout, and how it stays one thing

What each directory holds, and the checks that keep the catalogue, the
declaration rules and the three runtimes one thing, are in
[docs/maintaining/layout-and-checks.md](docs/maintaining/layout-and-checks.md). Generated files are
committed, so a consumer needs no build step, and `ci/check.mjs` fails if they
drift from the catalogue or this package's own failures break its own rules.

Consumers run the second guard against their own tree:

```
$ node ci/no-handrolled-envelope.mjs ../probierz/agent
Error: reading 41 source file(s) under ../probierz/agent for hand-built envelopes: 2 line(s) write failure_point or error_code outside the package, ...
  ../probierz/agent/failure.mjs:258  failure_point: point.id,
  ../probierz/agent/failure.mjs:259  error_code: classified.code,
```

## More

Who still restates the envelope: [docs/maintaining/finding-implementations.md](docs/maintaining/finding-implementations.md).
Why it is shaped so: [docs/maintaining/history.md](docs/maintaining/history.md); pinning a revision:
[docs/maintaining/pinning.md](docs/maintaining/pinning.md); what changed: [CHANGELOG.md](CHANGELOG.md).
