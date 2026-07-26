use std::io;

#[derive(Debug, thiserror::Error)]
pub enum ServerError {
    #[error("failed to start server: {0}")]
    Startup(#[from] io::Error),
}
