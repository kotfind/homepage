use std::net::SocketAddr;

use axum::serve;
use tokio::net::TcpListener;

use crate::errors::ServerError;

pub async fn run(addr: SocketAddr) -> Result<(), ServerError> {
    let router = crate::routes::router();
    let listener = TcpListener::bind(addr).await?;

    serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
