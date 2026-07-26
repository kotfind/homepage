use std::net::SocketAddr;

mod errors;
mod models;
mod routes;
mod run;
mod templates;

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([127, 0, 0, 1], 3333));

    if let Err(e) = run::run(addr).await {
        eprintln!("fatal: {e}");
        std::process::exit(1);
    }
}
