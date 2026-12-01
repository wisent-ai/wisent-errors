# Changelog Unreleased (part 4)

Entries of the release being prepared, moved out of `CHANGELOG.md` so that file stays editable.

## Unreleased

### A damaged or unreadable queued event says that removing it loses the event

- A queued event cut short, or one the system would not let the user read,
  was refused with the store's general fixes. Those were "answer again …
  which rewrites it" and "remove it so telemetry writes it again", and
  neither the consent nor telemetry ever writes a queued event again.
- They are now `wisent-errors.telemetry.store.queued-event-unreadable` and
  `queued-event-read-refused`. Their fixes say what helps: let the user
  read the file so the event is sent, or remove it, and the event it held
  is lost.
- The consent, installation and delivery files keep `file-unreadable` and
  `file-read-refused`.
- Rust: `rust/src/telemetry/delivery/store.rs` (`read_queued`) and
  `rust/src/telemetry/queued/mod.rs`. Proved by
  `tests/telemetry/queued/events.rs::telemetry_queued_events_lists_every_event_and_shows_the_queue_as_declared`.
  Swift: `queued()` in `swift/Sources/WisentErrors/Telemetry.swift`. Proved
  by
  `tests/telemetry/swift/DeliveryTests.swift::test_telemetry_show_prints_the_queue_exactly_as_it_will_go`;
  `file-read-refused` on a consent file by
  `tests/telemetry/swift/ConsentAndStoreTests.swift::test_telemetry_status_says_the_installation_as_its_files_hold_it`.

### Support's unreadable answer names the status it came with, and a key file nobody may read says what helps

