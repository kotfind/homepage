use askama::Template;
use axum::{Router, response::Html, routing::get};

use crate::errors::WebError;
use crate::models::ClientInfo;
use crate::templates::HelloTemplate;

use super::{not_found, static_files};

async fn hello(client: ClientInfo) -> Result<Html<String>, WebError> {
    let tmpl = HelloTemplate {
        ip: client.ip.to_string(),
    };
    Ok(Html(tmpl.render()?))
}

pub fn router() -> Router {
    Router::new()
        .route("/hello", get(hello))
        .merge(static_files::router())
        .fallback(not_found::handler)
}
