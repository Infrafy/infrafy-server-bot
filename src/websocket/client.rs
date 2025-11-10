use crate::command::handler::CommandHandler;
use crate::config::Config;
use crate::error::AgentError;
use crate::websocket::message::*;
use crate::websocket::protocol::helpers;
use crate::websocket::protocol::{agent_status, log_levels};
use anyhow::{Context, Result};
use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use std::process::Command;
use std::sync::Arc;
use std::time::{Duration, Instant};
use sysinfo::{System, Disks};
use tokio::sync::Mutex;
use tokio_tungstenite::{
    connect_async, tungstenite::Message as WsMessage, MaybeTlsStream, WebSocketStream,
};
use tokio::net::TcpStream;
use tracing::{error, info, warn};

/// WebSocket client state
#[derive(Debug)]
pub enum ClientState {
    Disconnected,
    Connecting,
    Connected {
        write: futures_util::stream::SplitSink<
            WebSocketStream<MaybeTlsStream<TcpStream>>,
            WsMessage,
        >,
        read: futures_util::stream::SplitStream<
            WebSocketStream<MaybeTlsStream<TcpStream>>,
        >,
    },
    Reconnecting {
        attempt: u32,
        next_retry: Instant,
    },
}

impl ClientState {
    /// Check if state is connected
    pub fn is_connected(&self) -> bool {
        matches!(self, ClientState::Connected { .. })
    }

    /// Check if state is connecting
    pub fn is_connecting(&self) -> bool {
        matches!(self, ClientState::Connecting | ClientState::Reconnecting { .. })
    }
}

/// Reconnection configuration
#[derive(Debug, Clone)]
pub struct ReconnectConfig {
    pub max_attempts: u32,
    pub initial_delay: Duration,
    pub max_delay: Duration,
    pub backoff_multiplier: f64,
}

impl Default for ReconnectConfig {
    fn default() -> Self {
        Self {
            max_attempts: 10,
            initial_delay: Duration::from_secs(5),
            max_delay: Duration::from_secs(300),
            backoff_multiplier: 2.0,
        }
    }
}

impl ReconnectConfig {
    /// Create from WebSocketConfig
    pub fn from_config(config: &crate::config::WebSocketConfig) -> Self {
        Self {
            max_attempts: config.reconnect_max_attempts,
            initial_delay: Duration::from_secs(config.reconnect_initial_delay),
            max_delay: Duration::from_secs(config.reconnect_max_delay),
            backoff_multiplier: config.reconnect_backoff_multiplier,
        }
    }

    /// Calculate backoff delay for a given attempt number
    /// Formula: initial_delay * (backoff_multiplier ^ (attempt - 1))
    /// The result is capped at max_delay
    pub fn calculate_backoff_delay(&self, attempt: u32) -> Duration {
        if attempt == 0 {
            return self.initial_delay;
        }

        let delay_secs = (self.initial_delay.as_secs_f64()
            * self.backoff_multiplier.powi((attempt - 1) as i32))
            .min(self.max_delay.as_secs_f64());

        Duration::from_secs_f64(delay_secs)
    }
}

/// WebSocket client for communicating with the backend
pub struct Client {
    url: String,
    token: String,
    server_id: String,
    state: Arc<Mutex<ClientState>>,
    reconnect_config: ReconnectConfig,
}

impl Client {
    /// Create a new WebSocket client
    pub async fn new(config: &Config) -> Result<Self> {
        let url = format!(
            "{}?token={}&serverId={}",
            config.backend_url, config.token, config.server_id
        );

        let reconnect_config = ReconnectConfig::from_config(&config.websocket);

        Ok(Self {
            url,
            token: config.token.clone(),
            server_id: config.server_id.clone(),
            state: Arc::new(Mutex::new(ClientState::Disconnected)),
            reconnect_config,
        })
    }

