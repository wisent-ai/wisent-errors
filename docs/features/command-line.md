# Read a command line and its inputs, or say which word or input it cannot read

## Behaviour
`wisent-errors` reads its command line before it does anything: a command, its operands, its options and their values, and the product file `--product` names when the command speaks for a product. A word it cannot read refuses the command with the cause that names it, the word quoted, and nothing is done. A diagnosis input, a warnings declaration and a doctor run are refused the same way when what they read is not in the form they take, and a functionality probe that fails without saying what failed or what fixes it is refused rather than passed on. The same holds for the package's other command lines: the Swift package's program `wisent-errors-swift`, the error-standard commands a consuming repository runs (`ci/error-standard.mjs`: `scan`, `catalogue`, `warnings`, the hand-built-envelope guard) and the package's own tools (the census, `codegen/generate.mjs`, `ci/check.mjs`); and a failure envelope any of them, or a product through the library, builds is refused when its failure point, service, code or detail would make it read like a report while saying nothing. Written from `rust/src/failures/command.rs`, `rust/src/failures/cli_output.rs` and `catalogue/failures/` (`envelope.json`, `swift-cli.json`, `lint/`, `tools.json`).

## Participants
- the person or program that runs `wisent-errors`: names the command, its operands and options.
- the product file `--product` names: says which product the command speaks for.
- the functionality probes `doctor` runs.
- support: answers the state of each report this installation filed, which `doctor`'s status probe reads back; the collector and support addresses are only named, never written to.
- standard output: where the command's answer is printed, and which the reader may close before it is whole.
- the product's code that builds a failure envelope through the library (Rust `Failure::new`, JavaScript `failure`/`raise`, Swift `Failure(failurePoint:code:service:)`).
- the installed program `wisent-errors-swift program run` finds, admits by its code signature and runs.
- the consuming repository's source tree, failure catalogue, baseline and untested-causes list, which the error-standard commands read.

