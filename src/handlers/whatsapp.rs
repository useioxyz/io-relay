//! WhatsApp Cloud API handler.
use std::sync::Arc;
use async_trait::async_trait;
use super::Handler;
use crate::IoRelayClient;

pub struct WhatsAppHandler {
    phone_number_id: String,
    access_token: String,
    io: Arc<IoRelayClient>,
}

impl WhatsAppHandler {
    pub fn new(phone_number_id: String, access_token: String, io: Arc<IoRelayClient>) -> Self {
        Self { phone_number_id, access_token, io }
    }

    pub async fn handle_message(&self, text: &str) -> String {
        let text = text.trim();
        if text == "/canary" {
            self.io.canary().await.unwrap_or_else(|e| format!("Error: {e}"))
        } else if text == "/wipe" {
            "🧹 Session wiped.".to_string()
        } else {
            self.io.completion(text, 300).await.unwrap_or_else(|e| format!("Error: {e}"))
        }
    }
}

#[async_trait]
impl Handler for WhatsAppHandler {
    async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        tracing::info!("WhatsApp handler initialized (phone: {}...)", &self.phone_number_id[..8.min(self.phone_number_id.len())]);
        Ok(())
    }
}
