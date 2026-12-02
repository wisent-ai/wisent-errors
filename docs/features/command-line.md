# Read a command line and its inputs, or say which word or input it cannot read

## Behaviour
`wisent-errors` reads its command line before it does anything: a command, its operands, its options and their values, and the product file `--product` names when the command speaks for a product. A word it cannot read refuses the command with the cause that names it, the word quoted, and nothing is done. A diagnosis input, a warnings declaration and a doctor run are refused the same way when what they read is not in the form they take, and a functionality probe that fails without saying what failed or what fixes it is refused rather than passed on. Written from `rust/src/failures/command.rs` and `rust/src/failures/cli_output.rs`.

## Participants
- the person or program that runs `wisent-errors`: names the command, its operands and options.
- the product file `--product` names: says which product the command speaks for.
- the functionality probes `doctor` runs.
- support: answers the state of each report this installation filed, which `doctor`'s status probe reads back; the collector and support addresses are only named, never written to.
- standard output: where the command's answer is printed, and which the reader may close before it is whole.

## Transitions
### command-read
From `invoked` to `running` when every word of the command line reads.
- outcome `running`: the command runs with what it read; cause `success`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `no-command`: only options, or nothing, were given; cause `command-absent`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `unknown-command`: the first word names no command; cause `command-unknown`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `operand-missing`: fewer operands than the command takes; cause `operand-missing`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `operand-extra`: more operands than the command reads, the first extra one quoted; cause `operand-extra`; test `tests/telemetry/store.rs::telemetry_store_says_every_file_and_exports_the_queue_as_sent`
- outcome `option-unknown`: an option the command does not take, quoted; cause `option-unknown`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `option-value-missing`: an option that takes a value is the last word; cause `option-value-missing`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `number-invalid`: a value that must be a whole number is not one, quoted; cause `number-invalid`; test `tests/telemetry/queued/signals.rs::telemetry_queued_signals_queues_failures_usage_and_help_counting_repeats`
- outcome `code-unknown`: a code that is not one of the fleet's vocabulary, quoted; cause `code-unknown`; test `tests/telemetry/queued/signals.rs::telemetry_queued_signals_queues_failures_usage_and_help_counting_repeats`
- outcome `product-unnamed`: a command that speaks for a product was given no `--product`; cause `product-unnamed`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `product-field-invalid`: a field of the product file is not in the form it takes; cause `product-field-invalid`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`

### input-read
From `running` to `read` when the document a command reads is in the form it takes.
- outcome `read`: the command goes on with the document; cause `success`; test `tests/diagnosis/main.rs::diagnosis_doctor_tries_every_functionality_and_holds_findings_to_the_errors_list`
- outcome `shape-invalid`: a place in the document is not what the command takes there; cause `input-shape-invalid`; test `tests/diagnosis/main.rs::diagnosis_doctor_tries_every_functionality_and_holds_findings_to_the_errors_list`
- outcome `warnings-invalid`: the warnings declarations hold problems, each named; cause `warnings-invalid`; test `tests/warnings/declaration.rs::warnings_declaration_lists_prints_and_checks_each_warning`
- outcome `input-absent`: no file at the path named; cause `input-absent`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-not-permitted`: the system refuses this process the file; cause `input-not-permitted`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-is-directory`: a directory stands at the path named; cause `input-is-directory`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-read-interrupted`: the device under the file went away part way through the read; cause `input-read-interrupted`; test `debt`
- outcome `input-not-json`: the file is not JSON, the place it stops being JSON named; cause `input-not-json`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-truncated`: the JSON ends before it is whole; cause `input-truncated`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-wrong-shape`: the JSON is not the object the command reads; cause `input-wrong-shape`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`

### doctor
From `read` to `diagnosed` when `doctor` tries every functionality once.
- outcome `diagnosed`: every functionality tried and its findings held to the errors list; cause `success`; test `tests/diagnosis/main.rs::diagnosis_doctor_tries_every_functionality_and_holds_findings_to_the_errors_list`
- outcome `incomplete`: problems kept the doctor from trying a functionality, each named; cause `doctor-incomplete`; test `tests/diagnosis/main.rs::diagnosis_doctor_tries_every_functionality_and_holds_findings_to_the_errors_list`
- outcome `probe-unexplained`: a probe failed with an envelope missing what failed or what fixes it; cause `probe-failure-unexplained`; test `tests/diagnosis/main.rs::a_probe_failing_without_saying_why_is_refused`
- outcome `report-refused`: support refused to say a filed report's state; the status probe still answers, counting the reports read back, and keeps the report with what support said; cause `support-refused`; test `tests/telemetry/support.rs::telemetry_support_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `support-unreached`: support did not answer for a filed report; the status probe keeps the report as unread with what stopped the request; cause `support-unreachable`; test `tests/telemetry/support.rs::telemetry_support_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `report-answer-unreadable`: support answered what is not a report's state; the status probe keeps the report as unread, quoting the answer; cause `support-answer-unreadable`; test `tests/telemetry/support.rs::telemetry_support_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `report-address-invalid`: the address a report was filed at is not one support answers on; the status probe keeps the report as unread naming the address; cause `support-address-invalid`; test `tests/telemetry/support.rs::telemetry_support_refuses_what_it_cannot_do_and_does_the_rest`

