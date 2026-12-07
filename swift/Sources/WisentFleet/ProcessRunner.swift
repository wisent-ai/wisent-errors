import Foundation
import WisentErrors

/// Result of running a child process to completion with concurrent stdout/stderr draining.
public struct ProcessRunResult: Sendable, Equatable {
    public let status: Int32
    public let stdout: Data
    public let stderr: Data

    public init(status: Int32, stdout: Data, stderr: Data) {
        self.status = status
        self.stdout = stdout
        self.stderr = stderr
    }

    public var succeeded: Bool { status == 0 }

    public var stdoutText: String {
        String(decoding: stdout, as: UTF8.self)
    }

    public var stderrText: String {
        String(decoding: stderr, as: UTF8.self)
    }
}

/// Runs a native child process with closed stdin (or supplied input) while
/// concurrently draining stdout and stderr through ``ProcessPipeDrain`` so the
/// child can never deadlock on a full 64 KiB OS pipe buffer.
public enum ProcessRunner {
    public static func run(
        executable: URL,
        arguments: [String] = [],
        environment: [String: String]? = nil,
        currentDirectory: URL? = nil,
        stdinData: Data? = nil
    ) throws -> ProcessRunResult {
        let process = Process()
        process.executableURL = executable
        process.arguments = arguments
        if let environment {
            process.environment = environment
        }
        if let currentDirectory {
            process.currentDirectoryURL = currentDirectory
        }
        let stdoutPipe = Pipe()
        let stderrPipe = Pipe()
        process.standardOutput = stdoutPipe
        process.standardError = stderrPipe
        let stdinPipe: Pipe?
        if stdinData != nil {
            let pipe = Pipe()
            process.standardInput = pipe
            stdinPipe = pipe
        } else {
            process.standardInput = FileHandle.nullDevice
            stdinPipe = nil
        }

        try process.run()
        let stdoutDrain = ProcessPipeDrain(stdoutPipe.fileHandleForReading)
        let stderrDrain = ProcessPipeDrain(stderrPipe.fileHandleForReading)
        stdoutPipe.fileHandleForWriting.closeFile()
        stderrPipe.fileHandleForWriting.closeFile()

        if let stdinData, let stdinPipe {
            let writer = stdinPipe.fileHandleForWriting
            if !stdinData.isEmpty {
                try writer.write(contentsOf: stdinData)
            }
            try writer.close()
        }

        process.waitUntilExit()
        let stdout = try stdoutDrain.collected()
        let stderr = try stderrDrain.collected()
        return ProcessRunResult(status: process.terminationStatus, stdout: stdout, stderr: stderr)
    }
}
