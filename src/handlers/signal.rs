//! Signal bot handler.
use std::sync::Arc;
use async_trait::async_trait;
use super::Handler;
use crate::IoRelayClient;

pub struct SignalHandler { phone: String, io: Arc<IoRelayClient> }

impl SignalHandler {
    pub fn new(phone: String, io: Arc<IoRelayClient>) -> Self { Self { phone, io } }
    pub async fn handle(&self, text: &str) -> String {
        if text == "/canary" { self.io.canary().await.unwrap_or_else(|e| format!("Error: {e}")) }
        else { self.io.completion(text.trim(), 300).await.unwrap_or_else(|e| format!("Error: {e}")) }
    }
}

#[async_trait]
impl Handler for SignalHandler {
    async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        tracing::info!("Signal handler initialized for {}", self.phone);
        Ok(())
    }
}
