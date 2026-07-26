use axum::{Router, routing::get};

async fn hello() -> &'static str {
    "Hello, world!"
}

pub fn router() -> Router {
    Router::new().route("/hello", get(hello))
}
