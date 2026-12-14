# Keep telemetry's files where the person can read them, or say why one cannot be read or written

## Behaviour
Telemetry keeps its consent, its queue of events and the key of a filed support report as files in one directory: `WISENT_TELEMETRY_HOME`, else under `XDG_STATE_HOME`, else under `HOME` (the home the system answers, for the Swift package). Every command that reads or writes one of them names the file and why it could not when it cannot: no directory is set, a directory stands where a file goes, the operating system refused the read, or the file is not what telemetry wrote. `telemetry export <file>` writes the queue to the file the person names, or says why it could not. The level the person chooses is one of off, errors and usage; the queue is sent to the collector and each event dropped only once the collector accepted it; a support report is filed with a description and its key kept. Written from `rust/src/failures/telemetry.rs` and `catalogue/failures/telemetry.json`.

## Participants
- the person running a product's `telemetry` commands.
- the telemetry directory and the files telemetry keeps in it.
- the operating system, which grants or refuses each read and write.
- the collector: the address the queued events are sent to, which accepts, refuses or fails on each.
- support: the address a support report is filed at, which files it or refuses it.

## Transitions
### directory-placed
From `asked` to `placed` when a telemetry command finds where its files are kept.
- outcome `placed`: the directory named by the first of the three variables set; cause `success`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `home-unset`: none of `WISENT_TELEMETRY_HOME`, `XDG_STATE_HOME` and `HOME` is set; cause `home-unset`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `directory-in-place`: a directory stands where a file goes, so it is not written; cause `file-is-directory`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`

### file-written
From `placed` to `written` when telemetry keeps a file (consent, a queued event, a report's key): written whole beside the file and renamed over it.
- outcome `written`: the file holds the new value whole; a reader sees the old file or the new one, never part of either; cause `success`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `store-unwritable`: the directory or the file could not be written (no room, no permission, a read-only volume), with what the system said; the file is left as it was and no partial write beside it; cause `store-unwritable`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `store-path-blocked`: a file blocks a directory on the way to the store; the refusal names the obstruction and how to move the store elsewhere; cause `store-path-blocked`; test `tests/diagnosis/main.rs::doctor_tries_every_functionality_and_says_what_failed_and_its_fix`
- outcome `file-in-place`: a directory stands where the file goes, so nothing is written; cause `file-is-directory`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `swift-temporary-left`: the Swift package's process dies inside Foundation's atomic write and leaves Foundation's temporary file, which this package does not remove; cause `missing`; test `debt`

### file-read
From `placed` to `read` when a file telemetry kept is read back.
- outcome `read`: the file holds what telemetry wrote; cause `success`; test `tests/telemetry/store.rs::telemetry_status_says_every_file_as_it_finds_it`
- outcome `read-refused`: the operating system refused the read, so the file was never looked at; cause `file-read-refused`; test `tests/telemetry/store.rs::telemetry_status_says_every_file_as_it_finds_it`
- outcome `file-unreadable`: the file is not what telemetry wrote (not JSON, or not the object it keeps there), named with why; cause `file-unreadable`; test `tests/telemetry/store.rs::telemetry_status_says_every_file_as_it_finds_it`
- outcome `event-unreadable`: a queued file is not an event telemetry queued; cause `queued-event-unreadable`; test `tests/telemetry/queued/events.rs::telemetry_show_prints_the_queue_each_event_as_declared`
- outcome `event-read-refused`: the operating system refused the read of a queued event; cause `queued-event-read-refused`; test `tests/telemetry/queued/events.rs::telemetry_show_prints_the_queue_each_event_as_declared`
- outcome `support-key-unreadable`: the file is not the key a filed report kept; cause `support-key-unreadable`; test `tests/telemetry/support.rs::telemetry_support_status_reads_each_report_back_or_names_its_key`
- outcome `support-key-read-refused`: the operating system refused the read of that key; cause `support-key-read-refused`; test `tests/telemetry/support.rs::telemetry_support_status_reads_each_report_back_or_names_its_key`

### export
From `read` to `exported` when `telemetry export <file>` writes the queue to the file the person names.
- outcome `exported`: the queue written as it would be sent; cause `success`; test `tests/telemetry/store.rs::telemetry_export_writes_the_queue_as_it_will_be_sent`
- outcome `unwritable`: the file could not be written, with why; cause `export-unwritable`; test `tests/telemetry/store.rs::telemetry_export_writes_the_queue_as_it_will_be_sent`

### level-set
From `placed` to `consented` when the person sets the telemetry level (`wisent-errors.telemetry.consent`).
- outcome `consented`: the level is kept, and dropping waiting events is asked first; cause `success`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `level-unknown`: the level given is none of off, errors and usage; nothing is kept; cause `wisent-errors.telemetry.consent.level-unknown`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `unconfirmed`: turning telemetry off while events wait, without `--yes`: nothing is kept and nothing dropped; the warning names how many events would be lost and where, that `telemetry export <file>` keeps them and `telemetry flush` sends them first, and that `--yes` goes ahead; cause `wisent-errors.telemetry.consent.queue-dropped`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`

