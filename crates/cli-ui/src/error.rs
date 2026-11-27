use std::io;
#[cfg(feature = "output")]
use std::path::PathBuf;

/// Errors raised by the CLI UI helpers.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A field selector string was invalid.
    #[error("invalid field selector '{input}': {reason}")]
    InvalidFieldSelector {
        /// The original selector text.
        input: String,
        /// A short explanation of what was invalid.
        reason: &'static str,
    },
    /// An I/O operation on a generic stream failed.
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    /// Markdown output does not support JSON field filtering.
    #[error("field selectors are only supported for JSON output")]
    MarkdownFieldsUnsupported,
    /// Markdown output was requested without a renderer callback.
    #[error("markdown output requires a renderer callback")]
    MissingMarkdownRenderer,
    /// Failed to serialize JSON output.
    #[cfg(feature = "output")]
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    /// Failed to write a file to disk.
    #[cfg(feature = "output")]
    #[error("failed to write '{}': {source}", path.display())]
    WriteFile {
        /// The file that was being written.
        path: PathBuf,
        /// The underlying I/O failure.
        #[source]
        source: io::Error,
    },
}

/// Convenient result alias for CLI UI APIs.
pub type Result<T = ()> = std::result::Result<T, Error>;
