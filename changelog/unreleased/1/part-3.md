# Changelog Unreleased (part 3)

Entries of the release being prepared, moved out of `CHANGELOG.md` so that file stays editable.

## Unreleased

### The declaration rules are tested through the command a product's CI runs, in node

- `tests/declaration/placeholders.py` is gone: it called the Python
  runtime's template internals in-process, and the gates run no Python.
  `tests/declaration/listing.mjs` takes its story: a product's listing,
  printed through `catalogue`, is run through `node ci/error-standard.mjs
  catalogue` as a process. It covers each placeholder, raw-message and
  test-path probe of catalogue/declaration.json. For each it asserts the
  whole output and exit status, then reads the listing back unchanged and
  the case's HOME and TMPDIR empty.
- `tests/envelope/build.py` is gone too: no gate may run Python. Each
  envelope refusal it provoked in the Python runtime is provoked, with the
  same catalogue sentence, by `tests/envelope/build.mjs`, and the
  failure-point and service ones also by `tests/envelope/build.rs` and
  `wisent-errors-swift envelope build`
  (`tests/envelope/EnvelopeBuildTests.swift`). Its nine `python` pointers
  stay in catalogue/failures/envelope.json, so the Python runtime keeps those
  causes, and are listed in tests/untested-causes.json with that reason. The
  Python runtime's raising code (`failure`, `raise_failure`,
  `failure_or_fallback`) has no test until a gate runs Python;
  `python/wisent_errors/failures.py` is still held to the catalogue by
  `node codegen/generate.mjs --check`.

### The gates are handed the stado, node and collector the Swift cases run

- `.wisent-release.json` declares what every queued gate's run is given:
  Stado's CLI as a test product, `WISENT_PROGRAM_TEST_STADO` and
  `WISENT_PROGRAM_TEST_NODE` naming that stado and the Node.js release Stado
  links into the run's home (`~/.local/bin/stado`, `~/.local/bin/node`), and
  `WISENT_TELEMETRY_TEST_COLLECTOR` and `WISENT_TELEMETRY_TEST_APP_ID` naming
  the public Echo collector and `wisent-telemetry-test`, the app
  echo-deployment's `sources/apps.json` declares for these cases. The
  WisentProgram cases failed every gate with `WISENT_PROGRAM_TEST_NODE is not
  set`. A collector that fails on its side
  (`WISENT_TELEMETRY_TEST_FAILING_COLLECTOR`) and a support service whose agent
  API a gate reaches (`WISENT_SUPPORT_TEST_URL`,
  `WISENT_SUPPORT_TEST_AGENT_TOKEN`) exist nowhere a gate host reaches, so
  `ReachedDeliveryTests`' failing-collector case and `SupportServiceTests`
  still name their variable.

### The manifest's test comment names kompilator

- `rust/Cargo.toml` says the `cli_output`, `telemetry` and `diagnosis` tests
  run in every `kompilator test`.

### The tools journeys keep their temporary files in their own case

- `tests/tools/census.mjs` and `tests/tools/inventory.mjs` run git and the
  tools with `TMPDIR` set to the case's own home under `target/real-tests`,
  as they already set HOME there, so nothing they start writes to the system
  temporary directory.

### A JSON input of the wrong shape is refused in words, not by a Rust type

- `cli_output::read_json`'s `input-wrong-shape` refusal named the Rust type
  the input was decoded into (`alloc::vec::Vec<crate::Record>`), which a
  person running the command cannot act on. It now names the file and the
  line and column where the decoder stopped, and its fix is to give that
  place the value the decoder answered it expected there.
  `ReadJsonError::Parse` no longer carries `expected`.

### Every command's tests compare the whole refusal, and success paths are tested

