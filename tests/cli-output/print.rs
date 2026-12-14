//! `telemetry show` prints a real queued failure both ways. `errors list`
//! writes its whole catalogue to a pipe without a reader and a full volume.
//! Only a caller of the library can supply a value with non-string map keys:
//! the command line hands `output` already representable JSON documents.
//!
//!   kompilator test --package-dir rust --features cli-output,telemetry,diagnosis --test cli-output-print

#[path = "../support/names.rs"]
mod names;

use std::collections::HashMap;
#[cfg(target_os = "macos")]
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use dane::{json, Value};
use names::library::cli_output::output;
use names::{EXAMPLE_APP, EXAMPLE_PRODUCT, PRINT, TELEMETRY_HOME};

/// EPIPE, a write to a pipe whose reader is gone: 32 in both macOS's
/// `sys/errno.h` and Linux's `asm-generic/errno-base.h`.
const EPIPE: i32 = 32;

/// ENOSPC, no space left on the device: 28 in macOS's `sys/errno.h`.
#[cfg(target_os = "macos")]
const ENOSPC: i32 = 28;

/// The kind and the words the operating system gives for `errno`, asked of
/// the standard library the way `output` hears them.
fn os_words(errno: i32) -> (String, String) {
    let error = std::io::Error::from_raw_os_error(errno);
    (format!("{:?}", error.kind()), error.to_string())
}

struct Case(PathBuf);

impl Case {
    fn new() -> Self {
        let target = Path::new(env!("KOMPILATOR_TARGET_TMPDIR"));
        std::fs::create_dir_all(target).expect("make the test temporary directory");
        let root = target.join(format!("print-{}", std::process::id()));
        std::fs::create_dir(&root).expect("make the case's directory");
        let case = Self(root);
        for name in ["home", "tmp"] {
            std::fs::create_dir(case.0.join(name)).expect("make the case's directories");
        }
        case
    }

    fn command(&self, program: impl AsRef<std::ffi::OsStr>) -> Command {
        let mut command = Command::new(program);
        command.env_clear().current_dir(&self.0)
            .env("HOME", self.0.join("home"))
            .env("TMPDIR", self.0.join("tmp"));
        command
    }

    fn cli(&self) -> Command {
        let mut command = self.command(crate::library_bin!());
        command.env(TELEMETRY_HOME, self.0.join("telemetry"));
        command
    }

    fn printed(&self, words: &[&str]) -> String {
        let ran = self.cli().args(words).output().expect("the CLI starts");
        assert_eq!((ran.status.code(), ran.stderr.as_slice()), (Some(0), &[][..]), "{words:?}: {}", String::from_utf8_lossy(&ran.stderr));
        String::from_utf8(ran.stdout).expect("the CLI prints UTF-8")
    }

    fn write_refused(&self, stdout: Stdio, bytes: usize, errno: i32, cause: &str, why: &str, fix: &str) {
        let ran = self.cli().args(["errors", "list"]).stdout(stdout).output().expect("the CLI starts");
        let (kind, words) = os_words(errno);
        let declared = names::cause_line(PRINT, cause, "cli-output");
        assert_eq!(ran.status.code(), Some(69), "{}", String::from_utf8_lossy(&ran.stderr));
        assert_eq!(
            String::from_utf8(ran.stderr).expect("the refusal is UTF-8"),
            format!("Error: writing {bytes} bytes of the result to standard output: {why}; observed: the write ended with {kind}: {words}\nfix: {fix}\n{declared}\n")
        );
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("removing {}: {error}", self.0.display());
        }
    }
}

fn print_both_ways(case: &Case) {
    let product = json!({ "id": EXAMPLE_PRODUCT, "app_id": EXAMPLE_APP, "version": "1.0.0" });
    std::fs::write(case.0.join("product.json"), product.to_string()).expect("write the product file");
    case.printed(&["--product", "product.json", "telemetry", "level", "errors"]);
    case.printed(&["--product", "product.json", "telemetry", "failure", "example-product.pairs.import", "not_found"]);

    let mut queue = std::fs::read_dir(case.0.join("telemetry/queue")).expect("the queue exists");
    let path = queue.next().expect("one queued failure").expect("the event file").path();
    assert!(queue.next().is_none(), "only one event is queued");
    let bytes = std::fs::read(&path).expect("the queued event");
    let event: Value = dane::from_slice(&bytes).expect("the queued event is JSON");
    let shown = case.printed(&["--product", "product.json", "telemetry", "show"]);
    assert_eq!(shown, format!("{}\n", dane::to_string_pretty(&[&event]).expect("the event as a JSON array")));

    // The queue supplies the installation, session, clock and OS values.
    // Objects become dotted paths, array elements get indexes and empty
    // collections and nulls each get one dash.
    let mut text = String::new();
    for (key, value) in event.as_object().expect("an event object") {
        if key == "properties" {
            text.push_str(concat!(
                "[0].properties.cause_id: -\n",
                "[0].properties.causes: -\n",
                "[0].properties.context: -\n",
                "[0].properties.detail: -\n",
                "[0].properties.error_code: not_found\n",
                "[0].properties.failure_point: example-product.pairs.import\n",
                "[0].properties.impact: -\n",
                "[0].properties.outage: false\n",
                "[0].properties.remedy: -\n",
                "[0].properties.retryable: false\n",
                "[0].properties.service: example-product\n",
                "[0].properties.severity: warning\n",
            ));
        } else {
            text.push_str(&format!("[0].{key}: {}\n", value.as_str().expect("event metadata is text")));
        }
    }
    assert_eq!(case.printed(&["--text", "--product", "product.json", "telemetry", "show"]), text);
    assert_eq!(std::fs::read(path).expect("the event remains"), bytes);
}

