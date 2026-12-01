//! A case the telemetry tests run: its own home, state and product file, the
//! variables it sets or withholds, and what each run of the program said.

use super::*;

/// What one run of the command did.
pub struct Ran {
    pub status: i32,
    pub stdout: String,
    pub stderr: String,
}

/// The words each line the authority's wait writes on stderr begins with (its
/// documented `line::announced`): the send to the collector or to support
/// is a wait, and these lines are the wait's, not the command's.
pub(crate) const WAIT_LINES: &[&str] = &["czekam: ", "koniec czekania: ", "blad czekania: "];

impl Ran {
    /// What the command itself said on stderr, a line each, the lines of
    /// its waits left out.
    pub fn said(&self) -> Vec<String> {
        self.stderr
            .lines()
            .filter(|line| !WAIT_LINES.iter().any(|wait| line.starts_with(wait)))
            .map(str::to_owned)
            .collect()
    }

    /// Standard output, read as the JSON document the command printed.
    pub fn json(&self) -> Value {
        match dane::from_str(&self.stdout) {
            Ok(document) => document,
            Err(error) => panic!("the command printed no JSON ({error}): {}", self.stdout),
        }
    }

    /// The command exited with `status`, printed nothing, and said exactly
    /// `lines` on stderr.
    pub fn refused(&self, status: i32, lines: &[String]) {
        assert_eq!((self.status, self.said()), (status, lines.to_vec()), "stdout: {}", self.stdout);
        assert_eq!(self.stdout, "", "a refused command prints nothing on stdout");
    }

    /// The command exited 0 and said nothing on stderr; its document.
    pub fn succeeded(&self) -> Value {
        assert_eq!((self.status, self.said()), (SUCCESS, Vec::<String>::new()), "stdout: {}", self.stdout);
        self.json()
    }

    /// The command exited with `status` and said exactly `lines` on stderr
    /// after printing its document: a flush prints what it sent, then why it
    /// stopped; a reported failure prints the status, then what telemetry
    /// itself could not do. Its document.
    pub fn ended(&self, status: i32, lines: &[String]) -> Value {
        assert_eq!((self.status, self.said()), (status, lines.to_vec()), "stdout: {}", self.stdout);
        self.json()
    }
}

pub struct Case {
    /// The case's own directory, where the command runs.
    pub root: PathBuf,
    pub home: PathBuf,
    /// `WISENT_TELEMETRY_HOME`: where the product's telemetry is kept.
    pub state: PathBuf,
    /// The file `--product` names.
    pub product: PathBuf,
    name: &'static str,
    set: Vec<(&'static str, OsString)>,
    /// Variables the case gives by default and withholds from now on.
    withheld: Vec<&'static str>,
    notes: Vec<Value>,
}

impl Case {
    /// A case whose product file names `app` as the app id.
    pub fn for_app(name: &'static str, app: &str) -> Self {
        let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
            .join("telemetry")
            .join(format!("{name}-{}", std::process::id()));
        match std::fs::remove_dir_all(&root) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => panic!("{} is there before the case and cannot be removed: {error}", root.display()),
            _ => {}
        }
        let home = root.join("home");
        for directory in [&home, &root.join("tmp")] {
            std::fs::create_dir_all(directory).expect("the case's directories");
        }
        let product = root.join("product.json");
        std::fs::write(&product, json!({ "id": PRODUCT, "app_id": app, "version": VERSION }).to_string()).expect("the product file");
        Self { state: home.join("telemetry"), root, home, product, name, set: Vec::new(), withheld: Vec::new(), notes: Vec::new() }
    }

    pub fn new(name: &'static str) -> Self {
        Self::for_app(name, APP)
    }

    /// Give the command `variable` from now on.
    pub fn set(&mut self, variable: &'static str, value: impl Into<OsString>) {
        self.unset(variable);
        self.withheld.retain(|name| *name != variable);
        self.set.push((variable, value.into()));
    }

    /// Stop giving the command `variable`.
    pub fn unset(&mut self, variable: &'static str) {
        self.set.retain(|(name, _)| *name != variable);
    }

    /// Stop giving the command `variable` even where the case gives it by
    /// default (HOME, XDG_STATE_HOME, WISENT_TELEMETRY_HOME), as a product
    /// started from a bare environment runs.
    pub fn withhold(&mut self, variable: &'static str) {
        self.unset(variable);
        self.withheld.push(variable);
    }