- The tests of `ci/error-standard.mjs` (`scan`, `catalogue`, `errors`),
  `ci/warning-standard.mjs`, `ci/no-handrolled-envelope.mjs`,
  `ci/find-implementations.mjs`, `codegen/generate.mjs` and
  `tests/inventory.mjs` compare each run's whole stdout and stderr and its
  exit status, with what the operating system, git and the decoder answer
  read by asking them the same way, instead of matching a part of a
  sentence. New cases cover what passes: a clean tree and an allowed
  baseline for `scan`, `--sources` and an entry the inventory lacks for
  `catalogue`, the package's own listing for `errors`, an adopted, a stale
  and a detached checkout for the census, the listed lines of a committed
  revision for the inventory, a written-back file for the generator, and a
  clean tree, a clean file and the package's own source for the guard.
- The guard's test moved to `tests/guard/handrolled.mjs`; the Rust delivery
  tests are split into `tests/telemetry/delivery/reached.rs` and
  `unreached.rs`, and the queue's into `tests/telemetry/queued/`, so no test
  folder holds more than five files. The catalogue's test pointers name the
  new files.
- Delivery, consent and support refusals are compared whole in Rust, the
  collector's and support's own words being the one part read as part; an
  unreachable collector or support is the discard port on loopback.
- Each runtime's envelope tests build a whole envelope, render and chain it,
  and salvage a malformed one, beside the refusals.
- A Python field that is not text was told to pass `String(error.message)`,
  JavaScript's spelling; `field-not-text` now names each runtime's own
  (`{conversion}`: `String(error.message)` in JavaScript, `str(error)` in
  Python).
- A telemetry file the operating system refuses to read (no permission, a
  directory in its place) was refused in Rust as "not what telemetry wrote"
  holding 0 bytes, and thrown in Swift as the bare system error. Both now
  refuse with the declared `wisent-errors.telemetry.store.file-read-refused`,
  naming what is at the path and what the operating system answered.
- A Swift flush read a damaged consent file as unanswered and said nothing;
  it now stops with the file's own refusal, kept in `delivery.json`.
- A census or inventory with no git to start said `PATH ;` for an empty
  PATH; it now says `PATH holds ""`, or `PATH is unset`.
- The generator's refusal of a generated file it may not read names the
  file by its absolute path, so its `chmod u+r` works from any directory;
  the fixes of `generated-unwritable` and `generated-unremovable` name the
  file and its directory by absolute path too (`{target_path}`,
  `{directory_path}`), while what failed keeps the repository-relative name.
- A diagnosis probe failing with an envelope that carried no detail or no
  remedy was printed with filler ("it failed and said nothing more", "no
  remedy is declared"). `diagnosis::diagnose` now refuses it with the
  declared `wisent_errors.cli_output.diagnose.probe-failure-unexplained`,
  naming the functionality, what the envelope lacks, its point and its code;
  `State::Fails` holds a `Failed` whose detail and remedy are always said.
  A consumer matching `State::Fails(failure)` reads `failed.failure()`,
  `failed.detail()` and `failed.remedy()`.
- Echo's collector answers an undeclared app with its declared cause
  `app-undeclared`, so `collector-refused`'s fix names that cause, where it
  named the words "Unknown mobile analytics app" Echo no longer says; the
  Rust test compares the collector's operation, cause, sentence and fix
  whole.
- The package's own failure catalogue may keep parts in subfolders of
  `catalogue/failures/`: `codegen/parts.mjs` reads every `.json` at any depth
  in path order and refuses a subfolder it cannot list with `parts-unlisted`
  naming it. The lint parts moved to `catalogue/failures/lint/commands.json`
  and `lint/layers.json`, so no catalogue folder holds more than five files;
  a generated banner names each part by its path below `catalogue/failures/`.

### `WisentProgram` runs only the program the fleet signed

- `InstalledProgram` ran the program the product's variable named, else the
  first on `PATH`, else `~/.local/bin` or `~/.stado/bin`, checking only that
  the file was executable: any process of the user's account could set the
  variable, or put a stand-in first on the login `PATH`, and be handed the
  product's finance, health or legal data and its serve token (audit
  2026-11-17, audit-rest-01.md row 39). It now looks only in
  `~/.local/bin/<name>` and `~/.stado/bin/<name>`, and both the file found
  and the process the kernel started from it must meet
  `identifier "com.wisent.<name>" and anchor apple generic and certificate
  leaf[subject.OU] = "LNTWB5B9DV"`: the program is spawned suspended
  (`POSIX_SPAWN_START_SUSPENDED`), checked by pid (`SecCodeCopyGuestWithAttributes`,
  `SecCodeCheckValidity`), checked to be still stopped with no user time
  (`proc_pidinfo`, `proc_pid_rusage`: any process of the account may resume
  a suspended child early) and resumed only once admitted, so a file
  replaced after it was found is caught too. A program that is not admitted
  is `Failure.unverified(path:reason:)`; a refused process is killed with
  its group before it runs or reads its input; each admission and refusal
  is recorded to the unified log. The exit is waited for only once the
  program runs: macOS answers a `waitid` for `WEXITED` alone with a
  suspended child's stop (`CLD_STOPPED`).
