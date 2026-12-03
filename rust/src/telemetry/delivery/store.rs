//! Where telemetry keeps its state, and the small facts about this machine an
//! event carries: a random id, the time, the operating system, and what to
//! clean out of text before it leaves.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use dane::Value;

use crate::failures as own;
use crate::{Cause, Failure};

#[path = "store/provenance.rs"]
mod provenance;
pub(super) use provenance::{local_now, now, os_version, platform, random_id};
use provenance::host_name;

/// The directory a product's telemetry lives in: `WISENT_TELEMETRY_HOME`,
/// else `$XDG_STATE_HOME/<product>/telemetry`, else
/// `~/.local/state/<product>/telemetry`; `None` when not even `HOME` is set.
pub(super) fn directory(product: &str) -> Option<PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    if let Some(home) = set("WISENT_TELEMETRY_HOME") {
        return Some(PathBuf::from(home));
    }
    if let Some(state) = set("XDG_STATE_HOME") {
        return Some(PathBuf::from(state).join(product).join("telemetry"));
    }
    set("HOME").map(|home| {
        PathBuf::from(home)
            .join(".local")
            .join("state")
            .join(product)
            .join("telemetry")
    })
}

/// Write `value` to `path` whole: a sibling file renamed over it, so a reader
/// never meets half a file.
pub(super) fn write_json(
    path: &Path,
    what: &str,
    value: &Value,
    service: &str,
) -> Result<(), Failure> {
    // A directory standing where the file goes is said as itself: as an
    // unwritable directory, the refusal told the user to make writable a
    // directory that already was.
    if path.is_dir() {
        return Err(own::TELEMETRY_STORE_FILE_IS_DIRECTORY.failure(
            RECORD_POINT,
            service,
            &[("what", what), ("path", &path.display().to_string())],
        ));
    }
    write_whole(path, value).map_err(|error| {
        own::TELEMETRY_STORE_STORE_UNWRITABLE.failure(
            RECORD_POINT,
            service,
            &[
                ("what", what),
                ("path", &path.display().to_string()),
                ("why", &error.to_string()),
                ("directory", &directory_of(path).display().to_string()),
            ],
        )
    })
}

/// The directory `path` is written in: `.` for a bare file name.
pub(super) fn directory_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// What is at `directory`, for a refusal of a file that could not be
/// written in it.
pub(super) fn directory_state(directory: &Path) -> String {
    let shown = directory.display();
    match fs::metadata(directory) {
        Ok(found) if found.is_dir() => format!("{shown} is a directory"),
        Ok(_) => format!("{shown} is a file, not a directory"),
        Err(error) => format!("{shown} cannot be examined: {error}"),
    }
}

/// [`write_json`]'s write, answering what the system said.
pub(super) fn write_whole(path: &Path, value: &Value) -> std::io::Result<()> {
    let directory = directory_of(path);
    // lifetime: the telemetry state directory, kept with the product's state for as long as the user keeps it.
    fs::create_dir_all(directory)?;
    // A file of a fixed name (consent, a report's key, an export) is written
    // by a new process each time, so its own partials, and no other file of
    // the directory, are cleared by its next write.
    // fallback: a path with no file name has no partials of its own to clear
    let own = path.file_name().map(|name| format!("{}.", name.to_string_lossy())).unwrap_or_default();
    // discarded: a directory that cannot be listed is still written into; its partials wait for a later write
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        if !own.is_empty() && entry.file_name().to_string_lossy().starts_with(&own) {
            remove_orphaned_partial(&entry.path());
        }
    }
    let partial = partial_of(path, std::process::id());
    // lifetime: renamed over `path` below, or removed when the rename fails; one left by a writer that
    // died before either is removed by the next write into, or listing of, its directory
    // ([`remove_orphaned_partial`]); `path` lives until the caller removes it (a delivered queue,
    // consent withdrawn) or the user removes the product's state.
    let mut file = fs::File::create(&partial)?;
    file.write_all(value.to_string().as_bytes())
        .and_then(|()| file.sync_all())?;
    fs::rename(&partial, path).inspect_err(|_| {
        // discarded: the rename's own error is what the caller reports; a
        // partial that cannot be removed either is removed by a later write or listing.
        let _ = fs::remove_file(&partial);
    })
}

/// The sibling `path` is written into by process `pid` before it is renamed
/// over `path`: `<path>.<pid>.partial`, so the writer of one left behind can
/// be told dead or alive.
fn partial_of(path: &Path, pid: u32) -> PathBuf {
    let mut partial = path.as_os_str().to_os_string();
    partial.push(format!(".{pid}.partial"));
    PathBuf::from(partial)
}

/// Remove `path` when it is a partial write ([`partial_of`]) whose writer is
/// no longer running: a write cut short by its process dying is never
/// renamed, and nothing else would remove it. One whose writer still runs is
/// left to it; whether it runs is asked of the system (kill(2) with no
/// signal). Answers whether `path` was such a partial, kept or removed.
pub(super) fn remove_orphaned_partial(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let Some(writer) = name
        .strip_suffix(".partial")
        .and_then(|rest| rest.rsplit_once('.'))
        // discarded: a name whose last part is no process id is no partial this store wrote, so it is left alone
        .and_then(|(_, pid)| pid.parse::<i32>().ok())
    else {
        return false;
    };
    // discarded: a writer the system cannot say is gone is taken as still writing, so its partial is kept
    if let Ok(false) = system::process::exists(writer) {
        // discarded: a partial that cannot be removed now is removed by a later listing
        let _ = fs::remove_file(path);
    }
    true
}