### consent-asked
From `placed` to `consented` when a product asks the person on a terminal what may be sent, while no answer is kept (`rust/src/telemetry/asked/mod.rs::ask`).
- outcome `answered`: the person answers e, u or n; the level is kept and said on stderr; cause `success`; test `debt`
- outcome `unanswered`: any other answer, or the end of input; nothing is recorded and nothing is sent, the person is told so, and the next command that asks asks again; cause `success`; test `debt`
- outcome `not-asked`: stdin or stderr is no terminal, or `DO_NOT_TRACK` is set; nothing is asked and nothing is sent until the level is set with `telemetry on|off` or in an app's settings; cause `success`; test `debt`
- outcome `never-answered`: the person never answers; the command waits on the terminal with no deadline until a line comes or the process is ended; cause `missing`; test `debt`

### delivered
From `read` to `delivered` when the queued events are sent to the collector and each one it accepted is dropped (`wisent-errors.telemetry.deliver`).
- outcome `delivered`: every event the collector accepted is removed from the queue; cause `success`; test `tests/telemetry/delivery/reached.rs::telemetry_delivery_reached_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `collector-invalid`: the collector address is not https://, or http:// on a loopback host; nothing is sent and the queue stays; cause `wisent-errors.telemetry.deliver.collector-invalid`; test `tests/telemetry/delivery/unreached.rs::telemetry_delivery_unreached_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `collector-refused`: the collector refused an event with its HTTP status and answer; the event stays queued; cause `wisent-errors.telemetry.deliver.collector-refused`; test `tests/telemetry/delivery/reached.rs::telemetry_delivery_reached_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `collector-failed`: the collector failed on its own side; the events it did not take stay queued with its failure; cause `wisent-errors.telemetry.deliver.collector-failed`; test `tests/telemetry/delivery/reached.rs::telemetry_delivery_failing_keeps_the_events_with_the_collectors_own_failure`
- outcome `collector-unreachable`: the collector could not be reached; the queue stays with why; cause `wisent-errors.telemetry.deliver.collector-unreachable`; test `tests/telemetry/delivery/unreached.rs::telemetry_delivery_unreached_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `collector-answer-unreadable`: the answer is not the collector's acceptance, quoted on one line; the event stays queued; cause `wisent-errors.telemetry.deliver.collector-answer-unreadable`; test `tests/telemetry/delivery/reached.rs::telemetry_delivery_reached_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `flush-unstarted`: the process that sends the queue in the background could not be started; the queue stays; cause `wisent-errors.telemetry.deliver.flush-unstarted`; test `tests/telemetry/delivery/unreached.rs::telemetry_delivery_unreached_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `collector-silent`: the collector takes the connection and never answers; the send waits with no deadline, listed by `stado waits`, until the collector answers or the process is ended, and the queue stays; a flush the product started in the background (`flush_behind`) is held by no person, so its process stays until something ends it; cause `missing`; test `debt`
- outcome `sent-twice`: two flushes run at once (each command that queues starts one in the background) and both send an event before either removes it, so the collector receives that event twice under one event id; cause `missing`; test `debt`