- This release removes public API, and every consumer pins an exact
  version: `InstalledProgram(name:variable:leading:)` and the `environment:`
  parameter of `candidates` and `executable` are gone. Every app passes
  `name` (and `identifier:`, or `team:` for a program another publisher
  signs) and says `Failure.unverified` in its own words.
- A run no longer hands the program the app's variables that begin with
  the program's own name (`PARA_`, where it keeps state and keys), `XDG_` or
  `DYLD_` (`InstalledProgram.withheld`): any process of the account can set
  them for the app with `launchctl setenv`. `run(…, withholding:)` names
  more (`NODE_`, `OPENSSL_CONF` for a Node.js runtime); what a run needs is
  set with `environment:`.
- `FleetSignature` checks a file or a child process against the fleet's (or a
  named publisher's) requirement, for an app that keeps a server running.
  The requirement names the team, not Developer ID: the fleet CLIs carry an
  Apple Development certificate of the team.
- `FleetSignatureTests` refuses a stand-in where `PATH` or the old variable
  led, a stand-in script and a renamed copy of `/bin/sh` (errSecCSReqFailed)
  where the installer places the program, kills a run of `/bin/sh` as `para`
  before it writes or reads anything, runs an installed `stado` through the
  suspended check, and refuses a running process as not untouched.

### A refused or unreachable support report names the product's own command

- `support-refused` and `support-unreachable` tell the reader to send the
  report again with `{product} support report`, and neither runtime gave
  them the product: Rust's remedy said `{product}` as written and its
  failure carried `wisent_errors.unfilled=product`, and Swift's Report a
  Problem window, `support report` and `support status` showed the
  placeholder. Both runtimes now give each cause the product's id, and the
  support tests of both check the remedy names `<product> support report`
  with nothing left unfilled.

### A stop after the program's group exited keeps the run's outcome

- `InstalledProgram`'s stop signals the program's process group with
  `killpg`. A stop that came after every member exited, but before the run
  reaped the program, met `killpg` failing, since macOS skips a zombie and
  answers ESRCH (EPERM in POSIX mode) when it signalled no member, and
  ended the run as `unfollowed`, dropping the program's real status and
  output. When `killpg` answers ESRCH or EPERM and the program itself has
  exited, its exit waiting to be reaped, the stop now leaves the run to that
  exit, which ends it with the outcome. While the program still runs (a live
  member this app may not signal answers the same), and on any other
  `killpg` failure, the run ends as `unfollowed` as before.
  `InstalledProgramTests` stops a program that has already exited on
  SIGTERM, with its exit not yet reaped, and checks the run ends signalled
  by SIGTERM.

### A consent file with an unknown level names its own size

- `file-unreadable` for a consent file whose level is not off, errors or
  usage said the file held as many bytes as its object written again, which
  differs from the file whenever it holds other spacing or key order. Both
  runtimes now name the bytes read from the file, and both damaged-consent
  tests write a spaced file with a second key and check the size named is
  the file's.

### An unreadable support answer is named, not read as empty

