//! The stable exit-code table (`PLAYBOOK_CLI_RUST.md` section 4.3).
//!
//! Scripts branch on these numbers. **A change here is a breaking contract
//! change**: bump the envelope version, regenerate the golden fixture and
//! update the consumers in the same change.
//!
//! ```text
//! 0   success
//! 1   general / unexpected error
//! 2   invalid CLI usage, arguments or flags
//! 3   authentication missing, invalid or expired
//! 4   authorization / permission denied
//! 5   resource not found
//! 6   conflict (version mismatch, duplicate)
//! 7   input or schema validation error
//! 8   rate limited
//! 9   network failure, DNS/TLS error, timeout or offline
//! 10  server error
//! 11  client upgrade required
//! 130 interrupted by SIGINT / Ctrl+C
//! 143 terminated by SIGTERM
//! ```

/// The stable exit-code table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ExitCode {
    /// Success.
    Ok,
    /// General / unexpected error.
    GeneralError,
    /// Invalid CLI usage, arguments or flags.
    Usage,
    /// Authentication missing, invalid or expired.
    Auth,
    /// Authorization / permission denied.
    Forbidden,
    /// Resource not found.
    NotFound,
    /// Conflict (version mismatch, duplicate / idempotency conflict).
    Conflict,
    /// Input or schema validation error.
    Validation,
    /// Rate limited.
    RateLimited,
    /// Network failure, DNS/TLS error, timeout or offline state.
    Network,
    /// Server error.
    Server,
    /// Client upgrade required.
    UpgradeRequired,
    /// Interrupted by SIGINT / Ctrl+C.
    Interrupted,
    /// Terminated by SIGTERM.
    Terminated,
}

impl ExitCode {
    /// The numeric exit code the OS sees.
    #[must_use]
    pub fn code(self) -> i32 {
        match self {
            Self::Ok => 0,
            Self::GeneralError => 1,
            Self::Usage => 2,
            Self::Auth => 3,
            Self::Forbidden => 4,
            Self::NotFound => 5,
            Self::Conflict => 6,
            Self::Validation => 7,
            Self::RateLimited => 8,
            Self::Network => 9,
            Self::Server => 10,
            Self::UpgradeRequired => 11,
            Self::Interrupted => 130,
            Self::Terminated => 143,
        }
    }

    /// Map a numeric exit code back to the table.
    ///
    /// Unknown numbers map to [`ExitCode::GeneralError`] — an unmapped code is
    /// a bug, and collapsing it to "general error" keeps the process exit
    /// contract total.
    #[must_use]
    pub fn from_code(code: i32) -> Self {
        match code {
            0 => Self::Ok,
            2 => Self::Usage,
            3 => Self::Auth,
            4 => Self::Forbidden,
            5 => Self::NotFound,
            6 => Self::Conflict,
            7 => Self::Validation,
            8 => Self::RateLimited,
            9 => Self::Network,
            10 => Self::Server,
            11 => Self::UpgradeRequired,
            130 => Self::Interrupted,
            143 => Self::Terminated,
            _ => Self::GeneralError,
        }
    }

    /// The documented meaning of this code, as printed in `--help`.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Self::Ok => "success",
            Self::GeneralError => "general or unexpected error",
            Self::Usage => "invalid CLI usage, arguments or flags",
            Self::Auth => "authentication missing, invalid or expired",
            Self::Forbidden => "authorization or permission denied",
            Self::NotFound => "resource not found",
            Self::Conflict => "conflict (version mismatch or duplicate)",
            Self::Validation => "input or schema validation error",
            Self::RateLimited => "rate limited",
            Self::Network => "network failure, timeout or offline",
            Self::Server => "server error",
            Self::UpgradeRequired => "client upgrade required",
            Self::Interrupted => "interrupted by SIGINT",
            Self::Terminated => "terminated by SIGTERM",
        }
    }
}

impl From<ExitCode> for i32 {
    fn from(code: ExitCode) -> Self {
        code.code()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_exactly_the_documented_set() {
        let expected = [
            (0, ExitCode::Ok),
            (1, ExitCode::GeneralError),
            (2, ExitCode::Usage),
            (3, ExitCode::Auth),
            (4, ExitCode::Forbidden),
            (5, ExitCode::NotFound),
            (6, ExitCode::Conflict),
            (7, ExitCode::Validation),
            (8, ExitCode::RateLimited),
            (9, ExitCode::Network),
            (10, ExitCode::Server),
            (11, ExitCode::UpgradeRequired),
            (130, ExitCode::Interrupted),
            (143, ExitCode::Terminated),
        ];
        for (code, variant) in expected {
            assert_eq!(variant.code(), code, "{variant:?}");
            assert_eq!(ExitCode::from_code(code), variant, "{code}");
        }
    }

    #[test]
    fn an_unknown_code_collapses_to_general_error() {
        assert_eq!(ExitCode::from_code(42), ExitCode::GeneralError);
        assert_eq!(ExitCode::from_code(-1), ExitCode::GeneralError);
    }

    #[test]
    fn every_code_has_a_description() {
        let all = [
            ExitCode::Ok,
            ExitCode::GeneralError,
            ExitCode::Usage,
            ExitCode::Auth,
            ExitCode::Forbidden,
            ExitCode::NotFound,
            ExitCode::Conflict,
            ExitCode::Validation,
            ExitCode::RateLimited,
            ExitCode::Network,
            ExitCode::Server,
            ExitCode::UpgradeRequired,
            ExitCode::Interrupted,
            ExitCode::Terminated,
        ];
        for code in all {
            assert!(!code.description().is_empty(), "{code:?}");
        }
    }
}
