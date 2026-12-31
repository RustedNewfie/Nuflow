//! Typed error codes (NF-10): pipeline/imaging failures carry a stable code so
//! the UI can render a localized headline with the English detail secondary.

use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum ErrorCode {
    InvalidSettings,
    OutputExists,
    UnsafeArchive,
    MissingContainer,
    MissingOpf,
    UnsupportedEncoding,
    ImageFormatMismatch,
    ImageDecode,
    TargetExists,
    ValidationFailed,
    Cancelled,
    Io,
    Internal,
}

impl ErrorCode {
    pub const ALL: [Self; 13] = [
        Self::InvalidSettings,
        Self::OutputExists,
        Self::UnsafeArchive,
        Self::MissingContainer,
        Self::MissingOpf,
        Self::UnsupportedEncoding,
        Self::ImageFormatMismatch,
        Self::ImageDecode,
        Self::TargetExists,
        Self::ValidationFailed,
        Self::Cancelled,
        Self::Io,
        Self::Internal,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidSettings => "invalid_settings",
            Self::OutputExists => "output_exists",
            Self::UnsafeArchive => "unsafe_archive",
            Self::MissingContainer => "missing_container",
            Self::MissingOpf => "missing_opf",
            Self::UnsupportedEncoding => "unsupported_encoding",
            Self::ImageFormatMismatch => "image_format_mismatch",
            Self::ImageDecode => "image_decode",
            Self::TargetExists => "target_exists",
            Self::ValidationFailed => "validation_failed",
            Self::Cancelled => "cancelled",
            Self::Io => "io_error",
            Self::Internal => "internal_error",
        }
    }
}

#[derive(Clone, Debug)]
pub struct NuflowError {
    pub code: ErrorCode,
    pub detail: String,
    /// NF2-09: underlying cause, exposed via `Error::source()` so anyhow
    /// chains and logging keep the root error instead of flattening it.
    source: Option<std::sync::Arc<dyn std::error::Error + Send + Sync>>,
}

impl NuflowError {
    pub fn new(code: ErrorCode, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
            source: None,
        }
    }

    pub fn with_source(
        code: ErrorCode,
        detail: impl Into<String>,
        source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        Self {
            code,
            detail: detail.into(),
            source: Some(std::sync::Arc::new(source)),
        }
    }
}

impl fmt::Display for NuflowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code.as_str(), self.detail)
    }
}

impl std::error::Error for NuflowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_deref()
            .map(|s| s as &(dyn std::error::Error + 'static))
    }
}

/// Extract the typed code from an anyhow error chain, if present.
pub fn error_code(err: &anyhow::Error) -> Option<ErrorCode> {
    err.chain()
        .find_map(|cause| cause.downcast_ref::<NuflowError>().map(|e| e.code))
}
