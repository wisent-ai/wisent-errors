//! Where a case's telemetry goes: a collector that answers, one elsewhere, what
//! the system reads, and the span between two moments.

use super::*;

/// The real collector the delivery cases send to; without it they are
/// blocked, never passed.
pub fn collector() -> String {
    const COLLECTOR: &str = concat!(crate::library_prefix!(), "TELEMETRY_TEST_COLLECTOR");
    match std::env::var(COLLECTOR) {
        Ok(address) => address,
        Err(error) => panic!(
            "blocked: {COLLECTOR} names no collector ({error}); set it to a real app collector, \
             https://<collector host>/api/analytics/mobile/collect: these cases run against the real one"
        ),
    }
}

/// The address `collector` answers on, with `path` in place of its own: an
/// address that answers and is not a collector or support.
pub fn elsewhere(path: &str) -> String {
    let real = collector();
    let origin = &real[..real.find("/api/").expect("the collector address has the /api/ path")];
    format!("{origin}{path}")
}

/// What the operating system answers a read of `path` with, asked the way
/// the command asks it.
pub fn os_read(path: &Path) -> String {
    std::fs::read(path).expect_err("the read is refused").to_string()
}

/// Ask the same endpoint independently, without reading the command's refusal.
pub(super) fn post(address: &str, body: &Value) -> Result<klient::blocking::Response, klient::Error> {
    klient::blocking::Client::new()
        .post(address)
        .header("content-type", "application/json")
        .body(body.to_string())
        .send()
}

/// A refused connection, as the same transport reports it on this host.
pub(super) fn unreachable(address: &str, body: &Value) -> String {
    match post(address, body) {
        Err(error) => error.to_string(),
        Ok(response) => panic!("{address} answered HTTP {} on the discard port", response.status().as_u16()),
    }
}

/// POST to the collector host's /robots.txt answers 404 with a page of text.
/// The command owes every character of that page, including its line ends.
pub(super) fn missing_page(address: &str, body: &Value) -> String {
    let response = post(address, body).expect("the collector host answers");
    assert_eq!(response.status().as_u16(), 404);
    let page = response.text().expect("the page is readable");
    assert!(page.ends_with('\n'), "{page:?}");
    Value::String(page).to_string()
}
