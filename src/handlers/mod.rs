pub mod discord;
pub mod signal;
pub mod telegram;
pub mod whatsapp;

use async_trait::async_trait;

/// Common trait for all messaging handlers.
#[async_trait]
pub trait Handler {
    async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}
