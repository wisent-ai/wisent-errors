#!/bin/sh
# Scaffold a temporary Rust consumer of the wisent-errors crate, build it with
# Stado's kompilator (no Cargo runs), run it, and
# show the exit code as a companion to the website integration guide:
#
#   sh docs/examples/rust-consumer.sh
#
# A real consumer pins a git revision; this uses a path dependency on the
# checkout. Everything happens under the checkout's ignored .build directory,
# removed when the script ends.
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
WORK="$ROOT/.build/rust-consumer"
rm -rf "$WORK"
trap 'rm -rf "$WORK"' EXIT

mkdir -p "$WORK/consumer/src"
# kompilator resolves nothing: it builds what a plan writes. The consumer's
# plan is this checkout's own, its wisent-errors package read from the
# checkout by path and no longer a member, with the consumer added as the
# one member, depending on it.
jq --arg crate "$ROOT/rust" '
  ([.packages[] | select(.member) | .id][0]) as $errors
  | .packages |= map(if .member then .member = false | .source.path = $crate | .tests = [] | .bins = [] | .examples = [] else . end)
  | .packages += [{
      id: "consumer 0.0.0", name: "consumer", version: "0.0.0", source: {path: "."}, member: true, edition: "2021",
      lib: null, bins: [{name: "consumer", path: "src/main.rs", required_features: []}], tests: [], examples: [],
      build_script: null, links: null, features: {}, metadata: {},
      units: {target: {features: [], dependencies: [{alias: "wisent_errors", kind: "normal", package: $errors, platform: null}]}}
    }]
' "$ROOT/pakiety.json" > "$WORK/consumer/pakiety.json"

cat > "$WORK/consumer/src/main.rs" <<'MAIN'
use wisent_errors::{Code, Failure, Invalid};

fn main() {
    let refused = Failure::new("toy.store.read", Code::InfraDown, "toy")
        .expect("a well-formed point")
        .detail("error sending request for url (http://192.0.2.10:8765/api/object)");

    let failure = Failure::new("toy.cli.registry-pull", Code::InfraDown, "toy")
        .expect("a well-formed point")
        .impact("the registry read this command needed")
        .caused_by(refused)
        .with_context("attempt", "2");

    println!("render: {}", failure.render());
    for row in failure.chain() {
        println!("  {row}");
    }

    println!("from_upstream_status(503): {}", Code::from_upstream_status(503)); // # 503 Service Unavailable: https://www.rfc-editor.org/rfc/rfc9110#section-15.6.4
    println!("http_status(rate_limit): {}", Code::RateLimit.http_status());
    println!("parse(\"panic\"): {:?}", Code::parse("panic"));
    println!("or_fallback(\"panic\"): {}", Code::or_fallback("panic"));

    match Failure::new("Not A Point", Code::Auth, "toy") {
        Err(error @ Invalid::FailurePoint { .. }) => println!("strict refusal ({}): {error}", error.cause().id),
        other => println!("unexpected: {other:?}"),
    }
    match Failure::new("toy.cli", Code::Auth, "   ") {
        Err(error) => println!("strict refusal: {error}"),
        Ok(_) => println!("unexpected: a blank service was accepted"),
    }

    let salvaged = Failure::or_fallback("Not A Point", Code::Unknown, "");
    println!("salvaged: {}", salvaged.to_json());

    // A retryable failure decides the process exit code.
    std::process::exit(failure.code.exit_code(1));
}
MAIN

status=0  # https://www.gnu.org/software/bash/manual/html_node/Exit-Status.html
kompilator build --package-dir "$WORK/consumer" --bin consumer --out "$WORK/out" >/dev/null
"$WORK/out/consumer" || status=$?
echo "\$? = $status"
