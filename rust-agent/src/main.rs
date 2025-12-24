mod command;
mod server;

use anyhow::Result;
use server::AgentServer;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    
    let server = AgentServer::new("0.0.0.0".to_string(), 8080);
    server.start().await?;
    
    Ok(())
}

