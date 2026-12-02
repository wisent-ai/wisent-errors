// Generated from catalogue/codes.json by codegen/generate.mjs.
// Do not edit: change the catalogue and regenerate.
// catalogue version 1

use std::fmt;

/// How loud this failure is. Derived from the code, never chosen at a call site.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Warning,
    Error,
    Critical,
}

impl Severity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
        }
    }
}

impl fmt::Display for Severity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// The fleet's whole failure vocabulary.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Code {
    Config,
    Auth,
    NotFound,
    RateLimit,
    Unanswered,
    InfraDown,
    Refused,
    Unknown,
}

impl Code {
    /// The exit code a retryable failure leaves the process with.
    ///
    /// EX_UNAVAILABLE on every platform this fleet runs on.
    pub const RETRY_EXIT: i32 = 69; // https://man.freebsd.org/cgi/man.cgi?query=sysexits

    /// The exit code a usage refusal leaves the process with: the clap and click usage code.
    pub const USAGE_EXIT: i32 = 2; // https://docs.rs/clap/latest/clap/error/struct.Error.html#method.exit

    pub const ALL: &'static [Self] = &[Self::Config, Self::Auth, Self::NotFound, Self::RateLimit, Self::Unanswered, Self::InfraDown, Self::Refused, Self::Unknown];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Config => "config",
            Self::Auth => "auth",
            Self::NotFound => "not_found",
            Self::RateLimit => "rate_limit",
            Self::Unanswered => "unanswered",
            Self::InfraDown => "infra_down",
            Self::Refused => "refused",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "config" => Some(Self::Config),
            "auth" => Some(Self::Auth),
            "not_found" => Some(Self::NotFound),
            "rate_limit" => Some(Self::RateLimit),
            "unanswered" => Some(Self::Unanswered),
            "infra_down" => Some(Self::InfraDown),
            "refused" => Some(Self::Refused),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }

    /// The code when the catalogue knows this text, otherwise the fallback.
    ///
    /// Never fails. Three products wrote this coercion by hand during their
    /// migration, which is the duplication this package exists to remove.
    pub fn or_fallback(text: &str) -> Self {
        match Self::parse(text) {
            Some(code) => code,
            None => Self::Unknown,
        }
    }

    /// One sentence for the human who just ran the command: ours or theirs?
    pub fn operator_summary(self) -> &'static str {
        match self {
            Self::Config => "our deployment configuration is incomplete or wrong",
            Self::Auth => "the credentials this command used were rejected",
            Self::NotFound => "what the command asked for is not there",
            Self::RateLimit => "an upstream is throttling us",
            Self::Unanswered => "an upstream did not answer",
            Self::InfraDown => "infrastructure we depend on is unreachable",
            Self::Refused => "an explicit policy refused this command",
            Self::Unknown => "the command failed and we could not attribute the failure",
        }
    }

    /// Whose the failure is, in the words a rendered line says after the
    /// summary: ours, the request's, a rule's. Read from the catalogue, so no
    /// runtime tells a policy refusal it was about credentials.
    pub fn whose(self) -> &'static str {
        match self {
            Self::Config => "our failure",
            Self::Auth => "the credentials the request presented",
            Self::NotFound => "what the request named",
            Self::RateLimit => "the pace of the requests, not their content",
            Self::Unanswered => "our failure",
            Self::InfraDown => "our failure",
            Self::Refused => "a rule we wrote, not the request's credentials",
            Self::Unknown => "not yet attributed to either side",
        }
    }

    /// Worth running the same thing again without changing anything.
    pub fn retryable(self) -> bool {
        matches!(self, Self::RateLimit | Self::Unanswered | Self::InfraDown)
    }

    /// Our side is broken, as opposed to the request being wrong.
    pub fn outage(self) -> bool {
        matches!(self, Self::Config | Self::Unanswered | Self::InfraDown)
    }

    pub fn severity(self) -> Severity {
        match self {
            Self::Config => Severity::Critical,
            Self::Auth => Severity::Warning,
            Self::NotFound => Severity::Warning,
            Self::RateLimit => Severity::Warning,
            Self::Unanswered => Severity::Error,
            Self::InfraDown => Severity::Critical,
            Self::Refused => Severity::Warning,
            Self::Unknown => Severity::Error,
        }
    }

    /// Classify a status an upstream answered one of our calls with.
    pub fn from_upstream_status(status: u16) -> Self {
        match status {
            401 => Self::Auth, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            402 => Self::Auth, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            403 => Self::Auth, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            404 => Self::NotFound, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            407 => Self::Auth, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            408 => Self::Unanswered, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            410 => Self::NotFound, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            429 => Self::RateLimit, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            501 => Self::Config, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            504 => Self::Unanswered, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            505 => Self::Config, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            _ => {
        if (500..=599).contains(&status) { // https://www.rfc-editor.org/rfc/rfc9110.html#section-15
            return Self::InfraDown;
        }
                Self::Unknown
            }
        }
    }

    /// The HTTP status a service answers with when this failure reaches its edge.
    pub fn http_status(self) -> u16 {
        match self {
            Self::Config => 503, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            Self::Auth => 401, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            Self::NotFound => 404, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            Self::RateLimit => 429, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            Self::Unanswered => 504, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            Self::InfraDown => 503, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            Self::Refused => 403, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
            Self::Unknown => 500, // https://www.iana.org/assignments/http-status-codes/http-status-codes.xhtml
        }
    }

    /// The exit code this failure leaves the process with, given the one the
    /// caller already chose. retryable codes exit with `retry`; every other code keeps the exit code the caller already chose.
    pub fn exit_code(self, chosen: i32) -> i32 {
        if self.retryable() {
            Self::RETRY_EXIT
        } else {
            chosen
        }
    }
}