- A report whose answer held no id or access key was refused with
  `observed: HTTP 201` in both runtimes, whatever status the address
  answered. The refusal now names the status the answer really came with:
  an address that answers 200 with an object that is no filed report
  (httpbin.org's `/post`, which echoes the request) reads `observed: HTTP
  200`.
- A support report's key file the system would not let the user read was
  refused as `file-read-refused`, whose fix (`remove {path} so telemetry
  writes it again`) is false for a key: nothing writes a key again, and
  the file holds the only copy, which reads the report's replies. It is now
  `wisent-errors.telemetry.store.support-key-read-refused`, whose fix is to
  let the user read it, or failing that to remove it and file the report
  again. A consent, queue or delivery file keeps `file-read-refused`.
- Rust: `rust/src/telemetry/support.rs` (`exchange` hands on the status)
  and `rust/src/telemetry/delivery/store.rs` (`read_key` names both key
  causes). Proved by
  `tests/telemetry/support.rs::telemetry_support_refuses_what_it_cannot_do_and_does_the_rest`
  and `::support_report_names_the_status_of_an_answer_that_files_nothing`.
  The Swift side: `swift/Sources/WisentErrors/Support.swift` (`exchange`
  hands on the status) and `Telemetry/Files.swift` (`readObject` takes the
  refused-read cause beside the damaged one). Proved by
  `tests/telemetry/swift/SupportReportTests.swift::test_support_status_reads_the_reports_kept_or_names_a_key_it_cannot`
  and `::test_support_report_quotes_an_answer_that_is_not_supports_on_one_line`.

### `wisent-errors-swift declaration check` reads the listing Stado's `errors list --json` prints now

- Stado 0.23.71 prints its listing as an object, `{commands, operations,
  undeclared}`. The Swift checker read only a bare array and refused it:
  `the top level is not Array<Any>: Expected to decode Array<Any> but found
  a dictionary instead`. It now reads the functionalities under
  `operations` as well as a bare array, as the Rust checker does
  (rust/src/bin/wisent-errors/check.rs). Stado's live listing reads as 671
  functionalities.
- Every shape it still refuses is `wisent_errors.swift_cli.input.input-wrong-shape`.
  The sentence now names both shapes it reads: an object without
  `operations`, an `operations` that is no list, and JSON that is neither
  shape.

### A collector's or support's answer is quoted on one line inside the Swift refusal

- `collector-refused`, `collector-failed`, `collector-answer-unreadable` and
  `support-answer-unreadable` quoted the answer's raw text. An answer ending
  in a line end therefore split the `Error:` line, as Echo's robots.txt did:
  `… {"ok": true}: This address serves only Echo's collectors.` and then
  `; observed: HTTP 404 …` on a line of its own.
- The answer is now said as Rust's `store::one_line` says it: JSON written
  again compactly with its keys sorted, any other text quoted as a JSON
  string with its line ends escaped. Example:
  `"This address serves only Echo's collectors.\n"`. The refusal is three
  lines again, and `delivery.json` keeps it as one sentence.

### A damaged support report key names the fix that keeps a key again

- `support status` refused a key file it could not read as
  `wisent-errors.telemetry.store.file-unreadable`. Its fix said answering the
  telemetry question again rewrites the file, and nothing does.
- It is now `wisent-errors.telemetry.store.support-key-unreadable`, in Swift
  and Rust: `the file is not the key filing a report kept`. The fix is to
  remove that file and file the report again. Filing keeps the new report's
  key, and the replies to the old report cannot be read without the lost key.
- The consent, installation, queue and delivery files keep `file-unreadable`
  and its fix.

### Telemetry names a missing home and a directory in a file's place, and leaves no half-written file

- A product started with none of WISENT_TELEMETRY_HOME, XDG_STATE_HOME and
  HOME was refused as an unwritable directory: `keeping the telemetry
  consent in (none) … fix: make (none) writable by this user`. It is now
  `wisent-errors.telemetry.store.home-unset`, which names the three
  variables telemetry reads and the fix: run with HOME set, or name the
  directory with WISENT_TELEMETRY_HOME.
- A directory standing where telemetry keeps a file (`consent.json`, an
  event, the installation id) was refused as an unwritable directory, and
  its fix told the user to make writable a directory that already was. It
  is now `wisent-errors.telemetry.store.file-is-directory`, naming the path
  and telling the user to move it out of the way.
- A write whose rename failed left `<file>.partial` beside the file; it is
  now removed.
- Found by probing the built `wisent-errors` by hand. Proved by
  `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`.

### A catalogue page names a usage cause by the class its refusal prints, `usage`

- `Operation::markdown` is what `stado errors show --markdown` prints. It
  said a usage cause under its declared code (`Code: config, exit 2`),
  which reads as a misconfigured deployment when the refusal is the
  command line's own. It now prints `Class: usage, exit 2; retrying
  unchanged will not help`, and every other cause's line reads `Class:
  <code>`.
- The class comes from `wisent_errors::Class`, the one source: `Class::of`
  gives `usage` for a usage cause whatever code it carries, otherwise the
  code, with its `as_str`, `retryable`, `severity` and `summary`.
  `wisent_errors::operation::USAGE_SUMMARY` is its usage summary. Stado's
  `primitives::failure::Class` can re-export it and keep only its own line
  format.
- The generated pages docs/errors/*.md (codegen/pages.mjs) print the same
  `Class:` line.
- `wisent-errors errors page` prints the command's own catalogue as
  `Operation::markdown` renders it. `tests/errors/page.rs` compares the
  whole page with one rendered from catalogue/failures on disk. That
  catalogue holds usage causes declared `refused` and `not_found`. The new
  gate is `rust-errors-page`.

### A product's CI holds its doctor and its warnings to the rules through `wisent-errors doctor check` and `warnings check`

- `wisent-errors doctor check <errors-list.json> <doctor.json>` holds the
  findings a product's `doctor --json` printed to the functionalities its
  `errors list --json` declares, through `diagnosis::problems`. It refuses
  a functionality with an entry point and no check, one checked twice, and
  a check of one the catalogue does not declare as
  `wisent_errors.command.check.doctor-incomplete`, each problem numbered.
- `wisent-errors warnings check <warnings-list.json>` holds each warning a
  product's `warnings list` printed to the declaration rules: a warning
  declared twice, an empty field, a malformed test path, and an unknown
  hazard (read with `Hazard::parse`). It refuses them as
  `wisent_errors.command.check.warnings-invalid`.
- A file either command cannot read is refused as
  `wisent_errors.cli_output.read_json` refuses it. A document that is not
  what the named command prints is refused as `input-shape-invalid`, naming
  the place and what it holds.
- `wisent-errors errors list` prints the command's own failure catalogue.
- `Operation::warning_problems` is public: the warning lines of
  `Operation::problems` alone, which `warnings check` uses. It replaces the
  crate-private `declaration_problems`.
- These rules lost their in-process Rust tests when the tests moved onto
  the binary. They are tested again through it:
  `tests/diagnosis/main.rs::diagnosis_doctor_tries_every_functionality_and_holds_findings_to_the_errors_list`
  and
  `tests/warnings/declaration.rs::warnings_declaration_lists_prints_and_checks_each_warning`.

### `wisent-errors-swift`, the Swift package's command line, and the Swift tests run it as a process

- `Package.swift` ships an executable, `wisent-errors-swift`
  (`swift/Sources/wisent-errors-swift`), driving the three libraries the way
  an app drives them: `envelope build|read`, `declaration cause|check`,
  `telemetry status|set|failure|show|flush|settings`, `support
  report|status` and `program run <name> [-- <arguments>]`, which runs an
  installed program through `WisentProgram`, hands its output on as it
  comes, stops its whole process group on SIGTERM or SIGINT and kills it on
  a second. Its refusals are printed in the three lines of the package's
  other commands and exit with the cause's status; its own are declared in
  `catalogue/failures/swift-cli.json` (`wisent_errors.swift_cli.arguments`,
  `input`, `envelope_build`, `declaration_cause`, `declaration_check`,
  `settings_window`, `program_run`). docs/guides/swift-reporter.md lists
  every command.
- Every Swift test runs it as a process, from the products directory `swift
  test` builds it into (`tests/swift-cli/CommandCase.swift`), its environment
  cleared and given only `HOME`, `TMPDIR`, `XDG_*` and the product's own
  variables inside a directory of the case's own under `.build`: one test per
  command and its story, the exit status, the whole refusal and the files on
  disk read back after each step. The Swift test targets are one,
  `WisentErrorsTests`, depending on the executable. Admission is checked
  against real files' real signatures (an unsigned script, a copy of
  `/bin/sh`, the fleet's stado under another product's name), the settings
  window is driven through the Accessibility API, and the collector and
  support stay the real ones, named by the same variables. Each Swift
  `tests` pointer in `catalogue/failures/` names the test that now provokes
  its cause; a file read stopped part way and a run whose end cannot be
  followed, which no input provokes, are listed in
  `tests/untested-causes.json`.

### Telemetry and support errors carry their declared refusal whole

- `TelemetryError`'s `unwritable`, `unreadable` and `collectorInvalid` and
  every `SupportError` case carried the refusal as one joined sentence, so a
  command could print it only as that line. Each now carries a
  `DeclaredRefusal` (the functionality, the cause and the values its
  sentences name), whose `description` is the same sentence, `lines` the
  three lines a command prints and `exitCode(failureExit:)` the cause's
  status; `TelemetryError.refusal`, `SupportError.refusal`,
  `Invalid.refusal` and `WisentTelemetry.Delivered.refusal` hand it on. A
  consumer matching `.unwritable(let sentence)` reads `refusal.description`.

### A failure reported under a damaged consent file says so

- `WisentTelemetry.failure` read a consent file telemetry did not write as
  no answer and queued nothing without a word. It still queues nothing, and
  now says the file's own refusal on stderr, naming the file, what it holds
  and how to answer again.

### `wisent-errors`, the crate's command line, and its tests run it as a process

- The Rust crate ships a program, `wisent-errors` (`[[bin]]`, built with
  `cli-output`, `telemetry` and `diagnosis`): the `telemetry status|level|on|
  off|failure|command|help|show|events|export|flush` and `support
  report|status` commands every product CLI carries from the crate, run for
  the product a JSON file named with `--product` describes (`id`, `app_id`,
  `version`, and optionally the `flush` command started in the background
  after a reported failure or command), a `doctor` over those
  functionalities, and `warnings list|page`. A result is printed through
  `cli_output::output`; a refusal is the three lines every command of the
  package says, its cause a declared one, its exit status the cause's.
  docs/command-line.md is its page.
- Its own refusals are declared in `catalogue/failures/command.json`
  (`wisent_errors.command.arguments`: no command, an unknown one, a missing
  or extra operand, an unknown option, an option without its value, a
  number or a code it cannot read; `wisent_errors.command.product`: no
  product file, or a field of it that is not what it should be).
- `tests/telemetry/`, `tests/diagnosis/main.rs` and
  `tests/warnings/declaration.rs` no longer call the library: each runs the
  program with its environment cleared and a home of the case's own under
  `CARGO_TARGET_TMPDIR`, one test per command and its refusals, and reads
  the exit status, the whole refusal and the store on disk back after every
  step. The collector and support they reach stay the real ones, named by
  the same variables. `tests/cli-output/print.rs` is one test of the print's
  whole story. Each Rust `tests` pointer in `catalogue/failures/` names the
  test that now provokes its cause; the diagnosis's
  `probe-failure-unexplained`, which only a product's own probe code meets,
  is listed in `tests/untested-causes.json`.

### An export that cannot be written names the file, not the telemetry directory

- `Telemetry::export` (`telemetry export <file>`) refused a file it could not
  write as `store-unwritable`, saying the telemetry directory could not be
  written and telling the user to make it writable or set
  `WISENT_TELEMETRY_HOME`, neither of which helps. It is now its own cause,
  `wisent-errors.telemetry.export.export-unwritable`: the file, how many
  events, what the system answered and what is where the file would go,
  fixed by naming a file in a directory the user can write; the events stay
  queued. `telemetry::operations()` lists the export.

### A collector's or support's answer quoted in a refusal stays on one line

- A refusal quoting an answer that was not the collector's or support's (a
  `robots.txt`, an HTML error page) carried the answer's line ends into its
  sentence, so a command's three-line refusal broke into many. The answer
  is now quoted on one line: JSON as its compact form, anything else as a
  JSON string.

### Each node command's test tells its whole story as a process with a cleared environment

- Every node command of the package has one test of its whole story: its
  success and each refusal it gives, one step each, started with
  `process.execPath` in a case directory under `target/real-tests/`, with
  the environment cleared to PATH and a HOME, TMPDIR and XDG_* inside the
  case. After every step the test asserts the exit status and the whole of
  stdout and stderr, then reads the case's files back byte for byte and its
  home back empty. The tests are `tests/lint/scan.mjs`,
  `tests/lint/catalogue.mjs`, `tests/lint/input.mjs`, `tests/lint/paths.mjs`,
  `tests/lint/arguments.mjs`, `tests/guard/handrolled.mjs`,
  `tests/warnings/standard.mjs`, `tests/tools/errors.mjs`,
  `tests/tools/parts.mjs`, `tests/tools/census.mjs`,
  `tests/tools/inventory.mjs` and `tests/tools/generate.mjs`.
  `tests/ship/check.mjs` runs `node ci/check.mjs` on a copy of the package
  whose schema names a code the catalogue lacks. Each cause's `js` test
  pointer in `catalogue/failures/` names the test that now provokes it.
- `node codegen/generate.mjs` reads its words through
  `wisent_errors.lint.arguments`, as every other command does. A misspelt
  `--chek` was ignored, so the generator wrote the files it had been asked
  only to compare. Now an option it lacks is refused with `option-unknown`
  and an operand with `operands-miscounted`, each naming
  `node codegen/generate.mjs [--check]`.
- A JSON input whose decoder stopped at an unexpected token now has its
  line and column named. V8 gives no position for such a token, only the
  text around it, so the refusal read "a place the decoder did not name".
  The quoted text's line breaks are written as `\n`, so the refusal keeps to
  its three lines; a catalogue part that is not JSON says its decoder answer
  on one line too.
- A `scan` baseline of the wrong shape names the entry that breaks it: a
  path holding a number instead of its sentences, or a count that is not a
  number.
- A `--sources` path of `catalogue` that does not exist is refused as
  `path-absent`, naming the directory meant to hold it. It used to be
  `path-unreadable`, whose `chmod` cannot fix a typo.
- `codegen/parts.mjs` points the loader's causes a part on disk can provoke
  at `tests/tools/parts.mjs::errors_reads_every_part_or_refuses_the_one_it_cannot`.
