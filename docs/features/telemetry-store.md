# Keep telemetry's files where the person can read them, or say why one cannot be read or written

## Behaviour
Telemetry keeps its consent, its queue of events and the key of a filed support report as files in one directory: `WISENT_TELEMETRY_HOME`, else under `XDG_STATE_HOME`, else under `HOME`. Every command that reads or writes one of them names the file and why it could not when it cannot: no directory is set, a directory stands where a file goes, the operating system refused the read, or the file is not what telemetry wrote. `telemetry export <file>` writes the queue to the file the person names, or says why it could not. Written from `rust/src/failures/telemetry.rs`.

## Participants
- the person running a product's `telemetry` commands.
- the telemetry directory and the files telemetry keeps in it.
- the operating system, which grants or refuses each read and write.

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
- outcome `file-in-place`: a directory stands where the file goes, so nothing is written; cause `file-is-directory`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`

### file-read
From `placed` to `read` when a file telemetry kept is read back.
- outcome `read`: the file holds what telemetry wrote; cause `success`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`
- outcome `read-refused`: the operating system refused the read, so the file was never looked at; cause `file-read-refused`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`
- outcome `file-unreadable`: the file is not what telemetry wrote (not JSON, or not the object it keeps there), named with why; cause `file-unreadable`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`
- outcome `event-unreadable`: a queued file is not an event telemetry queued; cause `queued-event-unreadable`; test `tests/telemetry/queued/events.rs::telemetry_queued_events_lists_every_event_and_shows_the_queue_as_declared`
- outcome `event-read-refused`: the operating system refused the read of a queued event; cause `queued-event-read-refused`; test `tests/telemetry/queued/events.rs::telemetry_queued_events_lists_every_event_and_shows_the_queue_as_declared`
- outcome `support-key-unreadable`: the file is not the key a filed report kept; cause `support-key-unreadable`; test `tests/telemetry/support.rs::telemetry_support_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `support-key-read-refused`: the operating system refused the read of that key; cause `support-key-read-refused`; test `tests/telemetry/support.rs::telemetry_support_refuses_what_it_cannot_do_and_does_the_rest`

### export
From `read` to `exported` when `telemetry export <file>` writes the queue to the file the person names.
- outcome `exported`: the queue written as it would be sent; cause `success`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`
- outcome `unwritable`: the file could not be written, with why; cause `export-unwritable`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`

## Class questions
### outcome-completeness
Each transition lists its success and every refusal its causes declare. The other failure kinds of rule 4 cannot occur here, and why: nothing waits, so nothing expires or is cancelled (every command reads or writes local files and returns); no participant is remote (delivery, which reaches the collector, is its own feature); a concurrent change is answered by the layout: every event is its own file named by a random id, every write goes to `<file>.<pid>.partial` and is renamed over the file (`rust/src/telemetry/delivery/store.rs::write_whole`), so a reader sees the whole old file or the whole new one, and two processes writing the same file each write their own partial, so the later rename stands whole, and an event another process delivered between the listing and the read reads as no file and is passed over (`store::read_json_as`, `NotFound`). What each outcome leaves behind: the files themselves, which live until the person removes the product's state, an event until it is delivered (`deliver::flush` removes it once the collector accepts it) or the person withdraws consent; a partial write whose process died mid-way, which the next write of the same file or the next listing of the queue removes once its writer is no longer running (`store::remove_orphaned_partial`, asked of the system by kill(2) with no signal), with no sweep waiting for it; a refused export, which leaves no file where the person named one, its partial removed when the rename fails.

### human-in-flow
not applicable: no transition waits on a person. The person runs a command and reads its answer; a refusal names the file and the repair, and the person runs the command again when he chooses.

### every-variant
The variants are the libraries that keep telemetry files and the platforms each is built for: the Rust library (macOS, Linux and Windows, `pakiety.json`) and the Swift package (`Package.swift`, `swift/Sources/WisentErrors/Telemetry/Files.swift`, which writes through Foundation's atomic write, so its partial file is the system's and the Rust partial rule does not apply to it); the JavaScript and Python libraries keep none. In both the directory is `WISENT_TELEMETRY_HOME`, else `$XDG_STATE_HOME/<product>/telemetry`, else `~/.local/state/<product>/telemetry` (`rust/src/telemetry/delivery/store.rs::directory`). Windows sets no `HOME` of its own: there, without `WISENT_TELEMETRY_HOME`, a command is refused as `home-unset` naming the three variables, so the person names the directory once. Every product that carries `wisent-errors` telemetry keeps its files this way; none is named in the code.

### identity-model
A file is its path in the telemetry directory; a queued event is its file there, named by its random event id; the installation is the anonymous id telemetry keeps beside them. No account or login is involved.

### impossibility-after-attempt
not applicable: nothing here is said to be impossible; a refused read or write changes nothing, so running the command again once the cause is repaired is the whole recovery.

### user-alternative-path
`telemetry show` says every file telemetry keeps and where, so the person can read, copy or remove one by hand; `telemetry export <file>` hands the queue over for a machine with no network.

### observability
Every refusal names the file, the cause's code and the operating system's own words where it gave any; the refusal is printed where the command was run and carried in its JSON answer, and nothing else is logged because nothing runs after the command returns.

## Decisions
- `D1` [taken-by-session 2026-12-01] Telemetry's files live in `WISENT_TELEMETRY_HOME`, else under `XDG_STATE_HOME`, else under `HOME`. Why: the XDG Base Directory specification places state there, and a person who moves it names the place once.
- `D2` [taken-by-session 2026-12-01] A telemetry file that cannot be read or written is named with the reason the operating system or its content gives. Why: the person repairs or removes that one file, where a bare failure leaves them to guess which.
- `D3` [taken-by-session 2026-12-01] A partial write names its writer's process, and one whose writer is gone is removed by the next write of that file or listing of the queue. Why: a process that dies between writing and renaming leaves a file nothing else removes, and only its writer's liveness tells a dead one from a write in progress.
