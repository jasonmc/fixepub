use thiserror::Error;

#[derive(Debug, Error)]
pub enum FixError {
    #[error("invalid document {path}: {message}")]
    InvalidDocument { path: String, message: String },
    #[error("output already exists: {0}; use --force to replace it")]
    OutputExists(std::path::PathBuf),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("progress bar template error: {0}")]
    ProgressTemplate(#[from] indicatif::style::TemplateError),
    #[error("invalid input filename: {0}")]
    InvalidFileName(String),
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn wrapped_errors_preserve_error_source() {
        let io_err: FixError = std::io::Error::other("disk full").into();
        assert!(io_err.source().is_some());

        let zip_err: FixError = zip::result::ZipError::FileNotFound.into();
        assert!(zip_err.source().is_some());
    }
}
