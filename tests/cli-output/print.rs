//! `cli_output::output` is a library entry point, not a `print` subcommand.
//! A caller can give it values that cannot be represented by the CLI's JSON.
//!
//!   kompilator test --package-dir rust --features cli-output --test cli-output-print
//!
//! - Rule 7: one test, the print's whole story step by step: a result
//!   printed both ways, a result JSON cannot hold, a standard output whose
//!   reader closed it, and (on macOS, the one host where a volume can be
//!   filled without privileges) a standard output on a full disk. Every
//!   cause of this operation names this test.
//!
//! What is printed, and a closed or full standard output, can only be met
//! by a process whose standard output is that, so those steps start this
//! test program again as that process: the child runs the one step named,
//! says on standard error when its harness has written its own lines, and
//! calls `output` once the parent closes its standard input; the parent
//! arranges the standard output in between and reads what the child
//! printed and said.

#[path = "../support/names.rs"]
mod names;

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use names::library::cli_output::output;

/// The one test, which its children run again.
const TEST: &str = "output_prints_the_result_or_says_the_declared_refusal";

/// Set in a child: the step it runs as the process whose standard output
/// the parent arranged.
const CHILD: &str = concat!(crate::library_prefix!(), "ERRORS_PRINT_CHILD");

/// What a child prints once its harness has written its own lines.
const READY: &str = "ready to print";

/// What a child prints before the refusal `output` answered.
const REFUSED: &str = "refused: ";

/// What a child prints on standard output before the result, so the
/// parent reads the result apart from the harness's own lines.
const PRINTED: &str = "printed below:\n";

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

    fn child(&self, step: &str, stdin: Stdio, stdout: Stdio) -> Command {
        let mut command = self.command(std::env::current_exe().expect("the test program names itself"));
        command.args([TEST, "--exact", "--nocapture", "--test-threads=1"])
            .env(CHILD, step)
            .stdin(stdin)
            .stdout(stdout)
            .stderr(Stdio::piped());
        command
    }

    // The harness writes its own preamble before the child calls the library.
    fn capture(&self, step: &str, stderr: &str) -> String {
        let printed = self.child(step, Stdio::null(), Stdio::piped()).output().expect("the test program starts again");
        assert_eq!(printed.status.code(), Some(0), "{}", String::from_utf8_lossy(&printed.stderr));
        assert_eq!(String::from_utf8(printed.stderr).expect("UTF-8 stderr"), stderr);
        let stdout = String::from_utf8(printed.stdout).expect("the child prints UTF-8");
        stdout.split_once(PRINTED).expect("the harness preamble ended").1.to_owned()
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("removing {}: {error}", self.0.display());
        }
    }
}

fn unrepresentable() -> HashMap<(u8, u8), u8> {
    HashMap::from([((1, 2), 3)])
}

fn refuse_serialization() -> ! {
    print!("{PRINTED}");
    let error = output::<_, dane::Error>(&unrepresentable(), false).expect_err("a map keyed by pairs has no JSON form");
    eprintln!("{REFUSED}{error}");
    std::process::exit(0);
}

/// In a child: print the result both ways, then end.
fn print_both_ways() -> ! {
    let result = dane::json!({
        "hosts": ["example-host", "example-host-2"],
        "name": "ada",
        "note": null,
        "owner": {"email": "ada@example.com", "teams": {}},
        "port": 8080,
        "ready": true,
        "tags": [],
    });
    print!("{PRINTED}");
    output::<_, dane::Error>(&result, false).expect("the result is printed as JSON");
    output::<_, dane::Error>(&result, true).expect("the result is printed as text");
    std::process::exit(0);
}

/// In a child: say it is ready, wait for the parent to close standard
/// input, then print a result of more than one disk block and say what
/// `output` answered. Ends the child; never returns.
fn print_when_told() -> ! {
    eprintln!("{READY}");
    let mut rest = Vec::new();
    std::io::stdin().read_to_end(&mut rest).expect("standard input is read to its end");
    let result = "x".repeat(8 * 1024);
    match output::<_, dane::Error>(&result, false) {
        Ok(()) => eprintln!("printed"),
        Err(error) => eprintln!("{REFUSED}{error}"),
    }
    std::process::exit(0);
}

