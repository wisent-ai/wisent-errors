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

/// The middle of `text` between the exact `prefix` and `suffix`, which it
/// must hold: the words of the collector, support or the transport inside
/// a sentence otherwise compared whole.
pub fn between<'a>(text: &'a str, prefix: &str, suffix: &str) -> &'a str {
    let Some(middle) = text.strip_prefix(prefix).and_then(|rest| rest.strip_suffix(suffix)) else {
        panic!("{text:?} is not {prefix:?}…{suffix:?}");
    };
    middle
}