    /// Run `wisent-errors --product <the case's file> <words>`.
    pub fn run(&mut self, words: &[&str]) -> Ran {
        let product = self.product.display().to_string();
        let mut all = vec!["--product", product.as_str()];
        all.extend_from_slice(words);
        self.bare(&all)
    }

    /// Run `wisent-errors <words>`, naming no product.
    pub fn bare(&mut self, words: &[&str]) -> Ran {
        let mut command = Command::new(env!("CARGO_BIN_EXE_wisent-errors"));
        command
            .args(words)
            .current_dir(&self.root)
            .env_clear()
            .env("HOME", &self.home)
            .env("XDG_CONFIG_HOME", self.home.join(".config"))
            .env("XDG_STATE_HOME", self.home.join(".local/state"))
            .env("XDG_CACHE_HOME", self.home.join(".cache"))
            .env("XDG_DATA_HOME", self.home.join(".local/share"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("WISENT_TELEMETRY_HOME", &self.state);
        if let Some(zone) = std::env::var_os("TZ") {
            command.env("TZ", zone);
        }
        for (variable, value) in &self.set {
            command.env(variable, value);
        }
        for variable in &self.withheld {
            command.env_remove(variable);
        }
        let output = command.output().expect("the wisent-errors command starts");
        let ran = Ran {
            status: match output.status.code() {
                Some(status) => status,
                None => panic!("wisent-errors {words:?} ended without a status: {:?}", output.status),
            },
            stdout: String::from_utf8(output.stdout).expect("the command prints UTF-8"),
            stderr: String::from_utf8(output.stderr).expect("the command says UTF-8"),
        };
        self.notes.push(json!({ "words": words, "status": ran.status, "stdout": ran.stdout, "stderr": ran.stderr }));
        ran
    }

    /// The file at `relative` under the telemetry directory, as text.
    pub fn read(&self, relative: &str) -> String {
        let path = self.state.join(relative);
        match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => panic!("{} cannot be read: {error}", path.display()),
        }
    }

    /// The JSON file at `relative` under the telemetry directory.
    pub fn json(&self, relative: &str) -> Value {
        match dane::from_str(&self.read(relative)) {
            Ok(document) => document,
            Err(error) => panic!("{relative} is not JSON: {error}"),
        }
    }

    /// Whether anything is at `relative` under the telemetry directory.
    pub fn holds(&self, relative: &str) -> bool {
        self.state.join(relative).symlink_metadata().is_ok()
    }

    /// Every event file in the queue, read from disk, oldest first: the order
    /// the command sends them in, by `occurredAt` and then by file name.
    pub fn queued(&self) -> Vec<Value> {
        let queue = self.state.join("queue");
        let entries = match std::fs::read_dir(&queue) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
            Err(error) => panic!("{} cannot be listed: {error}", queue.display()),
        };
        let mut events: Vec<(PathBuf, Value)> = entries
            .map(|entry| entry.expect("a queue entry").path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
            .map(|path| {
                let text = std::fs::read_to_string(&path).expect("a queued event");
                (path, dane::from_str(&text).expect("a queued event is JSON"))
            })
            .collect();
        events.sort_by(|left, right| {
            left.1["occurredAt"].as_str().cmp(&right.1["occurredAt"].as_str()).then_with(|| left.0.cmp(&right.0))
        });
        events.into_iter().map(|(_, event)| event).collect()
    }

    /// The events of the queue named `name`, their properties each.
    pub fn signals(&self, name: &str) -> Vec<Value> {
        self.queued()
            .into_iter()
            .filter(|event| event["eventName"] == name)
            .map(|event| event["properties"].clone())
            .collect()
    }

    pub fn note(&mut self, what: &str, value: Value) {
        self.notes.push(json!({ "what": what, "value": value }));
    }
}

impl Drop for Case {
    fn drop(&mut self) {
        record(json!({
            "case": self.name,
            "passed": !std::thread::panicking(),
            "runs": self.notes,
        }));
        // A panic here, while a failed test unwinds, would abort the run.
        if let Err(error) = std::fs::remove_dir_all(&self.root) {
            eprintln!("the case directory {} could not be removed: {error}", self.root.display());
        }
    }
}