/// Wait until `child` says it is ready, do `between`, close its standard
/// input, and return the refusal it said.
fn refusal(mut child: Child, between: impl FnOnce(&mut Child)) -> String {
    let mut said = BufReader::new(child.stderr.take().expect("the child's standard error is piped"));
    let mut line = String::new();
    said.read_line(&mut line).expect("the child's standard error is read");
    assert_eq!(line, format!("{READY}\n"));
    between(&mut child);
    drop(child.stdin.take().expect("the child's standard input is piped"));
    let mut rest = String::new();
    said.read_to_string(&mut rest).expect("the child's standard error is read to its end");
    let status = child.wait().expect("the child ends");
    assert!(status.success(), "the child ran its step: {status:?}: {rest}");
    rest
}

#[test]
fn output_prints_the_result_or_says_the_declared_refusal() {
    match std::env::var(CHILD).as_deref() {
        Ok("printed") => print_both_ways(),
        Ok("invalid") => refuse_serialization(),
        Ok("closed" | "full") => print_when_told(),
        _ => {}
    }

    // A result, printed as pretty JSON and then as one line per field.
    let case = Case::new();
    assert_eq!(
        case.capture("printed", ""),
        concat!(
            "{\n",
            "  \"hosts\": [\n",
            "    \"example-host\",\n",
            "    \"example-host-2\"\n",
            "  ],\n",
            "  \"name\": \"ada\",\n",
            "  \"note\": null,\n",
            "  \"owner\": {\n",
            "    \"email\": \"ada@example.com\",\n",
            "    \"teams\": {}\n",
            "  },\n",
            "  \"port\": 8080,\n",
            "  \"ready\": true,\n",
            "  \"tags\": []\n",
            "}\n",
            "hosts[0]: example-host\n",
            "hosts[1]: example-host-2\n",
            "name: ada\n",
            "note: -\n",
            "owner.email: ada@example.com\n",
            "owner.teams: -\n",
            "port: 8080\n",
            "ready: true\n",
            "tags: -\n",
        )
    );

    // A result JSON has no form for: refused before anything is written.
    let shape = std::any::type_name::<HashMap<(u8, u8), u8>>();
    let encoder = dane::to_value(&unrepresentable()).expect_err("pairs are not JSON keys");
    let stderr = format!("{REFUSED}turning the result of type {shape} into JSON: the result holds a value JSON has no form for, such as a map whose keys are not text; observed: the encoder answered {encoder}; fix: give {shape} keys that serialize as strings, or a Serialize form that writes them as text\n");
    assert_eq!(case.capture("invalid", &stderr), "", "a serialization refusal writes no stdout");

    // The reader of standard output goes away before the result is written.
    let started = case.child("closed", Stdio::piped(), Stdio::piped()).spawn().expect("the test program starts again");
    let said = refusal(started, |child| drop(child.stdout.take()));
    let (kind, words) = os_words(EPIPE);
    assert_eq!(
        said,
        format!("{REFUSED}writing 8195 bytes of the result to standard output: whatever read standard output closed it before the result was written; observed: the write ended with {kind}: {words}; fix: keep the reading end open until the command ends, as in `command | jq .` rather than a reader that stops early\n")
    );

    // Standard output redirected to a file on a volume filled once the
    // child's harness has written its own lines there.
    #[cfg(target_os = "macos")]
    {
        let volume = Volume::attached(&case);
        let redirect = std::fs::File::create(volume.mount.join("printed.txt")).expect("create the redirect");
        let started = case.child("full", Stdio::piped(), Stdio::from(redirect)).spawn().expect("the test program starts again");
        let said = refusal(started, |_| volume.filled());
        let (kind, words) = os_words(ENOSPC);
        assert_eq!(
            said,
            format!("{REFUSED}writing 8195 bytes of the result to standard output: the operating system refused the write for a reason other than a closed reader: a full disk behind a redirect, or a device gone; observed: the write ended with {kind}: {words}; fix: free space on the disk standard output is redirected to, or redirect it elsewhere, and run the command again\n")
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