#[test]
fn output_prints_the_result_or_says_the_declared_refusal() {
    let case = Case::new();
    print_both_ways(&case);

    // Only the generic Rust API can receive a map keyed by pairs.
    let pairs = HashMap::from([((1u8, 2u8), 3u8)]);
    let shape = std::any::type_name_of_val(&pairs);
    let encoder = dane::to_value(&pairs).expect_err("pairs are not JSON keys");
    let error = output::<_, dane::Error>(&pairs, false).expect_err("a map keyed by pairs has no JSON form");
    assert_eq!(error.to_string(), format!("turning the result of type {shape} into JSON: the result holds a value JSON has no form for, such as a map whose keys are not text; observed: the encoder answered {encoder}; fix: give {shape} keys that serialize as strings, or a Serialize form that writes them as text"));

    // Close the reader before spawning, so even the first write must fail.
    let bytes = case.printed(&["errors", "list"]).len();
    let (reader, writer) = std::io::pipe().expect("create a stdout pipe");
    drop(reader);
    case.write_refused(
        writer.into(), bytes, EPIPE, "output-closed",
        "whatever read standard output closed it before the result was written",
        "keep the reading end open until the command ends, as in `command | jq .` rather than a reader that stops early",
    );

    #[cfg(target_os = "macos")]
    {
        let volume = Volume::attached(&case);
        let redirect = std::fs::File::create(volume.mount.join("printed.txt")).expect("create the redirect");
        volume.filled();
        case.write_refused(
            redirect.into(), bytes, ENOSPC, "output-unwritable",
            "the operating system refused the write for a reason other than a closed reader: a full disk behind a redirect, or a device gone",
            "free space on the disk standard output is redirected to, or redirect it elsewhere, and run the command again",
        );
    }
}

/// A 16 MiB HFS+ disk image of the case's own attached without privileges
/// (only macOS's hdiutil does) and detached when dropped.
#[cfg(target_os = "macos")]
struct Volume<'a> {
    case: &'a Case,
    mount: PathBuf,
}

#[cfg(target_os = "macos")]
fn hdiutil(case: &Case, arguments: &[&std::ffi::OsStr]) {
    let output = case.command("/usr/bin/hdiutil").args(arguments).output().expect("hdiutil starts");
    assert!(output.status.success(), "hdiutil {arguments:?}: {}", String::from_utf8_lossy(&output.stderr));
}

#[cfg(target_os = "macos")]
impl<'a> Volume<'a> {
    fn attached(case: &'a Case) -> Self {
        let (image, mount) = (case.0.join("volume.dmg"), case.0.join("volume"));
        std::fs::create_dir_all(&mount).expect("make the mount point");
        let os = std::ffi::OsStr::new;
        hdiutil(case, &[os("create"), os("-size"), os("16m"), os("-fs"), os("HFS+"), os("-volname"), os("print-case"), image.as_os_str()]);
        hdiutil(case, &[os("attach"), image.as_os_str(), os("-mountpoint"), mount.as_os_str(), os("-nobrowse")]);
        Volume { case, mount }
    }

    /// Every block the volume has left taken by one file, written in
    /// shrinking pieces until even 512 bytes are refused with ENOSPC.
    fn filled(&self) {
        let mut filler = std::fs::File::create(self.mount.join("filler")).expect("create the filler");
        for size in [64 * 1024, 4096, 512] {
            let piece = vec![0u8; size];
            loop {
                match filler.write_all(&piece).and_then(|()| filler.sync_all()) {
                    Ok(()) => {}
                    Err(error) if error.raw_os_error() == Some(ENOSPC) => break,
                    Err(error) => panic!("the filler stopped for another reason: {error}"),
                }
            }
        }
    }
}

// A failed detach is said, not discarded; Drop never panics mid-failure.
#[cfg(target_os = "macos")]
impl Drop for Volume<'_> {
    fn drop(&mut self) {
        match self.case.command("/usr/bin/hdiutil").arg("detach").arg(&self.mount).arg("-force").output() {
            Ok(output) if output.status.success() => {}
            Ok(output) => eprintln!("hdiutil detach {}: {}", self.mount.display(), String::from_utf8_lossy(&output.stderr)),
            Err(error) => eprintln!("hdiutil detach {}: {error}", self.mount.display()),
        }
    }
}
