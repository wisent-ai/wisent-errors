//! `--product <file> telemetry flush`: what the real app
//! collector accepts leaves the queue, every way a flush can stop is said
//! whole and leaves the events waiting on disk, and an address or a
//! background flush that cannot be used is refused before anything is
//! sent. `reached` holds the cases that talk to the real collector,
//! `unreached` those that never reach one: a gate host without the
//! collector still runs every case that does not need it.
//!
//! A flush prints what it did (`sent`, `remaining`, `stopped`, `skipped`)
//! and, when it stopped, says why on stderr in the three lines of every
//! refusal and exits with the cause's status; each case reads both, then
//! `delivery.json` and the queue back from disk.

mod reached;
mod unreached;

use std::sync::LazyLock;

use dane::{json, Value};

use crate::names::DELIVER;
use crate::{refusal, Case, Ran};

/// `delivery.json`, the outcome of the last flush as `telemetry status` reads it.
fn delivery(case: &Case) -> Value {
    case.json("delivery.json")
}

/// The id of the one event waiting in the case's queue, read from disk.
fn queued_event(case: &Case) -> String {
    let queued = case.queued();
    let [event] = queued.as_slice() else {
        panic!("one event is queued: {queued:?}");
    };
    event["eventId"].as_str().expect("the event's id").to_owned()
}

/// Answer errors and report one failure through the command; the id of
/// the event it queued.
fn queue_one(case: &mut Case) -> String {
    case.run(&["telemetry", "level", "errors"]).succeeded();
    case.run(&["telemetry", "failure", "example-product.pairs.import", "not_found", "--detail", "the pairs file is not there"]).succeeded();
    queued_event(case)
}

/// The app the collector's MOBILE_ANALYTICS_APPS_JSON declares for these
/// cases, read once.
const APP_ID: &str = concat!(crate::library_prefix!(), "TELEMETRY_TEST_APP_ID");
static DECLARED_APP: LazyLock<String> = LazyLock::new(|| match std::env::var(APP_ID) {
    Ok(app) => app,
    Err(error) => panic!("blocked: {APP_ID} is not set ({error}); set it to an app the collector's MOBILE_ANALYTICS_APPS_JSON declares"),
});

/// What a flush that stopped with one event still waiting says it observed.
const ONE_WAITS: &str = "; observed: 1 event(s) stay queued";

/// A stopped flush must say the same complete refusal on stderr, in the
/// printed document and in the record that `telemetry status` reads.
fn stopped(case: &Case, ran: &Ran, status: i32, sentence: &str, fix: &str, cause: &str, code: &str) {
    let printed = ran.ended(status, &refusal(sentence, fix, DELIVER, cause, "telemetry"));
    let failure = json!({ "error_code": code, "detail": sentence, "remedy": fix });
    assert_eq!(printed, json!({ "sent": 0, "remaining": 1, "stopped": failure, "skipped": null }));
    assert_eq!(delivery(case)["stopped"], failure, "delivery.json keeps the refusal");
}