    /// Connect to the WebSocket server
    pub async fn connect(&self) -> Result<()> {
        let mut state = self.state.lock().await;

        // Check if already connected
        match &*state {
            ClientState::Connected { .. } => {
                return Ok(()); // Already connected
            }
            ClientState::Connecting | ClientState::Reconnecting { .. } => {
                return Err(AgentError::websocket_connection(
                    "Connection already in progress",
                )
                .into());
            }
            _ => {}
        }

        // Set state to Connecting
        *state = ClientState::Connecting;
        drop(state);

        // Establish connection
        let (ws_stream, _) = connect_async(&self.url)
            .await
            .map_err(|e| {
                AgentError::websocket_connection(format!("Failed to connect: {}", e))
            })?;

        // Split into read and write streams
        let (write, read) = ws_stream.split();

        // Update state to Connected
        let mut state = self.state.lock().await;
        *state = ClientState::Connected { write, read };

        Ok(())
    }

    /// Check if client is connected
    pub async fn is_connected(&self) -> bool {
        matches!(*self.state.lock().await, ClientState::Connected { .. })
    }

    /// Send a message to the backend
    pub async fn send(&self, message: ResponseMessage) -> Result<()> {
        let mut state = self.state.lock().await;

        match &mut *state {
            ClientState::Connected { ref mut write, .. } => {
                // Serialize message to JSON
                let json = serde_json::to_string(&message)
                    .context("Failed to serialize message")?;

                // Send through WebSocket
                write
                    .send(WsMessage::Text(json))
                    .await
                    .map_err(|e| {
                        AgentError::websocket(format!("Failed to send message: {}", e))
                    })?;

                Ok(())
            }
            _ => Err(AgentError::websocket_connection("Not connected").into()),
        }
    }

    /// Receive a message from the backend
    pub async fn receive(&mut self) -> Result<Option<Message>> {
        let mut state = self.state.lock().await;

        match &mut *state {
            ClientState::Connected { ref mut read, .. } => {
                // Read next message from stream
                match read.next().await {
                    Some(Ok(WsMessage::Text(text))) => {
                        // Deserialize JSON message
                        let message: Message = serde_json::from_str(&text)
                            .map_err(|e| {
                                AgentError::websocket_message(format!(
                                    "Failed to deserialize message: {}",
                                    e
                                ))
                            })?;
                        Ok(Some(message))
                    }
                    Some(Ok(WsMessage::Close(_))) => {
                        // Connection closed
                        *state = ClientState::Disconnected;
                        Ok(None)
                    }
                    Some(Ok(WsMessage::Ping(_data))) => {
                        // Respond to ping (this should be handled automatically by tokio-tungstenite)
                        // But we can also handle it manually if needed
                        Ok(None)
                    }
                    Some(Ok(WsMessage::Pong(_))) => {
                        // Pong received
                        Ok(None)
                    }
                    Some(Ok(WsMessage::Binary(_))) => {
                        // Binary messages not supported
                        Err(AgentError::websocket_message(
                            "Binary messages are not supported",
                        )
                        .into())
                    }
                    Some(Ok(WsMessage::Frame(_))) => {
                        // Frame messages are handled internally
                        Ok(None)
                    }
                    Some(Err(e)) => {
                        // Error reading message
                        *state = ClientState::Disconnected;
                        Err(AgentError::websocket(format!("WebSocket error: {}", e)).into())
                    }
                    None => {
                        // Stream ended
                        *state = ClientState::Disconnected;
                        Ok(None)
                    }
                }
            }
            _ => Err(AgentError::websocket_connection("Not connected").into()),
        }
    }

    /// Get server ID
    pub fn server_id(&self) -> &str {
        &self.server_id
    }

    /// Get current state description (for debugging)
    pub async fn get_state_description(&self) -> String {
        match &*self.state.lock().await {
            ClientState::Disconnected => "Disconnected".to_string(),
            ClientState::Connecting => "Connecting".to_string(),
            ClientState::Connected { .. } => "Connected".to_string(),
            ClientState::Reconnecting { attempt, next_retry } => {
                format!(
                    "Reconnecting (attempt {}, next retry in {:?})",
                    attempt,
                    next_retry.duration_since(Instant::now())
                )
            }
        }
    }

    /// Get Docker version
    async fn get_docker_version(&self) -> Result<Option<String>> {
        let output = Command::new("docker")
            .arg("--version")
            .output()
            .map_err(|e| {
                AgentError::docker(format!("Failed to execute docker --version: {}", e))
            })?;

        if output.status.success() {
            let version = String::from_utf8_lossy(&output.stdout)
                .trim()
                .to_string();
            Ok(Some(version))
        } else {
            Ok(None)
        }
    }

