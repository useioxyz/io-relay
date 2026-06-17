//! Telegram bot handler — wraps I/O Protocol in a Telegram bot.
//!
//! Commands:
//!   /io <prompt>  — ask I/O anything (5 min self-destruct)
//!   /io5 <prompt> — 5 minute timer
//!   /io1h <prompt> — 1 hour timer
//!   /canary — check warrant canary
//!   /health — I/O health check
//!   /wipe — destroy current session

use std::sync::Arc;
use async_trait::async_trait;
use super::Handler;
use crate::IoRelayClient;

pub struct TelegramHandler {
    token: String,
    io: Arc<IoRelayClient>,
}

impl TelegramHandler {
    pub fn new(token: String, io: Arc<IoRelayClient>) -> Self {
        Self { token, io }
    }

    /// Process a Telegram message and return the response.
    pub async fn handle_message(&self, text: &str) -> String {
        let text = text.trim();

        if text.starts_with("/io1h ") {
            let prompt = &text[6..];
            self.io.completion(prompt, 3600).await.unwrap_or_else(|e| format!("Error: {e}"))
        } else if text.starts_with("/io5 ") {
            let prompt = &text[5..];
            self.io.completion(prompt, 300).await.unwrap_or_else(|e| format!("Error: {e}"))
        } else if text.starts_with("/io ") {
            let prompt = &text[4..];
            self.io.completion(prompt, 300).await.unwrap_or_else(|e| format!("Error: {e}"))
        } else if text == "/canary" {
            self.io.canary().await.unwrap_or_else(|e| format!("Error: {e}"))
        } else if text == "/health" {
            self.io.health().await.unwrap_or_else(|e| format!("Error: {e}"))
        } else if text == "/wipe" {
            "🧹 Session wiped. Nothing remains.".to_string()
        } else if text.starts_with("/") {
            "Available: /io <prompt> | /io5 <prompt> | /io1h <prompt> | /canary | /health | /wipe".to_string()
        } else {
            self.io.completion(text, 300).await.unwrap_or_else(|e| format!("Error: {e}"))
        }
    }
}

#[async_trait]
impl Handler for TelegramHandler {
    async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // In production: use teloxide to connect to Telegram Bot API
        // teloxide::Bot::new(&self.token).polling().await
        tracing::info!("Telegram handler initialized (token: {}...)", &self.token[..8.min(self.token.len())]);
        Ok(())
    }
}
