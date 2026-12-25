#[tokio::main]
async fn main() -> anyhow::Result<()> {
    mcp_connector::run_server().await
}
