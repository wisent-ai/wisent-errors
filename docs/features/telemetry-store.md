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

### file-read
From `placed` to `read` when a file telemetry kept is read back.
- outcome `read`: the file holds what telemetry wrote; cause `success`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`
- outcome `read-refused`: the operating system refused the read, so the file was never looked at; cause `file-read-refused`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`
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
Each transition lists its success and every refusal its causes declare.

### human-in-flow
The person reads the refusal, repairs the variable, the path or the file it names, and runs the command again; nothing waits on anyone.

### every-variant
Every product that carries `wisent-errors` telemetry keeps its files this way.

### identity-model
A file is its path in the telemetry directory; a queued event is its file there.

### impossibility-after-attempt
A refused read or write changed nothing, so running the command again once the cause is repaired is the whole recovery.

### user-alternative-path
`telemetry show` says every file telemetry keeps, so the person can read or remove one by hand.

### observability
Every refusal names the file, the cause's code and the operating system's own words where it gave any.

## Decisions
- `D1` [taken-by-session 2026-12-01] Telemetry's files live in `WISENT_TELEMETRY_HOME`, else under `XDG_STATE_HOME`, else under `HOME`. Why: the XDG Base Directory specification places state there, and a person who moves it names the place once.
- `D2` [taken-by-session 2026-12-01] A telemetry file that cannot be read or written is named with the reason the operating system or its content gives. Why: the person repairs or removes that one file, where a bare failure leaves them to guess which.
