use axum::Router;

use super::{index, not_found, static_files};

pub fn router() -> Router {
    Router::new()
        .merge(index::router())
        .merge(static_files::router())
        .fallback(not_found::handler)
}
