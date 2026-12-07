import Foundation
import WisentErrors

/// Drains a child process pipe concurrently on a background queue so neither
/// stdout nor stderr can fill its OS pipe buffer and deadlock the child's exit.
public final class ProcessPipeDrain: @unchecked Sendable {
    private let group = DispatchGroup()
    private var result: Result<Data, Error>?

    public init(_ handle: FileHandle) {
        group.enter()
        DispatchQueue.global(qos: .utility).async {
            self.result = Result {
                let bytes = try handle.readToEnd()
                return stated(bytes, absent: Data())
            }
            self.group.leave()
        }
    }

    public func collected() throws -> Data {
        group.wait()
        guard let result else {
            throw CocoaError(.fileReadUnknown)
        }
        return try result.get()
    }
}
