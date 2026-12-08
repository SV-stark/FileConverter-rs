use thiserror::Error;

#[non_exhaustive]
#[derive(Error, Debug)]
pub enum FileConverterError {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),

    #[error("xml error: {0}")]
    Xml(String),

    #[error("ffmpeg error: {0}")]
    Ffmpeg(String),

    #[error("office conversion error: {0}")]
    Office(String),

    #[error("image processing error: {0}")]
    Image(String),

    #[error("invalid preset or path: {0}")]
    Invalid(String),

    #[error("job failed: {0}")]
    JobFailed(String),

    #[error("process timeout: {0}")]
    Timeout(String),
}

impl From<quick_xml::DeError> for FileConverterError {
    fn from(err: quick_xml::DeError) -> Self {
        Self::Xml(err.to_string())
    }
}

impl From<quick_xml::SeError> for FileConverterError {
    fn from(err: quick_xml::SeError) -> Self {
        Self::Xml(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, FileConverterError>;