## Transitions
### command-read
From `invoked` to `running` when every word of the command line reads.
- outcome `running`: the command runs with what it read; cause `success`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `no-command`: only options, or nothing, were given; cause `command-absent`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `unknown-command`: the first word names no command; cause `command-unknown`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `operand-missing`: fewer operands than the command takes; cause `operand-missing`; test `tests/telemetry/consent.rs::telemetry_level_keeps_the_answer_and_asks_before_dropping_waiting_events`
- outcome `operand-extra`: more operands than the command reads, the first extra one quoted; cause `operand-extra`; test `tests/telemetry/store.rs::telemetry_status_says_every_file_as_it_finds_it`
- outcome `option-unknown`: an option the command does not take, quoted; cause `option-unknown`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `option-value-missing`: an option that takes a value is the last word; cause `option-value-missing`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `number-invalid`: a value that must be a whole number is not one, quoted; cause `number-invalid`; test `tests/telemetry/queued/signals.rs::telemetry_command_queues_usage_and_counts_a_usage_loop`
- outcome `code-unknown`: a code that is not one of the fleet's vocabulary, quoted; cause `code-unknown`; test `tests/telemetry/queued/signals.rs::telemetry_failure_queues_the_failure_and_counts_a_repeat_in_a_row`
- outcome `product-unnamed`: a command that speaks for a product was given no `--product`; cause `product-unnamed`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`
- outcome `product-field-invalid`: a field of the product file is not in the form it takes; cause `product-field-invalid`; test `tests/telemetry/main.rs::the_command_line_says_which_word_it_cannot_read`

### input-read
From `running` to `read` when the document a command reads is in the form it takes.
- outcome `read`: the command goes on with the document; cause `success`; test `tests/diagnosis/main.rs::doctor_check_holds_the_findings_to_the_errors_list`
- outcome `shape-invalid`: a place in the document is not what the command takes there; cause `input-shape-invalid`; test `tests/diagnosis/main.rs::doctor_check_holds_the_findings_to_the_errors_list`
- outcome `warnings-invalid`: the warnings declarations hold problems, each named; cause `warnings-invalid`; test `tests/warnings/declaration.rs::warnings_check_holds_each_warning_to_the_declaration_rules`
- outcome `input-absent`: no file at the path named; cause `input-absent`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-not-permitted`: the system refuses this process the file; cause `input-not-permitted`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-is-directory`: a directory stands at the path named; cause `input-is-directory`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-read-interrupted`: the device under the file went away part way through the read; cause `input-read-interrupted`; test `debt`
- outcome `input-not-json`: the file is not JSON, the place it stops being JSON named; cause `input-not-json`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-truncated`: the JSON ends before it is whole; cause `input-truncated`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `input-wrong-shape`: the JSON is not the object the command reads; cause `input-wrong-shape`; test `tests/cli-output/read_json.rs::cli_output_read_json_refuses_what_it_cannot_do_and_does_the_rest`

### doctor
From `read` to `diagnosed` when `doctor` tries every functionality once.
- outcome `diagnosed`: every functionality tried and its findings held to the errors list; cause `success`; test `tests/diagnosis/main.rs::doctor_tries_every_functionality_and_says_what_failed_and_its_fix`
- outcome `incomplete`: problems kept the doctor from trying a functionality, each named; cause `doctor-incomplete`; test `tests/diagnosis/main.rs::doctor_check_holds_the_findings_to_the_errors_list`
- outcome `probe-unexplained`: a probe failed with an envelope missing what failed or what fixes it; cause `probe-failure-unexplained`; test `tests/diagnosis/main.rs::a_probe_failing_without_saying_why_is_refused`
- outcome `report-refused`: support refused to say a filed report's state; the status probe still answers, counting the reports read back, and keeps the report with what support said; cause `support-refused`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `support-unreached`: support did not answer for a filed report; the status probe keeps the report as unread with what stopped the request; cause `support-unreachable`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `report-answer-unreadable`: support answered what is not a report's state; the status probe keeps the report as unread, quoting the answer; cause `support-answer-unreadable`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`
- outcome `report-address-invalid`: the address a report was filed at is not one support answers on; the status probe keeps the report as unread naming the address; cause `support-address-invalid`; test `tests/telemetry/support.rs::telemetry_support_report_files_a_report_or_refuses_it_by_its_cause`