    /// Get Rust version
    fn get_rust_version(&self) -> String {
        Command::new("rustc")
            .arg("--version")
            .output()
            .ok()
            .and_then(|output| {
                if output.status.success() {
                    String::from_utf8(output.stdout).ok()
                } else {
                    None
                }
            })
            .unwrap_or_else(|| "unknown".to_string())
    }

    /// Register the agent with the backend
    pub async fn register(&self) -> Result<()> {
        let docker_version = self.get_docker_version().await?;

        let register_message = ResponseMessage::Register(RegisterMessage {
            id: helpers::new_message_id(),
            timestamp: Utc::now(),
            data: RegisterData {
                server_id: self.server_id.clone(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                capabilities: vec![
                    "deploy".to_string(),
                    "clone_repo".to_string(),
                    "docker_compose".to_string(),
                    "execute_command".to_string(),
                    "get_status".to_string(),
                    "get_logs".to_string(),
                ],
                system: SystemInfo {
                    os: std::env::consts::OS.to_string(),
                    arch: std::env::consts::ARCH.to_string(),
                    docker_version,
                    rust_version: self.get_rust_version(),
                },
            },
        });

        self.send(register_message).await?;
        info!("Agent registered with backend: server_id={}", self.server_id);

        Ok(())
    }

    /// Handle disconnect and schedule reconnection
    async fn handle_disconnect(&self) -> Result<()> {
        let mut state = self.state.lock().await;
        *state = ClientState::Disconnected;
        drop(state);

        self.schedule_reconnect().await?;
        Ok(())
    }

    /// Schedule reconnection attempt
    async fn schedule_reconnect(&self) -> Result<()> {
        let mut state = self.state.lock().await;

        let attempt = match &*state {
            ClientState::Reconnecting { attempt, .. } => *attempt + 1,
            _ => 1,
        };

        if attempt > self.reconnect_config.max_attempts {
            *state = ClientState::Disconnected;
            return Err(AgentError::websocket_connection(format!(
                "Max reconnection attempts ({}) reached",
                self.reconnect_config.max_attempts
            ))
            .into());
        }

        // Calculate delay with exponential backoff
        let delay = self.reconnect_config.calculate_backoff_delay(attempt);
        let next_retry = Instant::now() + delay;

        *state = ClientState::Reconnecting {
            attempt,
            next_retry,
        };

        warn!(
            "Scheduled reconnection attempt {} in {:?}",
            attempt, delay
        );

        Ok(())
    }

    /// Main event loop for handling WebSocket messages
    pub async fn run<H: CommandHandler>(&mut self, handler: H) -> Result<()> {
        // Connect and register
        self.connect().await?;
        self.register().await?;

        loop {
            let state_clone = {
                let state = self.state.lock().await;
                match &*state {
                    ClientState::Connected { .. } => true,
                    ClientState::Reconnecting { next_retry, .. } => {
                        if Instant::now() >= *next_retry {
                            false // Need to reconnect
                        } else {
                            // Wait a bit before checking again
                            tokio::time::sleep(Duration::from_millis(100)).await;
                            continue;
                        }
                    }
                    _ => false, // Need to connect
                }
            };

            if !state_clone {
                // Try to connect
                match self.connect().await {
                    Ok(()) => {
                        // Register after successful connection
                        if let Err(e) = self.register().await {
                            error!("Registration failed: {}", e);
                            self.handle_disconnect().await?;
                            continue;
                        }
                        info!("Successfully reconnected and registered");
                    }
                    Err(e) => {
                        error!("Connection failed: {}", e);
                        self.schedule_reconnect().await?;
                        // Wait for the scheduled retry time
                        let state = self.state.lock().await;
                        if let ClientState::Reconnecting { next_retry, .. } = &*state {
                            let wait_time = next_retry.duration_since(Instant::now());
                            drop(state);
                            if wait_time.as_secs() > 0 {
                                tokio::time::sleep(wait_time).await;
                            }
                        }
                        continue;
                    }
                }
            }

            // Main message handling loop
            tokio::select! {
                // Handle incoming messages
                result = self.receive() => {
                    match result {
                        Ok(Some(message)) => {
                            match message {
                                Message::Ping(ping) => {
                                    // Respond to ping with pong
                                    let pong = helpers::create_pong_message(ping.id);
                                    if let Err(e) = self.send(pong).await {
                                        error!("Failed to send pong: {}", e);
                                        self.handle_disconnect().await?;
                                    }
                                }
                                Message::Command(cmd) => {
                                    // Handle command through handler
                                    match handler.handle(Message::Command(cmd)).await {
                                        Ok(Some(response)) => {
                                            if let Err(e) = self.send(response).await {
                                                error!("Failed to send command response: {}", e);
                                                self.handle_disconnect().await?;
                                            }
                                        }
                                        Ok(None) => {
                                            // Handler processed but no response needed
                                        }
                                        Err(e) => {
                                            error!("Command handler error: {}", e);
                                            // Send error response if we have command_id
                                            // This will be improved when CommandHandler is fully implemented
                                        }
                                    }
                                }
                                Message::CancelCommand(cancel) => {
                                    // Handle command cancellation
                                    // This will be implemented when CommandHandler is fully implemented
                                    info!("Received cancel command: {}", cancel.data.command_id);
                                }
                            }
                        }
                        Ok(None) => {
                            // Connection closed or no message
                            info!("Connection closed or no message available");
                            self.handle_disconnect().await?;
                        }
                        Err(e) => {
                            error!("Error receiving message: {}", e);
                            self.handle_disconnect().await?;
                        }
                    }
                }
                // Handle shutdown signal
                _ = tokio::signal::ctrl_c() => {
                    info!("Received shutdown signal (Ctrl+C)");
                    break;
                }
            }
        }

        Ok(())
    }

    /// Send a log message to the backend
    pub async fn send_log(
        &self,
        command_id: impl Into<String>,
        level: impl Into<String>,
        message: impl Into<String>,
        context: Option<serde_json::Value>,
    ) -> Result<()> {
        let log_message = helpers::create_log_message(
            command_id.into(),
            level.into(),
            message.into(),
            context,
        );
        self.send(log_message).await
    }

    /// Send a progress message to the backend
    pub async fn send_progress(
        &self,
        command_id: impl Into<String>,
        progress: u8,
        stage: impl Into<String>,
        message: impl Into<String>,
    ) -> Result<()> {
        let progress_message = helpers::create_progress_message(
            command_id.into(),
            progress,
            stage.into(),
            message.into(),
        );
        self.send(progress_message).await
    }

    /// Send a heartbeat message with system metrics
    pub async fn send_heartbeat(&self, status: impl Into<String>) -> Result<()> {
        // Get system metrics
        let mut system = System::new();
        system.refresh_all();

        // Get CPU usage (average across all CPUs)
        let cpu_usage = if system.cpus().len() > 0 {
            system.cpus().iter().map(|cpu| cpu.cpu_usage()).sum::<f32>()
                / system.cpus().len() as f32
        } else {
            0.0
        } as f64;

        // Get memory info
        let total_memory = system.total_memory();
        let used_memory = system.used_memory();
        let available_memory = system.available_memory();

        // Get disk info (use root filesystem or first disk)
        let mut disks = Disks::new_with_refreshed_list();
        let (total_disk, used_disk, available_disk) = if let Some(disk) = disks.list().first() {
            (
                disk.total_space(),
                disk.total_space() - disk.available_space(),
                disk.available_space(),
            )
        } else {
            (0, 0, 0)
        };

        let heartbeat_message = ResponseMessage::Heartbeat(HeartbeatMessage {
            id: helpers::new_message_id(),
            timestamp: Utc::now(),
            data: HeartbeatData {
                server_id: self.server_id.clone(),
                status: status.into(),
                resources: Resources {
                    cpu: CpuInfo {
                        usage: cpu_usage.min(100.0).max(0.0),
                    },
                    memory: MemoryInfo {
                        total: total_memory,
                        used: used_memory,
                        available: available_memory,
                    },
                    disk: DiskInfo {
                        total: total_disk,
                        used: used_disk,
                        available: available_disk,
                    },
                },
            },
        });

        self.send(heartbeat_message).await
    }

    /// Handle an error and send it to the backend
    pub async fn handle_error(
        &self,
        error: &AgentError,
        context: Option<serde_json::Value>,
    ) -> Result<()> {
        let error_message = ResponseMessage::Error(ErrorMessage {
            id: helpers::new_message_id(),
            timestamp: Utc::now(),
            error: ErrorData {
                code: error.error_code().to_string(),
                message: error.to_string(),
                details: context
                    .as_ref()
                    .and_then(|c| serde_json::to_string(c).ok()),
            },
        });

        self.send(error_message).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::*;
    use std::path::PathBuf;

    fn create_test_config() -> Config {
        Config {
            server_id: "test-server-123".to_string(),
            backend_url: "ws://localhost:8080/ws".to_string(),
            token: "test-token".to_string(),
            workspace: PathBuf::from("/tmp/test-workspace"),
            heartbeat_interval: 30,
            log_level: "info".to_string(),
            docker: DockerConfig {
                socket: PathBuf::from("/tmp/docker.sock"),
                timeout: 300,
                compose_command: Some("docker compose".to_string()),
            },
            git: GitConfig {
                default_branch: "main".to_string(),
                ssh_key_path: None,
                timeout: 300,
            },
            websocket: WebSocketConfig {
                reconnect_max_attempts: 5,
                reconnect_initial_delay: 1,
                reconnect_max_delay: 10,
                reconnect_backoff_multiplier: 2.0,
            },
        }
    }

    #[tokio::test]
    async fn test_client_creation() {
        let config = create_test_config();
        let client = Client::new(&config).await;
        assert!(client.is_ok());

        let client = client.unwrap();
        assert_eq!(client.server_id(), "test-server-123");
        assert!(!client.is_connected().await);
    }

    #[tokio::test]
    async fn test_client_state_initial() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        let state_desc = client.get_state_description().await;
        assert!(state_desc.contains("Disconnected"));
        assert!(!client.is_connected().await);
    }

    #[tokio::test]
    async fn test_reconnect_config_from_config() {
        let config = create_test_config();
        let reconnect_config = ReconnectConfig::from_config(&config.websocket);

        assert_eq!(reconnect_config.max_attempts, 5);
        assert_eq!(reconnect_config.initial_delay, Duration::from_secs(1));
        assert_eq!(reconnect_config.max_delay, Duration::from_secs(10));
        assert_eq!(reconnect_config.backoff_multiplier, 2.0);
    }

    #[tokio::test]
    async fn test_reconnect_config_default() {
        let config = ReconnectConfig::default();
        assert_eq!(config.max_attempts, 10);
        assert_eq!(config.initial_delay, Duration::from_secs(5));
        assert_eq!(config.max_delay, Duration::from_secs(300));
        assert_eq!(config.backoff_multiplier, 2.0);
    }

    #[tokio::test]
    async fn test_get_docker_version() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // This test will pass if docker is available, or return None if not
        let version = client.get_docker_version().await;
        assert!(version.is_ok());
        // Version might be None if docker is not installed, which is ok for tests
    }

