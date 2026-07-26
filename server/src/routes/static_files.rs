use axum::{
    Router,
    extract::Path,
    http::{StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use rust_embed::RustEmbed;

use crate::errors::WebError;

#[derive(RustEmbed)]
#[folder = "static"]
struct Assets;

async fn handler(Path(path): Path<String>) -> Result<impl IntoResponse, WebError> {
    let file = Assets::get(&path).ok_or(WebError::NotFound)?;

    let mime = mime_guess::from_path(&path)
        .first_or_octet_stream()
        .to_string();

    Ok((StatusCode::OK, [(header::CONTENT_TYPE, mime)], file.data))
}

pub fn router() -> Router {
    Router::new().route("/static/{*path}", get(handler))
}
