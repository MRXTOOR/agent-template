use anyhow::Result;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

use crate::command::{CommandExecutor, CommandRequest, CommandResponse};

pub struct AgentServer {
    address: String,
    port: u16,
}

impl AgentServer {
    pub fn new(address: String, port: u16) -> Self {
        Self { address, port }
    }

    pub async fn start(&self) -> Result<()> {
        let listener = TcpListener::bind(format!("{}:{}", self.address, self.port)).await?;
        tracing::info!("Agent server listening on {}:{}", self.address, self.port);

        loop {
            let (stream, addr) = listener.accept().await?;
            tracing::info!("New connection from {}", addr);
            tokio::spawn(async move {
                if let Err(e) = Self::handle_client(stream).await {
                    tracing::error!("Error handling client: {}", e);
                }
            });
        }
    }

    async fn handle_client(mut stream: TcpStream) -> Result<()> {
        let (reader, mut writer) = stream.split();
        let mut reader = BufReader::new(reader);
        let mut line = String::new();

        while reader.read_line(&mut line).await? > 0 {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                line.clear();
                continue;
            }

            let request: CommandRequest = match serde_json::from_str(trimmed) {
                Ok(req) => req,
                Err(e) => {
                    let error_response = CommandResponse {
                        success: false,
                        stdout: String::new(),
                        stderr: String::new(),
                        exit_code: None,
                        error: Some(format!("Invalid request format: {}", e)),
                    };
                    Self::send_response(&mut writer, &error_response).await?;
                    line.clear();
                    continue;
                }
            };

            let response = CommandExecutor::execute(&request).await;
            Self::send_response(&mut writer, &response).await?;

            line.clear();
        }

        Ok(())
    }

    async fn send_response(
        writer: &mut tokio::net::tcp::WriteHalf<'_>,
        response: &CommandResponse,
    ) -> Result<()> {
        let response_json = serde_json::to_string(response)?;
        writer.write_all(response_json.as_bytes()).await?;
        writer.write_all(b"\n").await?;
        writer.flush().await?;
        Ok(())
    }
}

