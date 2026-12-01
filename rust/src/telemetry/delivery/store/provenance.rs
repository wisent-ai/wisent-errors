//! What a record says of where and when it was made: a random id, the local
//! and UTC time, the platform, the operating system's version and the host's
//! name.

use super::*;

/// A random version-4 UUID, or `None` when the system has no randomness to
/// give, in which case nothing is queued under a made-up id.
pub(crate) fn random_id() -> Option<String> {
    let mut bytes = u128::to_be_bytes(Default::default());
    // fallback: no randomness to give leaves nothing queued under a made-up id, as documented
    // discarded: why the system gave no randomness changes nothing the caller does; it queues nothing either way
    system::random::fill(&mut bytes).ok()?;
    bytes[6] = (bytes[6] & 0x0f) | 0x40; /* https://www.rfc-editor.org/rfc/rfc9562.html#section-5.4 */
    bytes[8] = (bytes[8] & 0x3f) | 0x80; /* https://www.rfc-editor.org/rfc/rfc9562.html#section-4.1 */
    let (time_low, rest) = bytes.split_first_chunk()?;
    let (time_mid, rest) = rest.split_first_chunk()?;
    let (version, rest) = rest.split_first_chunk()?;
    let (variant, node) = rest.split_first_chunk()?;
    let node: String = node.iter().map(|byte| format!("{byte:02x}")).collect();
    Some(format!(
        "{:08x}-{:04x}-{:04x}-{:04x}-{node}",
        u32::from_be_bytes(*time_low),
        u16::from_be_bytes(*time_mid),
        u16::from_be_bytes(*version),
        u16::from_be_bytes(*variant),
    ))
}

/// Now on this host's clock, RFC 3339 to the millisecond with the host's
/// offset written out (`2026-11-16T14:03:07.120+01:00`, `+00:00` on a host
/// whose local time is UTC, never `Z`), as stado-wait writes its moments:
/// the moment of the last delivery, which a person reads in `<product>
/// telemetry status`, in their own local time.
pub(crate) fn local_now() -> String {
    czas::Local::now(&czas::Zone::system()).format("%Y-%m-%dT%H:%M:%S%.3f%:z")
}

/// Now, as RFC 3339 in UTC with milliseconds.
pub(crate) fn now() -> String {
    let elapsed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        // fallback: a clock set before 1970 is read as 1970, the earliest moment a record carries
        .unwrap_or_default();
    let seconds = elapsed.as_secs();
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64); /* https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap04.html#tag_04_19 */
    let of_day = seconds % 86_400; /* https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap04.html#tag_04_19 */
    let (hour, minute, second) = (of_day / 3600, (of_day % 3600) / 60, of_day % 60); /* https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap04.html#tag_04_19 */
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}.{:03}Z",
        elapsed.subsec_millis()
    )
}

/// The proleptic Gregorian date of a day count since 1970-01-01, by Howard
/// Hinnant's `civil_from_days`.
pub(super) fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468; /* https://howardhinnant.github.io/date_algorithms.html */
    let era = z.div_euclid(146_097); /* https://howardhinnant.github.io/date_algorithms.html */
    let doe = z.rem_euclid(146_097); /* https://howardhinnant.github.io/date_algorithms.html */
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; /* https://howardhinnant.github.io/date_algorithms.html */
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); /* https://howardhinnant.github.io/date_algorithms.html */
    let mp = (5 * doy + 2) / 153; /* https://howardhinnant.github.io/date_algorithms.html */
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32; /* https://howardhinnant.github.io/date_algorithms.html */
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32; /* https://howardhinnant.github.io/date_algorithms.html */
    let year = yoe + era * 400 + i64::from(month <= 2); /* https://howardhinnant.github.io/date_algorithms.html */
    (year, month, day)
}

/// The collector's name for this operating system: `macos`, `linux`, …,
/// exactly as Rust names it.
pub(crate) fn platform() -> &'static str {
    std::env::consts::OS
}

/// The operating system's own version, read from the file it keeps it in;
/// `None` where it cannot be read.
pub(crate) fn os_version() -> Option<String> {
    match std::env::consts::OS {
        "macos" => {
            // discarded: a version file that cannot be read leaves the version out, as documented; why is no part of a record
            let plist =
                fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist").ok()?;
            let key = plist.find("<key>ProductVersion</key>")?;
            let rest = &plist[key..];
            let (_, after) = rest.split_once("<string>")?;
            let (version, _) = after.split_once("</string>")?;
            Some(format!("macOS {}", version.trim()))
        }
        "linux" => {
            // discarded: a version file that cannot be read leaves the version out, as documented; why is no part of a record
            let release = fs::read_to_string("/etc/os-release").ok()?;
            release.lines().find_map(|line| {
                line.strip_prefix("PRETTY_NAME=")
                    .map(|value| value.trim_matches('"').to_owned())
            })
        }
        _ => None,
    }
}

/// This machine's host name, `None` where the system does not give one.
pub(super) fn host_name() -> Option<String> {
    // fallback: a system that gives no name leaves the field out, as documented
    // discarded: why the system gave no name is no part of a record
    let name = system::host::name().ok()?.trim().to_owned();
    (!name.is_empty()).then_some(name)
}