impl fmt::Display for Code {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Wording that says a failure happened without saying which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GenericSentence {
    /// Matched case-insensitively inside a string literal.
    pub text: &'static str,
    /// Why a reader cannot act on it.
    pub reason: &'static str,
}

/// Every generic sentence the catalogue refuses in an error message.
pub const GENERIC_SENTENCES: &[GenericSentence] = &[
    GenericSentence {
        text: "did not succeed",
        reason: "says the operation failed without the step, the cause or the fix",
    },
    GenericSentence {
        text: "was not successful",
        reason: "says the operation failed without the step, the cause or the fix",
    },
    GenericSentence {
        text: "operation failed",
        reason: "names no operation step and no cause",
    },
    GenericSentence {
        text: "something went wrong",
        reason: "names nothing that went wrong",
    },
    GenericSentence {
        text: "an error occurred",
        reason: "names no error",
    },
    GenericSentence {
        text: "unexpected error",
        reason: "a failure nobody declared: declare its cause instead",
    },
    GenericSentence {
        text: "unknown error",
        reason: "a failure nobody classified: declare its cause instead",
    },
    GenericSentence {
        text: "internal error",
        reason: "names no component and no cause",
    },
    GenericSentence {
        text: "please try again",
        reason: "advises a retry without saying whether a retry can help",
    },
    GenericSentence {
        text: "failed for an unknown reason",
        reason: "a failure nobody classified: declare its cause instead",
    },
    GenericSentence {
        text: "unknown failure",
        reason: "a failure nobody classified: declare its cause instead",
    },
    GenericSentence {
        text: "try again later",
        reason: "advises a later retry without saying when, or what has to change before it can work",
    },
    GenericSentence {
        text: "could not be completed.",
        reason: "ends the sentence at the failure: says a step failed and stops before its cause",
    },
];

/// The failure point grammar, as a pattern: a dotted lowercase path.
pub const FAILURE_POINT_PATTERN: &str = "^[a-z][a-z0-9]*(?:[-_][a-z0-9]+)*(?:\\.[a-z][a-z0-9]*(?:[-_][a-z0-9]+)*)*$";
