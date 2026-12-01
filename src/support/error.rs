use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("config problem: {0}")]
    Config(String),
    #[error("network problem: {0}")]
    Network(String),
    #[error("protocol problem: {0}")]
    Protocol(String),
    #[error("storage problem: {0}")]
    Storage(String),
}

impl AppError {
    pub fn config(message: impl Into<String>) -> Self {
        Self::Config(message.into())
    }
    pub fn network(message: impl Into<String>) -> Self {
        Self::Network(message.into())
    }
    pub fn protocol(message: impl Into<String>) -> Self {
        Self::Protocol(message.into())
    }
    pub fn storage(message: impl Into<String>) -> Self {
        Self::Storage(message.into())
    }
}

pub type AppResult<T> = Result<T, AppError>;
