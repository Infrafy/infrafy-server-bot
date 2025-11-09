use crate::websocket::message::*;
use anyhow::Result;

/// Trait for handling incoming WebSocket messages
#[async_trait::async_trait]
pub trait CommandHandler: Send + Sync {
    /// Handle an incoming message and return a response
    async fn handle(&self, message: Message) -> Result<Option<ResponseMessage>>;
}