### report-filed
From `placed` to `filed` when a support report is filed from this installation and the key that reads it back is kept (`wisent-errors.support.report`, `wisent-errors.support.exchange`).
- outcome `filed`: support filed the report and its key is kept beside the other files; cause `success`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `description-empty`: the report has no description; nothing is sent; cause `wisent-errors.support.report.support-description-empty`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `address-invalid`: `WISENT_SUPPORT_URL` is not https://, or http:// on a loopback host; nothing is sent; cause `wisent-errors.support.exchange.support-address-invalid`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `support-refused`: support refused the report with its HTTP status and answer; no key is kept; cause `wisent-errors.support.exchange.support-refused`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `support-unreachable`: support could not be reached; no key is kept; cause `wisent-errors.support.exchange.support-unreachable`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `answer-unreadable`: the answer is not a support service's, quoted on one line; cause `wisent-errors.support.exchange.support-answer-unreadable`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`

## Class questions
### outcome-completeness
Each transition lists its success and every refusal its causes declare. The other failure kinds of rule 4, and why: the transitions over local files wait on nothing, so nothing there expires or is cancelled (every command reads or writes local files and returns); the one wait on a person, `consent-asked`, is answered under human-in-flow; the remote participants are the collector (`delivered`) and support (`report-filed`), whose refusal, failure, silence and unreadable answer are each an outcome above; a request support leaves hanging, or the collector leaves hanging in a `telemetry flush` the person runs, ends when the person interrupts the command, and loses nothing, since an event leaves the queue only once the collector accepted it (`deliver::flush`) and a report's key is kept only once support filed it; a flush the product started in the background (`rust/src/bin/wisent-errors/commands.rs::flush_behind`) has no person to interrupt it, so a collector that never answers leaves that process waiting (`collector-silent`, open debt); a concurrent change is answered by the layout: every event is its own file named by a random id, every write goes to `<file>.<pid>.partial` and is renamed over the file (`rust/src/telemetry/delivery/store.rs::write_whole`), so a reader sees the whole old file or the whole new one, and two processes writing the same file each write their own partial, so the later rename stands whole, and an event another process delivered between the listing and the read reads as no file and is passed over (`store::read_json_as`, `NotFound`); two flushes that both read an event before either removes it both send it, since no flush holds the queue while it sends (`deliver::flush`), so the collector receives it twice (`sent-twice`, open debt). What each outcome leaves behind: a Swift write cut short leaves Foundation's temporary file, which nothing here removes (`swift-temporary-left`, open debt); a background flush waiting on a silent collector, which nothing here ends (`collector-silent`, open debt); the files themselves, which live until the person removes the product's state, an event until it is delivered (`deliver::flush` removes it once the collector accepts it) or the person withdraws consent, which drops the queue only once `--yes` confirms it (`unconfirmed`); a partial write whose process died mid-way, which the next write of the same file or the next listing of the queue removes once its writer is no longer running (`store::remove_orphaned_partial`, asked of the system by kill(2) with no signal), with no sweep waiting for it; a refused export, which leaves no file where the person named one, its partial removed when the rename fails.

### human-in-flow
One transition waits on a person: `consent-asked`. Channel: the terminal the product's command runs in: the question is written on its standard error and the answer read from its standard input (`rust/src/telemetry/asked/mod.rs::ask`), and only when both are terminals, no answer is kept and `DO_NOT_TRACK` is unset, so a script or an agent is never prompted (`not-asked`). What is asked: what may be sent, errors only, errors and usage, or nothing, with what is never sent and how to change it later (`<product> telemetry on|off`). What ends the wait: a line on standard input, or the end of input. Expiry: none; a person who never answers leaves the command waiting until the process is ended (`never-answered`, open debt), and nothing is sent meanwhile. Refusal, including a person who will not answer because they are fed up: `n` records off, and any other answer or none records nothing and sends nothing, said on stderr (`unanswered`); the next command that asks asks again, since no answer is kept. An unreachable person: no terminal means no question, and nothing is sent until the level is set with `telemetry on|off` or in an app's settings (`not-asked`). Where it is logged: the answer is `consent.json`, read back by `telemetry status`; the line said on stderr names the level kept or that nothing was recorded. Every other transition waits on no person: the person runs a command and reads its answer; a refusal names the file and the repair, and the person runs the command again when he chooses.