/// The JSON object at `path`, `None` when there is no file, and the refusal
/// naming the file when it holds something else.
pub(super) fn read_json(
    path: &Path,
    what: &str,
    product: &str,
    service: &str,
) -> Result<Option<Value>, Failure> {
    Ok(read_json_sized(path, what, product, service)?.map(|(value, _)| value))
}

/// [`read_json`] with how many bytes the file held, for a refusal of what
/// the object says that names the file's own size.
pub(super) fn read_json_sized(
    path: &Path,
    what: &str,
    product: &str,
    service: &str,
) -> Result<Option<(Value, usize)>, Failure> {
    read_json_as(path, what, product, service, &own::TELEMETRY_STORE_FILE_UNREADABLE, &own::TELEMETRY_STORE_FILE_READ_REFUSED)
}

/// [`read_json`] of a support report's key: a file that holds something
/// else is refused as `support-key-unreadable`, and one the system will not
/// let this user read as `support-key-read-refused`, whose fixes name what
/// keeps a key again, since nothing telemetry does rewrites a key file.
pub(super) fn read_key(path: &Path, product: &str) -> Result<Option<Value>, Failure> {
    Ok(read_json_as(
        path,
        "a support report's key",
        product,
        product,
        &own::TELEMETRY_STORE_SUPPORT_KEY_UNREADABLE,
        &own::TELEMETRY_STORE_SUPPORT_KEY_READ_REFUSED,
    )?
    .map(|(value, _)| value))
}

/// [`read_json`] of a queued event: a file that holds something else is
/// refused as `queued-event-unreadable`, and one the system will not let
/// this user read as `queued-event-read-refused`, whose fixes say that
/// removing it loses the event, since nothing queues an event again.
pub(super) fn read_queued(path: &Path, product: &str) -> Result<Option<Value>, Failure> {
    Ok(read_json_as(
        path,
        "a queued event",
        product,
        product,
        &own::TELEMETRY_STORE_QUEUED_EVENT_UNREADABLE,
        &own::TELEMETRY_STORE_QUEUED_EVENT_READ_REFUSED,
    )?
    .map(|(value, _)| value))
}

/// The JSON object at `path` and its size; a file that holds something else
/// is refused as `damaged`, and one the system will not read as `refused`,
/// the causes whose fixes say what helps for that file.
fn read_json_as(
    path: &Path,
    what: &str,
    product: &str,
    service: &str,
    damaged: &Cause,
    refused: &Cause,
) -> Result<Option<(Value, usize)>, Failure> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(read_refused(refused, path, what, product, service, &error)),
    };
    match dane::from_slice::<Value>(&bytes) {
        Ok(value) if value.is_object() => Ok(Some((value, bytes.len()))),
        Ok(_) => Err(unreadable(damaged, path, what, product, service, "it is not a JSON object", bytes.len())),
        Err(error) => Err(unreadable(damaged, path, what, product, service, &error.to_string(), bytes.len())),
    }
}

/// A file the operating system refused to read, named with what is at its
/// path and what the operating system answered: what it holds is unknown.
fn read_refused(refused: &Cause, path: &Path, what: &str, product: &str, service: &str, error: &std::io::Error) -> Failure {
    let shown = path.display().to_string();
    let state = match fs::metadata(path) {
        Ok(entry) if entry.is_dir() => format!("{shown} is a directory"),
        Ok(entry) => format!("{shown} is a file of {} bytes", entry.len()),
        Err(examined) => format!("{shown} cannot be examined either: {examined}"),
    };
    refused.failure(
        RECORD_POINT,
        service,
        &[("what", what), ("path", &shown), ("state", &state), ("error", &error.to_string()), ("product", product)],
    )
}

fn unreadable(
    damaged: &Cause,
    path: &Path,
    what: &str,
    product: &str,
    service: &str,
    error: &str,
    bytes: usize,
) -> Failure {
    damaged.failure(
        RECORD_POINT,
        service,
        &[
            ("what", what),
            ("path", &path.display().to_string()),
            ("why", error),
            ("bytes", &bytes.to_string()),
            ("product", product),
        ],
    )
}

pub(super) const RECORD_POINT: &str = "wisent-errors.telemetry.record";

/// An answer a refusal quotes, on one line, so the refusal stays one
/// sentence: JSON as its compact form, anything else, such as a page of
/// text, quoted as a JSON string with its line ends escaped.
pub(super) fn one_line(answer: &str) -> String {
    match dane::from_str::<Value>(answer) {
        Ok(document) => document.to_string(),
        // discarded: an answer that is not JSON is quoted as the text it is, which is what the refusal shows.
        Err(_) => Value::String(answer.to_owned()).to_string(),
    }
}

/// What is taken out of every text before it is queued: the user's home
/// directory, and this machine's host name (with and without its domain).
pub(super) struct Cleaner {
    home: Option<String>,
    hosts: Vec<String>,
}

impl Cleaner {
    pub(super) fn of_this_machine() -> Self {
        let home = std::env::var("HOME")
            .ok()
            .map(|home| home.trim_end_matches('/').to_owned())
            .filter(|home| home.len() > 1);
        let mut hosts = Vec::new();
        if let Some(host) = host_name().filter(|host| host != "localhost") {
            if let Some((short, _)) = host.split_once('.') {
                if !short.is_empty() {
                    hosts.push(short.to_owned());
                }
            }
            hosts.insert(0, host);
        }
        Self { home, hosts }
    }

    pub(super) fn clean(&self, text: &str) -> String {
        let mut cleaned = match &self.home {
            Some(home) => text.replace(home.as_str(), "~"),
            None => text.to_owned(),
        };
        for host in &self.hosts {
            cleaned = cleaned.replace(host.as_str(), "<this-host>");
        }
        cleaned
    }
}