### answer-printed
From `diagnosed` (or any command's result) to `answered` when the answer is written whole to standard output.
- outcome `answered`: the answer is printed and the command exits with its status; cause `success`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`
- outcome `document-unrepresentable`: the answer holds a value JSON cannot carry; cause `document-unrepresentable`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`
- outcome `output-closed`: the reader closed standard output before the answer was whole; cause `output-closed`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`
- outcome `output-unwritable`: the system refused the write to standard output; cause `output-unwritable`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`

## Class questions
### outcome-completeness
Each transition lists its success and every refusal its causes declare. The other failure kinds of rule 4, and why: reading a command line and its local inputs waits on nothing, so nothing there expires or is cancelled. The one remote participant is support, which `doctor`'s status probe asks for each filed report's state (`rust/src/telemetry/support.rs::reports`): its refusal, its silence and an answer that cannot be read are the four `doctor` outcomes above, each kept beside the report rather than ending the doctor; the request has no deadline of its own and ends when support answers, refuses or closes the connection, or when the person interrupts the command, which leaves nothing behind since the request only reads. A concurrent change cannot reach a command line; an input file another process changes while it is read is read whole as it was, or refused as `input-truncated`, `input-not-json` or `input-shape-invalid` when the read caught it part way. Nothing is left to act on while its need remains: a refused command did nothing, and the person runs it again repaired. What each outcome leaves behind: a refused command leaves nothing, since nothing ran; `doctor` writes one probe file, `doctor-probe.json`, into the telemetry directory and removes it at once (`rust/src/telemetry/asked/mod.rs::check_writable`); a doctor that dies between the two leaves that file, which the next doctor writes over and removes, and its partial write is removed as the telemetry store says (`docs/features/telemetry-store.md`).

### human-in-flow
not applicable: nothing waits on a person. The person or program that ran the command reads the refusal and runs it again with the word or input repaired.

### every-variant
The variants are the commands `wisent-errors` declares (one `Spec` each in `rust/src/bin/wisent-errors/arguments.rs`) and the kinds of word a command line holds: a command, an operand, an option, an option's value, a number, a code and the product file. Each kind is read by one reader for every command, and each listed outcome names the cause it refuses with, so no command reads a kind of word another way. The program is no released binary: each product that carries this library builds it, on macOS, Linux or Windows (`.wisent-release.json` says it releases none), and reads its command line the same on each. On every one a word that is not UTF-8 is read with its stray bytes replaced (`rust/src/bin/wisent-errors/main.rs::main`), so such a word is quoted in the refusal as read, and a path holding one names another path and is refused as `input-absent` naming it. Not covered here: the Swift package's own program, `wisent-errors-swift`, reads its command line with its own reader and declares its own causes (`wisent_errors.swift_cli.arguments` and `wisent_errors.swift_cli.input` in `catalogue/failures/swift-cli.json`, `swift/Sources/wisent-errors-swift/main.swift`, `docs/guides/swift-reporter.md`); no feature contract states its command line yet.

### identity-model
A refusal is identified by its cause's code; the word or input it names is quoted as given. The product a command speaks for is the one its `--product` file names, read once per command (`rust/src/bin/wisent-errors/actions/product.rs::read`); no account or login is involved.

### impossibility-after-attempt
not applicable: nothing here is said to be impossible; a refused command did nothing, so running it again repaired is the whole recovery.

### user-alternative-path
The person chooses the answer's form: JSON by default for a program to read, or `--text` for one `path: value` line per field; `doctor` the other way round, a report for a person by default and `--json` for a program (`rust/src/bin/wisent-errors/actions/doctor.rs::run`; the `answer-printed` transition, `rust/src/bin/wisent-errors/say.rs::print`). A refusal of an operand or an option carries the command's usage line, and `wisent-errors --product <file> telemetry help <command>` says what a command does (its `Spec` in `rust/src/bin/wisent-errors/arguments.rs`).

### observability
A command that succeeds prints its answer on standard output (`answer-printed`). Every refusal prints its sentence, its fix and its cause's code on standard error, with the page that explains the cause, and exits with the code the catalogue declares (`rust/src/bin/wisent-errors/say.rs::refuse`). Nothing else is logged: nothing runs after the command returns.

## Decisions
- `D1` [taken-by-session 2026-12-01] A word the command line cannot read refuses the whole command, and nothing is done. Why: a command run on part of what was typed acts on what the person did not ask.
- `D2` [taken-by-session 2026-12-01] A refusal quotes the word or input as it was given, beside the cause's code. Why: the person repairs what they wrote, and a program reads the code.
- `D3` [taken-by-session 2026-12-01] A word of the command line that is not UTF-8 is read with its stray bytes replaced, never refused on its own. Why: every operand this program reads is text, and the refusal of what the word then names quotes it as read, so the person sees which word to repair.
- `D4` [taken-by-session 2026-12-01] `doctor` answers with a report for a person by default and with JSON only when asked with `--json`, where every other command answers JSON unless asked with `--text`. Why: a person runs `doctor` to read what fails and its fix, while the other commands are read by programs first.
- `D5` [taken-by-session 2026-12-01] A filed report support cannot answer for is kept in the status probe as unread, with what stopped the request, and does not fail the doctor. Why: support being down says nothing about whether this installation works, and the person still learns which report could not be read and why.
