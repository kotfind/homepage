use std::net::SocketAddr;

#[derive(clap::Args)]
pub struct ServerCmd {
    /// Address to bind to (ip:port)
    pub addr: SocketAddr,
}

impl ServerCmd {
    pub async fn run(self) {
        if let Err(e) = homepage_server::run(self.addr).await {
            eprintln!("fatal: {e}");
            std::process::exit(1);
        }
    }
}
