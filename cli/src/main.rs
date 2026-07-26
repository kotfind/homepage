use clap::Parser;

mod cmd;

#[tokio::main]
async fn main() {
    cmd::Cmd::parse().run().await;
}