### every-variant
The variants are the libraries that keep telemetry files and the platforms each is built for. The Rust library (`pakiety.json`) is built on macOS, Linux and Windows; its directory is `WISENT_TELEMETRY_HOME`, else `$XDG_STATE_HOME/<product>/telemetry`, else `$HOME/.local/state/<product>/telemetry` (`rust/src/telemetry/delivery/store.rs::directory`); Windows sets no `HOME` of its own, so there, without `WISENT_TELEMETRY_HOME`, a command is refused as `home-unset` naming the three variables and the person names the directory once. The Swift package (`Package.swift`: macOS and iOS) takes the same two variables, else the home `NSHomeDirectory()` answers, which on iOS is the app's own container, so it is never refused as `home-unset` (`swift/Sources/WisentErrors/Telemetry.swift::directory`); it writes through Foundation's atomic write (`swift/Sources/WisentErrors/Telemetry/Files.swift`), whose temporary file is Foundation's, not the `<pid>` partial above. The JavaScript library keeps no telemetry files. Every product that carries `wisent-errors` telemetry keeps its files this way; none is named in the code.

### identity-model
A file is its path in the telemetry directory; a queued event is its file there, named by its random event id (`rust/src/telemetry/queued/mod.rs`); the installation is the anonymous id telemetry makes on first use and keeps in `installation.json` beside them (`rust/src/telemetry/mod.rs::installation`). No account or login is involved.

### impossibility-after-attempt
not applicable: nothing here is said to be impossible; a refused read or write changes nothing, so running the command again once the cause is repaired is the whole recovery.

### user-alternative-path
The person may read, copy or remove any file by hand instead of through a command: `telemetry status` says every file telemetry keeps and where, as it finds it, and `telemetry show` prints the queue as it would be sent; `telemetry export <file>` hands the queue over for a machine with no network (the `export` transition); `telemetry off` withdraws consent and drops the queue (`rust/src/bin/wisent-errors/commands.rs`). Moving the files elsewhere is naming `WISENT_TELEMETRY_HOME` (`directory-placed`).

### observability
Every refusal is printed on standard error as its sentence naming the file, its fix, and its cause's code with the page that explains it, the operating system's own words quoted where it gave any, and the command exits with the code the catalogue declares (`rust/src/bin/wisent-errors/say.rs::refuse_failure`); a product that calls the library receives the same `Failure` and says it in its own place. Nothing else is logged: nothing runs after the command returns.

## Decisions
- `D1` [taken-by-session 2026-12-01] The Rust library keeps telemetry's files in `WISENT_TELEMETRY_HOME`, else under `XDG_STATE_HOME`, else under `HOME`. Why: the XDG Base Directory specification places state there, and a person who moves it names the place once.
- `D2` [taken-by-session 2026-12-01] A telemetry file that cannot be read or written is named with the reason the operating system or its content gives. Why: the person repairs or removes that one file, where a bare failure leaves them to guess which.
- `D3` [taken-by-session 2026-12-01] A partial write names its writer's process, and one whose writer is gone is removed by the next write of that file or listing of the queue. Why: a process that dies between writing and renaming leaves a file nothing else removes, and only its writer's liveness tells a dead one from a write in progress.
- `D4` [taken-by-session 2026-12-01] The Swift package, with neither variable set, keeps the files under the home `NSHomeDirectory()` answers. Why: an iOS app has no `HOME` of its own to read, and its container is the one place it may write.
- `D5` [taken-by-session 2026-12-01] Where none of the three variables is set, as on Windows, which sets no `HOME`, the Rust library refuses as `home-unset` rather than choose a directory itself. Why: a directory it guessed is one the person never named and would not know to look in, while the refusal names the variables, and naming one is the whole repair.
- `D6` [taken-by-session 2026-12-07] Turning telemetry off while events wait does nothing until `--yes` confirms it, and the warning names `telemetry export <file>` and `telemetry flush` first. Why: dropping the queue cannot be taken back, and the events record failures the maintainers have not yet seen.
- `D7` [taken-by-session 2026-12-07] The level is asked only on a terminal, only while no answer is kept, and an answer that is none of the choices records nothing. Why: a script or an agent must never be prompted, and an answer the person did not give must never be recorded for them.
