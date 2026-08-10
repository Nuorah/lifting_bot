use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum TrackerError {
    #[error("{path}:{line}: cannot parse: {content}")]
    ParseLog {
        path: String,
        line: usize,
        content: String,
    },

    #[error(transparent)]
    Io(#[from] std::io::Error)
}
