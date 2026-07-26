use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse},
};

use crate::templates::ErrorTemplate;

#[derive(Debug, thiserror::Error)]
pub enum WebError {
    #[error("page not found")]
    NotFound,

    #[error("template error: {0}")]
    Template(#[from] askama::Error),
}

impl IntoResponse for WebError {
    fn into_response(self) -> axum::response::Response {
        let (status, status_text, title) = match &self {
            Self::NotFound => (StatusCode::NOT_FOUND, "Not Found", "Page Not Found"),
            Self::Template(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal Server Error",
                "Template Error",
            ),
        };

        let body = ErrorTemplate {
            status: status.as_u16(),
            status_text,
            title,
            message: self.to_string(),
        };

        match body.render() {
            Ok(html) => (status, Html(html)).into_response(),
            Err(_) => (status, self.to_string()).into_response(),
        }
    }
}
