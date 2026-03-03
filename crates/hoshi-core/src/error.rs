use thiserror::Error;

#[derive(Debug, Error)]
pub enum HoshiError {
    #[error("Markdown parse error: {0}")]
    MarkdownParse(String),

    #[error("No spec section found in file (missing `<!-- hoshi:spec -->` delimiter)")]
    NoSpecSection,

    #[error("No prompt section found in file")]
    NoPromptSection,

    #[error("No matching step pattern for: {0}")]
    NoMatchingPattern(String),

    #[error("Unknown run definition: {0}")]
    UnknownRun(String),

    #[error("Step execution failed: {0}")]
    ExecutionFailed(String),

    #[error("Step timed out after {0} seconds")]
    Timeout(u64),

    #[error("Invalid step format: {0}")]
    InvalidStep(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