- Rust's support exchange read a body it could not read as empty text, so
  a connection lost mid-answer was reported as `support-answer-unreadable`
  holding no answer, or a refusal lost its reason. It is now
  `support-unreachable` naming the HTTP status that came and why the body
  could not be read, as the collector's delivery and Swift's exchange
  already report it.

### Telemetry's causes are declared in the catalogue, for Rust and Swift alike

- Telemetry's and support's causes were written by hand twice: as statics in
  `rust/src/telemetry/causes.rs`, past `catalogue/failures/` and the
  generator, and as sentence literals in Swift's `TelemetryError` and
  `SupportError`, which had drifted from Rust's (a damaged consent file
  named no byte count, an invalid collector address named no fix, a
  failed send to the collector a different remedy). They are now
  `catalogue/failures/telemetry.json`, generated into
  `rust/src/failures/telemetry.rs`, `OwnFailuresTelemetry.swift` and
  `docs/errors/telemetry.md`; `causes.rs` is gone, and Swift raises each
  through its generated `OwnFailures` cause, so both say the same sentence.
  `store-unwritable` and `file-unreadable`, which every functionality meets,
  are `wisent-errors.telemetry.store`; the support address and exchange
  causes, which `support report` and `support status` share, are
  `wisent-errors.support.exchange`; each functionality lists them in `uses`,
  and `telemetry::operations()` lists those two as well (seven, no longer
  five). `support status` now declares `store-unwritable`, which it raises
  when its reports directory cannot be listed. `RECORD`, `CONSENT`,
  `DELIVER`, `REPORT` and `STATUS` keep their names in `telemetry`; their
  `docs` and every cause's `doc` point at `docs/errors/telemetry.md`, the
  page that holds the anchors.
- `collector-failed`'s fix names `{product} support report` and an app's
  Help → Report a Problem; Swift's removal of a sent event or of the queue
  is `store-unwritable`, as in Rust. The fixes Swift's windows also show
  name both surfaces: a report's description, a refused or unreachable
  report, and a damaged consent file each name the app's Report a Problem
  window or settings beside the command. Swift's own cases meet an
  unwritable directory, a damaged consent file, an unreachable collector,
  an address that is not the collector and one that is not support
  (`ConsentAndStoreTests.swift`, `DeliveryTests.swift`, `ReachedDeliveryTests.swift`, `SupportReportTests.swift`).
- `codegen/generate.mjs` claimed CI regenerates and fails on a difference;
  no CI runs here. It now says `--check`, run by `node ci/check.mjs` (the
  `checks` gate of `.wisent-release.json`), is what keeps the copies equal.
- The generated files are written by `node codegen/generate.mjs`; the
  `checks` gate's `--check` confirms them. Nothing was built or tested here.

### A telemetry flush says what it waits on, and says when in local time

- `Telemetry::flush` sent each event with a ureq agent nothing reported, so a
  collector that accepted the connection and never answered held the flush
  (ster's detached `telemetry flush`) with no word anywhere. Each send is
  now a stado-wait wait (`telemetry` feature: `stado-wait` 0.2.0 without its
  clients): in the register `stado waits` lists, said on stderr when it
  stands, measured. It ends on evidence (the collector answers, refuses or
  closes, or the process is ended), never after a guessed time
  (`tests/telemetry/delivery.rs::a_collector_that_closes_without_answering_ends_the_flush_and_keeps_the_events`).
  An answer whose body could not be read was taken as an empty body; it is
  now `collector-unreachable` naming the status and the read's error.
- `delivery.json`'s `at`, which `telemetry status` and the Settings window
  show a person, was UTC (`…Z`). It is now this host's local time with its
  offset (`2026-11-16T14:03:07.120+01:00`), in Rust and in Swift
  (`tests/telemetry/delivery.rs::the_last_delivery_says_when_in_local_time_with_its_offset`).
  An event's `occurredAt` and the consent and installation records stay
  UTC: programs read them, people do not.
- `Cargo.lock` locks stado-wait and chrono (`kompilator lock --package-dir .`). Written and read; nothing was built or run.
