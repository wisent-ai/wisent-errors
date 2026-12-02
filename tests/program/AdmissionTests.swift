// `wisent-errors-swift program run <name>`, the package's command line
// running a product's installed program the way its macOS app runs it
// (WisentProgram), run as a process: which program it admits. It looks only
// where the release installer places the program, $HOME/.local/bin then
// $HOME/<state directory>/bin, never on PATH or in the product's old variable; a
// program there is admitted only when its code signature shows the fleet's
// team signed it as com.wisent.<name>; one refused is not passed over for
// the next place; and the fleet-signed authority program is admitted and runs, saying
// what it says when the system runs the same file directly.
//
//   swift test --filter ProgramRunTests
//
// Rule 4: every `run(...)` below, the usage refusals included, is
// CommandCase.run (tests/swift-cli/CommandCase.swift), which starts the
// product's own binary, wisent-errors-swift -- the executable product
// Package.swift declares, the one a release ships, which `swift test` links
// beside the test bundle (CommandCase.executable) -- as a child process:
// `process.executableURL = Self.executable` (CommandCase.swift:173), then
// `try process.run()` (CommandCase.swift:195). No test framework runs in
// that child; it is the command line a product's author types, and its exit
// status and both streams are read whole from its pipes
// (Running.finish, CommandCase.swift:108). Inside that child, macOS's own
// Security framework (SecStaticCodeCheckValidity, the check the system
// makes before it runs a signed program) judges real files on disk, the
// cases a user's machine really holds: a shell script no one signed, a copy
// of /bin/sh (a real program Apple signed, not the fleet) and a copy of the
// authority program its release installer put at ~/.local/bin/<program> (the installed
// product a user has, which .wisent-release.json test_products installs into
// the gate run's home and the test environment variable names) under another
// product's name (signed, but as the authority's unit label). Nothing answers for
// Security, nothing is signed or unsigned by the test; the last step runs
// that installed authority program through the command, and the same file directly
// with Process, and holds the two to each other.
// Rule 5: the state each step reads back from disk is the external effect
// admission promises or refuses: a refused program never ran (the file each
// unsigned or foreign program writes when the system runs it is absent),
// a refused command line left the home empty, and the admitted authority program ran
// and left the case's home exactly as it was installed and its storage
// empty. Security's answers are compared whole, as the system said them for
// those files, and `usage(...)` and `programRun(...)` only build the
// expected exit status and three stderr lines the child's pipes are held to.
// Rule 7: one test, one command: ProgramRunTests' one test runs `program run`
// and its whole story, each part from a case of its own: how it admits,
// with every refusal of finding and admitting (this file), its output and
// its input (RunOutputTests.swift) and its stop (RunStopTests.swift).
// Rule 8: the command's environment is cleared and given only HOME,
// CFFIXED_USER_HOME, TMPDIR and XDG_* inside the case's directory under
// .build; the authority program is handed, with --set, its own backend overrides:
// WC_STORAGE_BACKEND=local, WC_LOCAL_STORAGE_PATH under the case's directory
// and its CONFIG variable naming an empty configuration file of the case's own, so
// it reads and writes nothing of the operator's.
// Rule 9: every sentence and exit status below was copied from live runs of
// wisent-errors-swift built from this tree (`swift build --product
// wisent-errors-swift`, 2026-11-21): each step run by hand under `env -i`
// given only HOME, CFFIXED_USER_HOME, TMPDIR and XDG_* inside
// target/probe-swift/admission, on the same stand-ins, the same copy of
// /bin/sh and a copy of the fleet-signed authority program the test environment
// variable names, Security's words as that run printed them. The authority program's
// own answer to `--version` was the same run directly and through the command;
// it changes with each release, so it is compared here with what the same copy
// answers when this process runs it.
// Rule 10: `program run` is implemented in
// swift/Sources/wisent-errors-swift/Commands/ProgramCommands.swift. The fleet-signed
// authority program is not described, it is installed: .wisent-release.json declares it
// in `test_products` ({"product": "<authority>", "surface": "cli"}), which installs
// The authority's signed command line into the gate run's home, and names it in
// `env` as the test environment variable (~/.local/bin/<program>). Without it, the
// last step fails as blocked naming the variable, never passes.

#if os(macOS)
import Foundation
import XCTest

final class ProgramRunTests: ProgramCase {
    /// The authority product whose signed program the last step admits.
    var authority: Names.Product { Names.authority }

