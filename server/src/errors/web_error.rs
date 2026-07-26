use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};

use crate::templates::ErrorTemplate;

#[derive(Debug, thiserror::Error)]
pub enum WebError {
    #[error("The page was not found.")]
    NotFound,

    #[error("template error: {0}")]
    Template(#[from] askama::Error),
}

impl WebError {
    fn status(&self) -> StatusCode {
        match self {
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::Template(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for WebError {
    fn into_response(self) -> Response {
        let status = self.status();

        let body = ErrorTemplate {
            status_code: status.as_u16(),
            status_text: status.canonical_reason().unwrap_or("").into(),
            msg: self.to_string(),
        };

        match body.render() {
            Ok(html) => (status, Html(html)).into_response(),
            Err(_) => (status, self.to_string()).into_response(),
        }
    }
}
