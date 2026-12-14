//! `telemetry flush` against the real app collector: an accepted event
//! leaves the queue, an app it does not declare stays queued with its
//! refusal, a collector failing on its own side keeps the events with its
//! own failure, and an address that answers but is not the collector is
//! named.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis --test telemetry delivery::reached::
//!
//! - Rule 4: the flush is the crate's command line run as a process
//!   (`Case::run`, main.rs), its event queued by the command's own
//!   `telemetry failure`, sent over the network to the real collector
//!   the deployment names (with its declared app and a deployment failing
//!   on its own side), given to the command as its own collector override.
//!   That variable is
//!   not a stand-in: it is how an operator points the product at a
//!   self-hosted collector, and the collector at the other end is the real one.
//!   A case whose variable is unset fails with `blocked:` naming it.
//! - Rule 5: each case reads back the exit status, the document the flush
//!   printed, the whole refusal on stderr, `delivery.json` and the queue on
//!   disk: an accepted event is gone from the queue directory, a refused
//!   one is still there, byte for byte the event that was queued.
//!
//! The expected HTTP status and answer come from posting the queued
//! event independently to the refusing address, not from the CLI's output.

use dane::{json, Value};

use super::{delivery, queue_one, stopped, DECLARED_APP, ONE_WAITS};
use crate::names::COLLECTOR_URL;
use crate::serving::{missing_page, post};
use crate::{collector, elsewhere, Case, FAILURE, PRODUCT, RETRY};

fn an_event_reaches_the_collector() {
    let mut case = Case::for_app("accepted", &DECLARED_APP);
    case.set(COLLECTOR_URL, collector());
    let event = queue_one(&mut case);
    let sent = case.run(&["telemetry", "flush"]).succeeded();
    case.note("event", json!(event));
    assert_eq!(sent, json!({ "sent": 1, "remaining": 0, "stopped": null, "skipped": null }));
    assert!(case.queued().is_empty(), "the accepted event left the queue");
    assert_eq!((&delivery(&case)["sent"], &delivery(&case)["remaining"]), (&json!(1), &json!(0)));
    assert_eq!(case.run(&["telemetry", "status"]).succeeded()["queued"], 0);
}

fn an_app_the_collector_does_not_declare_stays_queued_with_its_refusal() {
    let app = "example-product-undeclared";
    let mut case = Case::for_app("undeclared-app", app);
    let address = collector();
    case.set(COLLECTOR_URL, address.as_str());
    let event = queue_one(&mut case);
    let queued = case.queued();
    let response = post(&address, &queued[0]).expect("the collector answers");
    assert_eq!(response.status().as_u16(), 403);
    let answer: Value = dane::from_str(&response.text().expect("the collector's refusal")).expect("the collector answers JSON");
    let Some((_, path)) = address.split_once("://").and_then(|(_, rest)| rest.find('/').map(|at| rest.split_at(at))) else {
        panic!("the collector address has a path: {address}");
    };
    assert_eq!(
        (&answer["cause"], &answer["error"], &answer["remedy"]),
        (
            &json!("app-undeclared"),
            &json!(format!("POST {path}: recording an event of mobile app {app}: no mobile app this deployment declares with a collector answers to {app}, so an event from it is not stored; observed: the beacon named app {app}")),
            &json!(format!("send the app id the mobile analytics settings declare, or declare {app} there with its collector URL and an analytics backend")),
        ),
        "the collector's own words"
    );
    let ran = case.run(&["telemetry", "flush"]);
    stopped(
        &case,
        &ran,
        FAILURE,
        &format!("sending event {event} to {address}: the collector refused HTTP 403: {answer}{ONE_WAITS}"),
        &format!("the answer names what the collector refuses and how to fix it; when its cause is app-undeclared, declare app {app} in the collector deployment's MOBILE_ANALYTICS_APPS_JSON with its collector URL and an analytics backend; the events are sent again on the next flush"),
        "collector-refused",
        "refused",
    );
    assert_eq!(case.queued(), queued, "the refused event still waits, as it was queued");
}

/// A collector deployment that answers every event of a declared app with
/// a server error, such as one whose database it cannot reach.
fn failing_collector() -> String {
    const FAILING: &str = concat!(crate::library_prefix!(), "TELEMETRY_TEST_FAILING_COLLECTOR");
    match std::env::var(FAILING) {
        Ok(address) => address,
        Err(error) => panic!(
            "blocked: {FAILING} is not set ({error}); set it to a collector deployment that answers with a server error, such as one that cannot reach its database"
        ),
    }
}

fn a_collector_failing_on_its_side_keeps_the_events_with_its_own_failure() {
    let failing = failing_collector();
    // The collector checks the app before it writes: only an app it declares
    // reaches the store that fails.
    let mut case = Case::for_app("failing-collector", &DECLARED_APP);
    case.set(COLLECTOR_URL, failing.as_str());
    let event = queue_one(&mut case);
    let queued = case.queued();
    let response = post(&failing, &queued[0]).expect("the failing collector answers");
    let status = response.status().as_u16();
    let body = response.text().expect("the collector's answer");
    assert!((500..600).contains(&status), "the deployment must fail on its side: HTTP {status}: {body}");
    // JSON is quoted compactly; a non-JSON server error is one JSON string.
    let answer = dane::from_str::<Value>(&body).unwrap_or_else(|_| Value::String(body));
    let ran = case.run(&["telemetry", "flush"]);
    stopped(
        &case,
        &ran,
        RETRY,
        &format!("sending event {event} to {failing}: the collector failed on its own side, HTTP {status}: {answer}{ONE_WAITS}"),
        &format!("nothing on this machine is to fix: the events are sent again on the next flush; a collector that keeps failing is reported with `{PRODUCT} support report`, or from an app's Help → Report a Problem"),
        "collector-failed",
        "infra_down",
    );
    assert_eq!(case.queued(), queued, "the event still waits");
}

fn an_address_that_is_not_a_collector_is_named() {
    let mut case = Case::new("not-a-collector");
    let address = elsewhere("/robots.txt");
    case.set(COLLECTOR_URL, address.as_str());
    let event = queue_one(&mut case);
    let queued = case.queued();
    let page = missing_page(&address, &queued[0]);
    let ran = case.run(&["telemetry", "flush"]);
    stopped(
        &case,
        &ran,
        RETRY,
        &format!("reading the collector's answer to event {event}: the answer is not the collector's {{\"ok\": true}}: {page}; observed: HTTP 404 from {address}"),
        &format!("check that {address} is the telemetry collector, /api/analytics/mobile/collect"),
        "collector-answer-unreadable",
        "infra_down",
    );
    assert_eq!(case.queued(), queued, "the event still waits");
}

/// One flush journey: acceptance, refusal, an unreadable answer and a server failure.
#[test]
fn telemetry_delivery_reached_refuses_what_it_cannot_do_and_does_the_rest() {
    an_app_the_collector_does_not_declare_stays_queued_with_its_refusal();
    an_event_reaches_the_collector();
    an_address_that_is_not_a_collector_is_named();
    a_collector_failing_on_its_side_keeps_the_events_with_its_own_failure();
}
