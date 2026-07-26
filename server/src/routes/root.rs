use askama::Template;
use axum::{Router, response::Html, routing::get};

use crate::errors::WebError;
use crate::templates::HelloTemplate;

use super::not_found;

async fn hello() -> Result<Html<String>, WebError> {
    let tmpl = HelloTemplate { name: "World" };
    Ok(Html(tmpl.render()?))
}

pub fn router() -> Router {
    Router::new()
        .route("/hello", get(hello))
        .fallback(not_found::handler)
}