    #[tokio::test]
    async fn test_get_rust_version() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        let version = client.get_rust_version();
        assert!(!version.is_empty());
        // Should contain "rustc" if rustc is available
    }

    #[tokio::test]
    async fn test_schedule_reconnect() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Test scheduling reconnection
        let result = client.schedule_reconnect().await;
        assert!(result.is_ok());

        let state_desc = client.get_state_description().await;
        assert!(state_desc.contains("Reconnecting"));
    }

    #[test]
    fn test_calculate_backoff_delay() {
        let config = ReconnectConfig {
            max_attempts: 10,
            initial_delay: Duration::from_secs(1),
            max_delay: Duration::from_secs(60),
            backoff_multiplier: 2.0,
        };

        // First attempt should be initial_delay
        assert_eq!(config.calculate_backoff_delay(1), Duration::from_secs(1));

        // Second attempt should be initial_delay * 2^1 = 2
        assert_eq!(config.calculate_backoff_delay(2), Duration::from_secs(2));

        // Third attempt should be initial_delay * 2^2 = 4
        assert_eq!(config.calculate_backoff_delay(3), Duration::from_secs(4));

        // Fourth attempt should be initial_delay * 2^3 = 8
        assert_eq!(config.calculate_backoff_delay(4), Duration::from_secs(8));

        // Attempt that would exceed max_delay should be capped
        assert_eq!(config.calculate_backoff_delay(10), Duration::from_secs(60));
    }

    #[test]
    fn test_calculate_backoff_delay_with_different_multiplier() {
        let config = ReconnectConfig {
            max_attempts: 10,
            initial_delay: Duration::from_secs(2),
            max_delay: Duration::from_secs(100),
            backoff_multiplier: 1.5,
        };

        // First attempt
        assert_eq!(config.calculate_backoff_delay(1), Duration::from_secs(2));

        // Second attempt: 2 * 1.5^1 = 3
        assert_eq!(config.calculate_backoff_delay(2), Duration::from_secs(3));

        // Third attempt: 2 * 1.5^2 = 4.5, rounded to 4 seconds
        let delay = config.calculate_backoff_delay(3);
        assert!(delay >= Duration::from_secs(4) && delay <= Duration::from_secs(5));
    }

    #[test]
    fn test_calculate_backoff_delay_max_attempts() {
        let config = ReconnectConfig {
            max_attempts: 5,
            initial_delay: Duration::from_secs(1),
            max_delay: Duration::from_secs(10),
            backoff_multiplier: 2.0,
        };

        // Test that max_delay is respected
        assert_eq!(config.calculate_backoff_delay(10), Duration::from_secs(10));
        assert_eq!(config.calculate_backoff_delay(100), Duration::from_secs(10));
    }

    #[tokio::test]
    async fn test_reconnect_max_attempts() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Schedule multiple reconnection attempts
        for _ in 0..client.reconnect_config.max_attempts {
            let result = client.schedule_reconnect().await;
            assert!(result.is_ok());
        }

        // Next attempt should fail
        let result = client.schedule_reconnect().await;
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Max reconnection attempts"));
    }

    #[tokio::test]
    async fn test_handle_disconnect() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Handle disconnect should schedule reconnection
        let result = client.handle_disconnect().await;
        assert!(result.is_ok());

        let state_desc = client.get_state_description().await;
        assert!(state_desc.contains("Reconnecting"));
    }

    #[tokio::test]
    async fn test_send_log() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Test that send_log creates correct message structure
        // Note: This will fail if not connected, which is expected
        let result = client
            .send_log("cmd-123", log_levels::INFO, "Test log message", None)
            .await;
        // Should fail because not connected, but we can test the method exists
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Not connected"));
    }

    #[tokio::test]
    async fn test_send_progress() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Test that send_progress creates correct message structure
        let result = client
            .send_progress("cmd-123", 50, "pulling", "Pulling images...")
            .await;
        // Should fail because not connected, but we can test the method exists
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Not connected"));
    }

    #[tokio::test]
    async fn test_send_heartbeat() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Test that send_heartbeat creates correct message structure
        let result = client.send_heartbeat(agent_status::IDLE).await;
        // Should fail because not connected, but we can test the method exists
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Not connected"));
    }

    #[tokio::test]
    async fn test_handle_error() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Test that handle_error creates correct error message
        let error = AgentError::docker("Test error".to_string());
        let result = client.handle_error(&error, None).await;
        // Should fail because not connected, but we can test the method exists
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Not connected"));
    }

    #[tokio::test]
    async fn test_handle_error_with_context() {
        let config = create_test_config();
        let client = Client::new(&config).await.unwrap();

        // Test that handle_error works with context
        let error = AgentError::websocket("Test error".to_string());
        let context = Some(serde_json::json!({
            "command_id": "cmd-123",
            "details": "Additional context"
        }));
        let result = client.handle_error(&error, context).await;
        // Should fail because not connected, but we can test the method exists
        assert!(result.is_err());
        assert!(result
            .unwrap_err()
            .to_string()
            .contains("Not connected"));
    }

    // Note: Integration tests for connect/send/receive/run would require
    // a mock WebSocket server, which will be implemented in later stages
}
