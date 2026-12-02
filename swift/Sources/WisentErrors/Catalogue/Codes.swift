// Generated from catalogue/codes.json by codegen/generate.mjs.
// Do not edit: change the catalogue and regenerate.
// catalogue version 1

/// How loud this failure is. Derived from the code, never chosen at a call site.
public enum Severity: String, CaseIterable, Sendable, Hashable, Codable {
    case warning
    case error
    case critical
}

/// The fleet's whole failure vocabulary.
public enum Code: String, CaseIterable, Sendable, Hashable, Codable {
    case config
    case auth
    case notFound = "not_found"
    case rateLimit = "rate_limit"
    case unanswered
    case infraDown = "infra_down"
    case refused
    case unknown

    /// The exit code a retryable failure leaves the process with.
    public static let retryExit: Int32 = 69 // https://man.freebsd.org/cgi/man.cgi?query=sysexits

    /// The exit code a usage refusal leaves the process with: the clap and click usage code.
    public static let usageExit: Int32 = 2 // https://docs.rs/clap/latest/clap/error/struct.Error.html#method.exit

    public var severity: Severity {
        switch self {
        case .config: .critical
        case .auth: .warning
        case .notFound: .warning
        case .rateLimit: .warning
        case .unanswered: .error
        case .infraDown: .critical
        case .refused: .warning
        case .unknown: .error
        }
    }

    /// Worth running the same thing again without changing anything.
    public var retryable: Bool {
        switch self {
        case .config: false
        case .auth: false
        case .notFound: false
        case .rateLimit: true
        case .unanswered: true
        case .infraDown: true
        case .refused: false
        case .unknown: false
        }
    }

    /// Our side is broken, as opposed to the request being wrong.
    public var outage: Bool {
        switch self {
        case .config: true
        case .auth: false
        case .notFound: false
        case .rateLimit: false
        case .unanswered: true
        case .infraDown: true
        case .refused: false
        case .unknown: false
        }
    }

    /// The HTTP status a service answers with when this failure reaches its edge.
    public var httpStatus: Int {
        switch self {
        case .config: 503 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case .auth: 401 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case .notFound: 404 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case .rateLimit: 429 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case .unanswered: 504 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case .infraDown: 503 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case .refused: 403 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case .unknown: 500 // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        }
    }

    /// One sentence for the human who just ran the command: ours or theirs?
    public var operatorSummary: String {
        switch self {
        case .config: "our deployment configuration is incomplete or wrong"
        case .auth: "the credentials this command used were rejected"
        case .notFound: "what the command asked for is not there"
        case .rateLimit: "an upstream is throttling us"
        case .unanswered: "an upstream did not answer"
        case .infraDown: "infrastructure we depend on is unreachable"
        case .refused: "an explicit policy refused this command"
        case .unknown: "the command failed and we could not attribute the failure"
        }
    }

    /// Whose the failure is, in the words a rendered line says after the
    /// summary: ours, the request's, a rule's.
    public var whose: String {
        switch self {
        case .config: "our failure"
        case .auth: "the credentials the request presented"
        case .notFound: "what the request named"
        case .rateLimit: "the pace of the requests, not their content"
        case .unanswered: "our failure"
        case .infraDown: "our failure"
        case .refused: "a rule we wrote, not the request's credentials"
        case .unknown: "not yet attributed to either side"
        }
    }

    /// The exit code this failure leaves the process with, given the chosen one.
    public func exitCode(chosen: Int32) -> Int32 {
        retryable ? Self.retryExit : chosen
    }

    /// Classify a status an upstream answered one of our calls with.
    public static func fromUpstream(status: Int) -> Code {
        switch status {
        case 401: .auth // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 402: .auth // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 403: .auth // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 404: .notFound // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 407: .auth // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 408: .unanswered // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 410: .notFound // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 429: .rateLimit // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 501: .config // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 504: .unanswered // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 505: .config // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        case 500...599: .infraDown // https://www.rfc-editor.org/rfc/rfc9110.html#section-15
        default: .unknown
        }
    }

    /// The code when the catalogue knows this text, otherwise the fallback.
    ///
    /// Never fails. Products wrote this coercion by hand during their migration.
    public static func orFallback(_ text: String?) -> Code {
        guard let text, let code = Code(rawValue: text) else { return .unknown }
        return code
    }
}

public let fallbackCode: Code = .unknown
public let failurePointPattern = "^[a-z][a-z0-9]*(?:[-_][a-z0-9]+)*(?:\\.[a-z][a-z0-9]*(?:[-_][a-z0-9]+)*)*$"

/// Wording that says a failure happened without saying which.
public struct GenericSentence: Sendable, Equatable {
    /// Matched case-insensitively inside a string literal.
    public let text: String
    /// Why a reader cannot act on it.
    public let reason: String
}

/// Every generic sentence the catalogue refuses in an error message.
public let genericSentences: [GenericSentence] = [
    GenericSentence(text: "did not succeed", reason: "says the operation failed without the step, the cause or the fix"),
    GenericSentence(text: "was not successful", reason: "says the operation failed without the step, the cause or the fix"),
    GenericSentence(text: "operation failed", reason: "names no operation step and no cause"),
    GenericSentence(text: "something went wrong", reason: "names nothing that went wrong"),
    GenericSentence(text: "an error occurred", reason: "names no error"),
    GenericSentence(text: "unexpected error", reason: "a failure nobody declared: declare its cause instead"),
    GenericSentence(text: "unknown error", reason: "a failure nobody classified: declare its cause instead"),
    GenericSentence(text: "internal error", reason: "names no component and no cause"),
    GenericSentence(text: "please try again", reason: "advises a retry without saying whether a retry can help"),
    GenericSentence(text: "failed for an unknown reason", reason: "a failure nobody classified: declare its cause instead"),
    GenericSentence(text: "unknown failure", reason: "a failure nobody classified: declare its cause instead"),
    GenericSentence(text: "try again later", reason: "advises a later retry without saying when, or what has to change before it can work"),
    GenericSentence(text: "could not be completed.", reason: "ends the sentence at the failure: says a step failed and stops before its cause"),
]