### answer-printed
From `diagnosed` (or any command's result) to `answered` when the answer is written whole to standard output.
- outcome `answered`: the answer is printed and the command exits with its status; cause `success`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`
- outcome `document-unrepresentable`: the answer holds a value JSON cannot carry; cause `document-unrepresentable`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`
- outcome `output-closed`: the reader closed standard output before the answer was whole; cause `output-closed`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`
- outcome `output-unwritable`: the system refused the write to standard output; cause `output-unwritable`; test `tests/cli-output/print.rs::output_prints_the_result_or_says_the_declared_refusal`

### envelope-built
From `asked` to `built` when a failure envelope is built strictly from its failure point, code, service and detail (`wisent_errors.envelope.build`), in any runtime or through `wisent-errors-swift envelope build`.
- outcome `built`: the envelope is built and printed, or written to `--out`; cause `success`; test `tests/envelope/build.rs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `point-absent`: the failure point is empty once trimmed; cause `wisent_errors.envelope.build.failure-point-absent`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `point-segment-empty`: two dots stand together, or a dot opens or ends the point; cause `wisent_errors.envelope.build.failure-point-segment-empty`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `point-segment-start`: a segment starts with no lowercase letter; cause `wisent_errors.envelope.build.failure-point-segment-start`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `point-character`: a segment holds a character that is no lowercase letter, digit, `-` or `_`; cause `wisent_errors.envelope.build.failure-point-character`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `point-separator`: a segment ends with a separator or holds two together; cause `wisent_errors.envelope.build.failure-point-separator`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `service-absent`: the service is empty once trimmed; cause `wisent_errors.envelope.build.service-absent`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `field-not-text`: a field the envelope carries as text was given as another kind of value; cause `wisent_errors.envelope.build.field-not-text`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `code-off-catalogue`: the code is none of the catalogue's; cause `wisent_errors.envelope.build.code-off-catalogue`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `detail-blank`: a detail was given that holds only whitespace; cause `wisent_errors.envelope.build.detail-blank`; test `tests/envelope/build.mjs::envelope_build_refuses_what_it_cannot_do_and_does_the_rest`
- outcome `envelope-unwritten`: `wisent-errors-swift envelope build --out` could not write the file, so the envelope is only printed; cause `wisent_errors.swift_cli.envelope_build.envelope-unwritten`; test `tests/envelope/EnvelopeBuildTests.swift::test_envelope_build_prints_the_envelope_or_refuses_naming_what_breaks_it`

### swift-command-read
From `invoked` to `running` when every word of a `wisent-errors-swift` command line reads and the JSON document it was named decodes (`wisent_errors.swift_cli.arguments`, `wisent_errors.swift_cli.input`).
- outcome `running`: the command runs with what it read; cause `success`; test `tests/envelope/EnvelopeBuildTests.swift::test_envelope_build_prints_the_envelope_or_refuses_naming_what_breaks_it`
- outcome `command-absent`: no command was named; cause `wisent_errors.swift_cli.arguments.command-absent`; test `tests/envelope/EnvelopeBuildTests.swift::test_envelope_build_prints_the_envelope_or_refuses_naming_what_breaks_it`
- outcome `command-unknown`: the first word names no command; cause `wisent_errors.swift_cli.arguments.command-unknown`; test `tests/envelope/EnvelopeBuildTests.swift::test_envelope_build_prints_the_envelope_or_refuses_naming_what_breaks_it`
- outcome `option-unknown`: an option the command does not take, quoted; cause `wisent_errors.swift_cli.arguments.option-unknown`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `option-value-absent`: an option that takes a value is the last argument; cause `wisent_errors.swift_cli.arguments.option-value-absent`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `option-repeated`: an option that takes one value was given more than once; cause `wisent_errors.swift_cli.arguments.option-repeated`; test `tests/declaration/DeclarationRuleTests.swift::test_declaration_cause_holds_one_cause_to_every_declaration_rule`
- outcome `option-required`: an option the command needs was not given; cause `wisent_errors.swift_cli.arguments.option-required`; test `tests/envelope/EnvelopeBuildTests.swift::test_envelope_build_prints_the_envelope_or_refuses_naming_what_breaks_it`
- outcome `operands-wrong`: more or fewer operands than the command takes; cause `wisent_errors.swift_cli.arguments.operands-wrong`; test `tests/explained/ExplainedTests.swift::test_envelope_read_says_the_envelope_or_why_the_file_is_not_one`
- outcome `value-unknown`: an option's value is none of the ones it takes; cause `wisent_errors.swift_cli.arguments.value-unknown`; test `tests/envelope/EnvelopeBuildTests.swift::test_envelope_build_prints_the_envelope_or_refuses_naming_what_breaks_it`
- outcome `value-malformed`: an option's value is not in the form it takes (a team id that is not ten uppercase letters and digits); cause `wisent_errors.swift_cli.arguments.value-malformed`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `input-absent`: no file is at the path named; cause `wisent_errors.swift_cli.input.input-absent`; test `tests/explained/ExplainedTests.swift::test_envelope_read_says_the_envelope_or_why_the_file_is_not_one`
- outcome `input-is-directory`: a directory stands at the path named; cause `wisent_errors.swift_cli.input.input-is-directory`; test `tests/explained/ExplainedTests.swift::test_envelope_read_says_the_envelope_or_why_the_file_is_not_one`
- outcome `input-not-permitted`: the system refuses this process the read; cause `wisent_errors.swift_cli.input.input-not-permitted`; test `tests/explained/ExplainedTests.swift::test_envelope_read_says_the_envelope_or_why_the_file_is_not_one`
- outcome `input-read-failed`: the read stopped before the file's bytes were in hand (the device under it went away); listed in `tests/untested-causes.json`; cause `wisent_errors.swift_cli.input.input-read-failed`; test `debt`
- outcome `input-not-json`: the file is not JSON; cause `wisent_errors.swift_cli.input.input-not-json`; test `tests/explained/ExplainedTests.swift::test_envelope_read_says_the_envelope_or_why_the_file_is_not_one`
- outcome `input-wrong-shape`: the file is JSON but not what the command reads; cause `wisent_errors.swift_cli.input.input-wrong-shape`; test `tests/explained/ExplainedTests.swift::test_envelope_read_says_the_envelope_or_why_the_file_is_not_one`

### swift-declaration-checked
From `running` to `checked` when `wisent-errors-swift declaration cause` holds one cause, or `declaration check` a product's `errors list --json` listing, to the declaration rules.
- outcome `checked`: every rule holds, and the refusal the cause says is shown with the values given; cause `success`; test `tests/declaration/DeclarationRuleTests.swift::test_declaration_cause_holds_one_cause_to_every_declaration_rule`
- outcome `cause-broken`: the cause breaks declaration rules, each a line on standard output; cause `wisent_errors.swift_cli.declaration_cause.cause-broken`; test `tests/declaration/DeclarationRuleTests.swift::test_declaration_cause_holds_one_cause_to_every_declaration_rule`
- outcome `listing-broken`: declarations of the listing break the rules, each a line on standard output; cause `wisent_errors.swift_cli.declaration_check.listing-broken`; test `tests/explained/DescribedTests.swift::test_declaration_check_reads_a_listing_or_says_where_it_stops_being_one`

### swift-settings-window
From `running` to `shown` when `wisent-errors-swift` opens the telemetry section of a product's Settings, the one its app shows, in a window of its own (`wisent_errors.swift_cli.settings_window`).
- outcome `shown`: the window shows the section the app shows and keeps the choice made in it; cause `success`; test `tests/telemetry/swift/SettingsWindowTests.swift::test_telemetry_settings_opens_the_section_the_app_shows_and_keeps_the_choice_made_in_it`
- outcome `window-session-absent`: the process runs outside a logged-in macOS session, so no window can be shown; the level can still be set with `telemetry set`; cause `wisent_errors.swift_cli.settings_window.window-session-absent`; test `tests/telemetry/swift/SettingsWindowTests.swift::test_telemetry_settings_opens_the_section_the_app_shows_and_keeps_the_choice_made_in_it`

### swift-program-run
From `running` to `ran` when `wisent-errors-swift program run` finds a product's installed program, admits it only when its publisher signed it, runs it with its output handed on and stops its process group when asked.
- outcome `ran`: the program ran and the command exits with its status; cause `success`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `home-unset`: HOME is not set, so neither place an installer puts the program can be named; cause `wisent_errors.swift_cli.program_run.home-unset`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `program-missing`: no executable of that name is in either place; cause `wisent_errors.swift_cli.program_run.program-missing`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `program-unverified`: its code signature does not show the team signed it, so it is not run; cause `wisent_errors.swift_cli.program_run.program-unverified`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `program-unstartable`: the program was admitted but the system could not start it; cause `wisent_errors.swift_cli.program_run.program-unstartable`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`
- outcome `program-unfollowed`: waiting for, reading, writing to or signalling the program failed, so how it ended cannot be told; only a defect of WisentProgram or the system reaches it, listed in `tests/untested-causes.json`; cause `wisent_errors.swift_cli.program_run.program-unfollowed`; test `debt`
- outcome `stdin-unread`: the standard input `--stdin` hands on could not be read to its end; cause `wisent_errors.swift_cli.program_run.stdin-unread`; test `tests/program/AdmissionTests.swift::test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed`

### lint-command-read
From `invoked` to `running` when an error-standard command of a consuming repository reads its words, the JSON files it was named and the directories it opens (`wisent_errors.lint.arguments`, `wisent_errors.lint.input`, `wisent_errors.lint.paths`).
- outcome `running`: the command runs with what it read; cause `success`; test `tests/lint/arguments.mjs::the_error_standard_runs_a_well_formed_command_line_and_refuses_every_other`
- outcome `command-absent`: no command was named; cause `wisent_errors.lint.arguments.command-absent`; test `tests/lint/arguments.mjs::the_error_standard_runs_a_well_formed_command_line_and_refuses_every_other`
- outcome `command-unknown`: the first word names no command; cause `wisent_errors.lint.arguments.command-unknown`; test `tests/lint/arguments.mjs::the_error_standard_runs_a_well_formed_command_line_and_refuses_every_other`
- outcome `option-without-value`: an option is the last word, or another option follows it; cause `wisent_errors.lint.arguments.option-without-value`; test `tests/lint/arguments.mjs::the_error_standard_runs_a_well_formed_command_line_and_refuses_every_other`
- outcome `option-unknown`: an option the command does not read; cause `wisent_errors.lint.arguments.option-unknown`; test `tests/lint/arguments.mjs::the_error_standard_runs_a_well_formed_command_line_and_refuses_every_other`
- outcome `operands-miscounted`: more or fewer operands than the command takes; cause `wisent_errors.lint.arguments.operands-miscounted`; test `tests/lint/arguments.mjs::the_error_standard_runs_a_well_formed_command_line_and_refuses_every_other`
- outcome `input-absent`: no file is at the path of a catalogue, baseline, entry list or untested-causes list; cause `wisent_errors.lint.input.input-absent`; test `tests/lint/input.mjs::the_catalogue_command_reads_the_listing_it_is_named_or_refuses_it_by_what_is_there`
- outcome `input-is-directory`: a directory stands at that path; cause `wisent_errors.lint.input.input-is-directory`; test `tests/lint/input.mjs::the_catalogue_command_reads_the_listing_it_is_named_or_refuses_it_by_what_is_there`
- outcome `input-not-permitted`: the file's permissions refuse this process the read; cause `wisent_errors.lint.input.input-not-permitted`; test `tests/lint/input.mjs::the_catalogue_command_reads_the_listing_it_is_named_or_refuses_it_by_what_is_there`
- outcome `input-not-json`: the file is not JSON, the line and column named; cause `wisent_errors.lint.input.input-not-json`; test `tests/lint/input.mjs::the_catalogue_command_reads_the_listing_it_is_named_or_refuses_it_by_what_is_there`
- outcome `input-wrong-shape`: the file is JSON but not what the command reads, the entry that breaks it named; cause `wisent_errors.lint.input.input-wrong-shape`; test `tests/lint/input.mjs::the_catalogue_command_reads_the_listing_it_is_named_or_refuses_it_by_what_is_there`
- outcome `path-absent`: nothing is at a source directory, repository or root named; cause `wisent_errors.lint.paths.path-absent`; test `tests/lint/paths.mjs::scan_opens_the_source_directories_it_is_named_or_refuses_them`
- outcome `path-not-directory`: a file stands where a directory is read; cause `wisent_errors.lint.paths.path-not-directory`; test `tests/lint/paths.mjs::scan_opens_the_source_directories_it_is_named_or_refuses_them`
- outcome `path-unreadable`: the system refused to list or read it; cause `wisent_errors.lint.paths.path-unreadable`; test `tests/lint/paths.mjs::scan_opens_the_source_directories_it_is_named_or_refuses_them`

### lint-held
From `running` to `held` when an error-standard command holds a consuming repository's source, failure catalogue and warnings to the standard (`wisent_errors.lint.scan`, `.catalogue`, `.warnings`, `.handrolled`).
- outcome `held`: nothing breaks the standard and the command says what it read; cause `success`; test `tests/lint/catalogue.mjs::catalogue_holds_a_products_listing_and_checkout_to_the_declaration_rules`
- outcome `generic-sentence-held`: a file holds more of a generic error sentence than its baseline allows; cause `wisent_errors.lint.scan.generic-sentence-held`; test `tests/lint/scan.mjs::scan_refuses_a_generic_error_sentence_beyond_the_baseline_and_a_baseline_that_no_longer_holds`
- outcome `baseline-stale`: the baseline allows more of a sentence than the file holds, and a baseline only shrinks; cause `wisent_errors.lint.scan.baseline-stale`; test `tests/lint/scan.mjs::scan_refuses_a_generic_error_sentence_beyond_the_baseline_and_a_baseline_that_no_longer_holds`
- outcome `declaration-refused`: declarations of the catalogue break a rule, each named; cause `wisent_errors.lint.catalogue.declaration-refused`; test `tests/lint/catalogue.mjs::catalogue_holds_a_products_listing_and_checkout_to_the_declaration_rules`
- outcome `placeholder-unpassed`: a field names a placeholder no raising site passes; cause `wisent_errors.lint.catalogue.placeholder-unpassed`; test `tests/lint/catalogue.mjs::catalogue_holds_a_products_listing_and_checkout_to_the_declaration_rules`
- outcome `test-absent`: the test a cause names is absent and not listed as untested with its reason; cause `wisent_errors.lint.catalogue.test-absent`; test `tests/lint/catalogue.mjs::catalogue_holds_a_products_listing_and_checkout_to_the_declaration_rules`
- outcome `untested-listing-malformed`: an entry of the untested-causes list is not a test path with a reason and what a test needs; cause `wisent_errors.lint.catalogue.untested-listing-malformed`; test `tests/lint/catalogue.mjs::catalogue_holds_a_products_listing_and_checkout_to_the_declaration_rules`
- outcome `entry-unstarted`: an entry starts no declared functionality; cause `wisent_errors.lint.catalogue.entry-unstarted`; test `tests/lint/catalogue.mjs::catalogue_holds_a_products_listing_and_checkout_to_the_declaration_rules`
- outcome `warning-refused`: warning declarations break a rule, each named; cause `wisent_errors.lint.warnings.warning-refused`; test `tests/warnings/standard.mjs::warnings_standard_holds_each_warning_to_its_confirmation_and_test`
- outcome `confirmation-unwarned`: an entry asks for a confirmation no declared warning is for; cause `wisent_errors.lint.warnings.confirmation-unwarned`; test `tests/warnings/standard.mjs::warnings_standard_holds_each_warning_to_its_confirmation_and_test`
- outcome `envelope-key-written`: lines outside the package write `failure_point` or `error_code` by hand, each listed; cause `wisent_errors.lint.handrolled.envelope-key-written`; test `tests/guard/handrolled.mjs::the_guard_lists_every_hand_built_envelope_and_refuses_a_tree_it_cannot_read`

### package-tools
From `invoked` to `done` when one of the package's own tools runs: the census of restated vocabularies, the code generator and the ship check (`wisent_errors.census.implementations`, `wisent_errors.codegen.generate`, `wisent_errors.ship.check`).
- outcome `done`: the census counts, the runtimes are written from `catalogue/` or found matching, and the package may ship; cause `success`; test `tests/tools/generate.mjs::generate_writes_what_the_catalogue_says_and_check_refuses_every_drift`
- outcome `vocabulary-restated`: repositories quote the catalogue's codes and depend on no revision of the package; cause `wisent_errors.census.implementations.vocabulary-restated`; test `tests/tools/census.mjs::the_census_counts_every_restated_vocabulary_and_refuses_what_it_cannot_read`
- outcome `census-file-unreadable`: a file under the root could not be read, so whether it restates the vocabulary is unknown; cause `wisent_errors.census.implementations.file-unreadable`; test `tests/tools/census.mjs::the_census_counts_every_restated_vocabulary_and_refuses_what_it_cannot_read`
- outcome `git-absent`: no git program could be started to tell a stale checkout from a restatement; cause `wisent_errors.census.implementations.git-absent`; test `tests/tools/census.mjs::the_census_counts_every_restated_vocabulary_and_refuses_what_it_cannot_read`
- outcome `generated-drifted`: generated files differ from what the catalogue writes (`--check`); cause `wisent_errors.codegen.generate.generated-drifted`; test `tests/tools/generate.mjs::generate_writes_what_the_catalogue_says_and_check_refuses_every_drift`
- outcome `generated-unwritable`: a generated file could not be written, so the runtime keeps an older catalogue's; cause `wisent_errors.codegen.generate.generated-unwritable`; test `tests/tools/generate.mjs::generate_writes_what_the_catalogue_says_and_check_refuses_every_drift`
- outcome `generated-unremovable`: a generated file no part writes any more could not be removed; cause `wisent_errors.codegen.generate.generated-unremovable`; test `tests/tools/generate.mjs::generate_writes_what_the_catalogue_says_and_check_refuses_every_drift`
- outcome `vocabulary-differs`: the schema names other codes than the catalogue; cause `wisent_errors.ship.check.vocabulary-differs`; test `tests/ship/check.mjs::check_refuses_a_schema_naming_other_codes_than_the_catalogue`

## Class questions
### outcome-completeness
Each transition lists its success and every refusal its causes declare. The other failure kinds of rule 4, and why: reading a command line and its local inputs waits on nothing, so nothing there expires or is cancelled. The one remote participant is support, which `doctor`'s status probe asks for each filed report's state (`rust/src/telemetry/support.rs::reports`): its refusal, its silence and an answer that cannot be read are the four `doctor` outcomes above, each kept beside the report rather than ending the doctor; the request has no deadline of its own and ends when support answers, refuses or closes the connection, or when the person interrupts the command, which leaves nothing behind since the request only reads. A concurrent change cannot reach a command line; an input file another process changes while it is read is read whole as it was, or refused as `input-truncated`, `input-not-json` or `input-shape-invalid` when the read caught it part way. Nothing is left to act on while its need remains: a refused command did nothing, and the person runs it again repaired. What each outcome leaves behind: a refused command leaves nothing, since nothing ran; `doctor` writes one probe file, `doctor-probe.json`, into the telemetry directory and removes it at once (`rust/src/telemetry/asked/mod.rs::check_writable`); a doctor that dies between the two leaves that file, which the next doctor writes over and removes, and its partial write is removed as the telemetry store says (`docs/features/telemetry-store.md`).

### human-in-flow
not applicable: nothing waits on a person. The person or program that ran the command reads the refusal and runs it again with the word or input repaired.

### every-variant
The variants are the commands `wisent-errors` declares (one `Spec` each in `rust/src/bin/wisent-errors/arguments.rs`) and the kinds of word a command line holds: a command, an operand, an option, an option's value, a number, a code and the product file. Each kind is read by one reader for every command, and each listed outcome names the cause it refuses with, so no command reads a kind of word another way. The program is no released binary: each product that carries this library builds it, on macOS, Linux or Windows (`.wisent-release.json` says it releases none), and reads its command line the same on each. On every one a word that is not UTF-8 is read with its stray bytes replaced (`rust/src/bin/wisent-errors/main.rs::main`), so such a word is quoted in the refusal as read, and a path holding one names another path and is refused as `input-absent` naming it. The package's other command lines are variants with readers of their own, each stated by its own transitions: the Swift package's program, `wisent-errors-swift` (macOS only, `swift/Sources/wisent-errors-swift/main.swift`, `docs/guides/swift-reporter.md`), in `swift-command-read`, `swift-declaration-checked`, `swift-settings-window` and `swift-program-run`; the error-standard commands (`ci/error-standard.mjs`, Node) in `lint-command-read` and `lint-held`; the package's tools in `package-tools`. The envelope a product builds is one variant per runtime (Rust, JavaScript, Swift), each refusing the same causes of `catalogue/failures/envelope.json` (`envelope-built`); `field-not-text`, `code-off-catalogue` and `detail-blank` are met only in JavaScript, whose values are untyped, since the Rust and Swift types take only text and a declared code.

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
