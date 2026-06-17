//! Discord bot handler.
use std::sync::Arc;
use async_trait::async_trait;
use super::Handler;
use crate::IoRelayClient;

pub struct DiscordHandler { token: String, io: Arc<IoRelayClient> }

impl DiscordHandler {
    pub fn new(token: String, io: Arc<IoRelayClient>) -> Self { Self { token, io } }
    pub async fn handle(&self, text: &str) -> String {
        if text == "/canary" { self.io.canary().await.unwrap_or_else(|e| format!("Error: {e}")) }
        else if text == "/wipe" { "🧹 Wiped.".to_string() }
        else { self.io.completion(text.trim(), 300).await.unwrap_or_else(|e| format!("Error: {e}")) }
    }
}

#[async_trait]
impl Handler for DiscordHandler {
    async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        tracing::info!("Discord handler initialized");
        Ok(())
    }
}
