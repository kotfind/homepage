use std::net::SocketAddr;

use axum::serve;
use tokio::net::TcpListener;

use crate::errors::ServerError;

pub async fn run(addr: SocketAddr) -> Result<(), ServerError> {
    let router = crate::routes::router();
    let listener = TcpListener::bind(addr).await?;

    serve(listener, router).await?;

    Ok(())
}