    /// A shell script at `relative` under the home that writes `marker` when run: a real file no one signed.
    @discardableResult
    private func standIn(_ relative: String, marker: URL) throws -> URL {
        let file = home.appendingPathComponent(relative)
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data("#!/bin/sh\nprintf ran > '\(marker.path)'\n".utf8).write(to: file)
        // rwxr-xr-x: an executable the user's account can run.
        try FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: file.path)
        return file
    }

    /// A copy of `source` at `relative` under the home.
    @discardableResult
    private func copy(_ source: URL, to relative: String) throws -> URL {
        let file = home.appendingPathComponent(relative)
        try FileManager.default.createDirectory(at: file.deletingLastPathComponent(), withIntermediateDirectories: true)
        try FileManager.default.copyItem(at: source, to: file)
        return file
    }

    /// What Security answered the live run for a file no one signed, and for a signature that is not the fleet's.
    private let unsigned = "code object is not signed at all (OSStatus -67062)"
    private let notTheFleets = "code failed to satisfy specified code requirement(s) (OSStatus -67050)"

    private func unverified(_ path: URL, name: String, identifier: String, _ security: String) -> Ran {
        programRun(
            "program-unverified", status: 1,
            "admitting \(path.path) as the program \(identifier): its code signature does not show that the team LNTWB5B9DV signed it as \(identifier), so it is not run; observed: Security answered \(security)",
            fix: "reinstall \(name) with its release installer, which places the program its publisher signed, or remove \(path.path); a program another publisher signs is named with --identifier and --team")
    }

    func admits_only_the_program_its_publisher_signed() throws {
        let marker = root.appendingPathComponent("ran")
        let local = home.appendingPathComponent(".local/bin/para")
        let authorityBin = home.appendingPathComponent("\(authority.stateDirectory)/bin/para")

        // A name that is a path, a team and an identifier no publisher has.
        XCTAssertEqual(try run(["program", "run", "../para"]), usage(
            "value-malformed",
            "reading the program name of `wisent-errors-swift program run`: \"../para\" is not one file name, as the installer names the program; observed: it names a path, not one file name",
            fix: "give the program name one file name, as the installer names the program, as in `program run \(authority.program) -- --version`"))
        XCTAssertEqual(try run(["program", "run", "para", "--team", "lntwb"]), usage(
            "value-malformed",
            "reading --team of `wisent-errors-swift program run`: \"lntwb\" is not an Apple developer team id: ten uppercase letters and digits; observed: it is 5 character(s), not ten uppercase letters and digits",
            fix: "give --team an Apple developer team id: ten uppercase letters and digits, as in `--team HX7739G8FX`"))
        XCTAssertEqual(try run(["program", "run", "para", "--identifier", "com.wisent.para\" or true"]), usage(
            "value-malformed",
            "reading --identifier of `wisent-errors-swift program run`: \"com.wisent.para\\\" or true\" is not a signing identifier: ASCII letters, digits, '.' and '-'; observed: it holds a character a signing identifier never holds",
            fix: "give --identifier a signing identifier: ASCII letters, digits, '.' and '-', as in `--identifier org.nodejs.node`"))

        // No HOME: neither place can be named.
        var homeless = environment
        homeless["HOME"] = nil
        XCTAssertEqual(try run(["program", "run", "para"], environment: homeless), programRun(
            "home-unset", status: 1,
            "finding the installed program para: HOME is not set, so neither ~/.local/bin nor ~/\(authority.stateDirectory)/bin can be named; observed: HOME holds \"\"",
            fix: "run it with HOME set to the home directory para was installed under"))
        XCTAssertEqual(try tree(home), [], "a refused command line installed and ran nothing")

        // A stand-in on PATH and named by the product's old variable is never looked at.
        let elsewhere = try standIn("bin/para", marker: marker)
        var led = environment
        led["PATH"] = elsewhere.deletingLastPathComponent().path
        led["PARA"] = elsewhere.path
        XCTAssertEqual(try run(["program", "run", "para"], environment: led), programRun(
            "program-missing", status: 1,
            "finding the installed program para: no executable file named para is in either place a release installer puts it; observed: looked in \(local.path), \(authorityBin.path)",
            fix: "install para with its release installer (\(authority.program)://releases/para/<version>/<platform>/install.sh), which places it in \(local.path)"))

        // A stand-in script where the installer places the program: unsigned, refused, never run.
        try standIn(".local/bin/para", marker: marker)
        XCTAssertEqual(try run(["program", "run", "para"]), unverified(local, name: "para", identifier: "com.wisent.para", unsigned))

        // Refused there, it is not passed over for a program in the next place.
        try copy(URL(fileURLWithPath: "/bin/sh"), to: "\(authority.stateDirectory)/bin/para")
        XCTAssertEqual(try run(["program", "run", "para"]), unverified(local, name: "para", identifier: "com.wisent.para", unsigned))

        // A copy of a program Apple signed, given the name: a valid signature, not the fleet's.
        try FileManager.default.removeItem(at: local)
        XCTAssertEqual(try run(["program", "run", "para", "--", "-c", "printf ran > '\(marker.path)'"]), unverified(
            authorityBin, name: "para", identifier: "com.wisent.para", notTheFleets))
        XCTAssertFalse(FileManager.default.fileExists(atPath: marker.path), "no refused program ran")

        // The fleet-signed authority program: given another product's name it is refused; under its own it runs.
        try FileManager.default.removeItem(at: authorityBin)
        let testVariable = "WISENT_PROGRAM_TEST_\(authority.program.uppercased())"
        let installed = try install(
            from: testVariable, meaning: "the fleet's signed \(authority.program), which .wisent-release.json test_products installs (~/.local/bin/\(authority.program))",
            as: authority.program)
        try FileManager.default.copyItem(at: installed, to: local)
        XCTAssertEqual(try run(["program", "run", "para"]), unverified(local, name: "para", identifier: "com.wisent.para", notTheFleets))
        try FileManager.default.removeItem(at: local)

        let configVariable = "\(authority.environmentPrefix)CONFIG"
        let config = root.appendingPathComponent("\(authority.program)-config.json")
        try Data("{}".utf8).write(to: config)
        let storage = root.appendingPathComponent("storage")
        try FileManager.default.createDirectory(at: storage, withIntermediateDirectories: true)
        let backends = ["WC_STORAGE_BACKEND": "local", "WC_LOCAL_STORAGE_PATH": storage.path, configVariable: config.path]
        let ran = try run(["program", "run", authority.program] + backends.sorted { $0.key < $1.key }.flatMap { ["--set", "\($0.key)=\($0.value)"] } + ["--", "--version"])

        let direct = Process()
        direct.executableURL = installed
        direct.arguments = ["--version"]
        // The environment `program run` hands the authority program: the command's, less XDG_* and <AUTHORITY>_* (withheld by default), with --set over it.
        direct.environment = environment.filter { !$0.key.hasPrefix("XDG_") }.merging(backends) { $1 }
        direct.currentDirectoryURL = root
        let (out, err) = (root.appendingPathComponent("direct.out"), root.appendingPathComponent("direct.err"))
        FileManager.default.createFile(atPath: out.path, contents: nil)
        FileManager.default.createFile(atPath: err.path, contents: nil)
        direct.standardOutput = try FileHandle(forWritingTo: out)
        direct.standardError = try FileHandle(forWritingTo: err)
        direct.standardInput = FileHandle.nullDevice
        try direct.run()
        direct.waitUntilExit()
        let directSaid = try text(err)
        XCTAssertEqual(direct.terminationStatus, 0, directSaid)
        XCTAssertFalse(try text(out).isEmpty, "\(authority.program) says its version")
        XCTAssertEqual(ran, Ran(status: 0, stdout: try text(out), stderr: try text(err)))
        XCTAssertEqual(
            try tree(home), [".local", ".local/bin", ".local/bin/\(authority.program)", authority.stateDirectory, "\(authority.stateDirectory)/bin", "bin", "bin/para"],
            "the admitted \(authority.program) left the home as it was installed")
        XCTAssertEqual(try tree(storage), [], "\(authority.program) wrote nothing to its storage")
        XCTAssertFalse(FileManager.default.fileExists(atPath: marker.path), "no refused program ran")
    }

    /// `program run` and its whole story, each part from a case of its own:
    /// which program it admits (this file), the command line it refuses and
    /// the streams, status, standard input and environment it hands on
    /// (RunOutputTests.swift), and how it stops the program
    /// (RunStopTests.swift).
    func test_program_run_admits_hands_on_and_stops_only_the_program_its_publisher_signed() throws {
        let parts: [() throws -> Void] = [
            admits_only_the_program_its_publisher_signed,
            refuses_a_command_line_it_cannot_read,
            hands_on_the_programs_streams_and_status,
            hands_on_its_standard_input_with_stdin,
            hands_on_the_environment_it_sets_and_withholds,
            stops_the_programs_whole_group_when_asked_and_kills_it_when_asked_again,
        ]
        for (index, part) in parts.enumerated() {
            if index > 0 {
                try tearDownWithError()
                try setUpWithError()
            }
            try part()
        }
    }
}
#endif
