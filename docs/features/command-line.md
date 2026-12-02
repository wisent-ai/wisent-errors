# Read a command line and its inputs, or say which word or input it cannot read

## Behaviour
`wisent-errors` reads its command line before it does anything: a command, its operands, its options and their values, and the product file `--product` names when the command speaks for a product. A word it cannot read refuses the command with the cause that names it, the word quoted, and nothing is done. A diagnosis input, a warnings declaration and a doctor run are refused the same way when what they read is not in the form they take, and a functionality probe that fails without saying what failed or what fixes it is refused rather than passed on. Written from `rust/src/failures/command.rs` and `rust/src/failures/cli_output.rs`.

## Participants
- the person or program that runs `wisent-errors`: names the command, its operands and options.
- the product file `--product` names: says which product the command speaks for.
- the functionality probes `doctor` runs.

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

### doctor
From `read` to `diagnosed` when `doctor` tries every functionality once.
- outcome `diagnosed`: every functionality tried and its findings held to the errors list; cause `success`; test `tests/diagnosis/main.rs::diagnosis_doctor_tries_every_functionality_and_holds_findings_to_the_errors_list`
- outcome `incomplete`: problems kept the doctor from trying a functionality, each named; cause `doctor-incomplete`; test `tests/diagnosis/main.rs::diagnosis_doctor_tries_every_functionality_and_holds_findings_to_the_errors_list`
- outcome `probe-unexplained`: a probe failed with an envelope missing what failed or what fixes it; cause `probe-failure-unexplained`; test `tests/diagnosis/main.rs::a_probe_failing_without_saying_why_is_refused`

## Class questions
### outcome-completeness
Each transition lists its success and every refusal its causes declare. The other failure kinds of rule 4 cannot occur here, and why: reading a command line and its local inputs waits on nothing, so nothing expires or is cancelled; no participant is remote, since `doctor` only reads the collector and support addresses and the reports kept on this machine and sends nothing (`rust/src/bin/wisent-errors/actions/doctor.rs`); a concurrent change cannot reach a command line, and an input file changed while it is read is read as it was or refused as `input-shape-invalid`. What each outcome leaves behind: a refused command leaves nothing, since nothing ran; `doctor` writes one probe file, `doctor-probe.json`, into the telemetry directory and removes it at once (`rust/src/telemetry/asked/mod.rs::check_writable`); a doctor that dies between the two leaves that file, which the next doctor writes over and removes, and its partial write is removed as the telemetry store says (`docs/features/telemetry-store.md`).

### human-in-flow
not applicable: nothing waits on a person. The person or program that ran the command reads the refusal and runs it again with the word or input repaired.

### every-variant
The variants are the commands `wisent-errors` declares (one `Spec` each in `rust/src/bin/wisent-errors/arguments.rs`) and the kinds of word a command line holds: a command, an operand, an option, an option's value, a number, a code and the product file. Each kind is read by one reader for every command, and each listed outcome names the cause it refuses with, so no command reads a kind of word another way.

### identity-model
A refusal is identified by its cause's code; the word or input it names is quoted as given. The product a command speaks for is the one its `--product` file names; no account or login is involved.

### impossibility-after-attempt
not applicable: nothing here is said to be impossible; a refused command did nothing, so running it again repaired is the whole recovery.

### user-alternative-path
A refusal of an operand or an option carries the command's usage line, and `wisent-errors --product <file> telemetry help <command>` says what a command does.

### observability
Every refusal prints its sentence, its fix and its cause's code on standard error, with the page that explains the cause, and exits with the code the catalogue declares (`rust/src/bin/wisent-errors/say.rs::refuse`). Nothing else is logged: nothing runs after the command returns.

## Decisions
- `D1` [taken-by-session 2026-12-01] A word the command line cannot read refuses the whole command, and nothing is done. Why: a command run on part of what was typed acts on what the person did not ask.
- `D2` [taken-by-session 2026-12-01] A refusal quotes the word or input as it was given, beside the cause's code. Why: the person repairs what they wrote, and a program reads the code.
