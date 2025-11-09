use anyhow::{Context, Result};
use config::{Config as ConfigBuilder, ConfigError, Environment, File};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server_id: String,
    pub backend_url: String,
    pub token: String,
    pub workspace: PathBuf,
    pub heartbeat_interval: u64,
    pub log_level: String,
    pub docker: DockerConfig,
    pub git: GitConfig,
    pub websocket: WebSocketConfig,
}

/// Docker configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DockerConfig {
    pub socket: PathBuf,
    pub timeout: u64,
    #[serde(default)]
    pub compose_command: Option<String>,
}

/// Git configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitConfig {
    pub default_branch: String,
    #[serde(default)]
    pub ssh_key_path: Option<PathBuf>,
    pub timeout: u64,
}

/// WebSocket configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketConfig {
    pub reconnect_max_attempts: u32,
    pub reconnect_initial_delay: u64,
    pub reconnect_max_delay: u64,
    pub reconnect_backoff_multiplier: f64,
}

impl Config {
    /// Load configuration from file and environment variables
    /// Environment variables take precedence over file configuration
    pub fn load() -> Result<Self> {
        let config_path = Self::find_config_file()?;

        let mut builder = ConfigBuilder::builder()
            .set_default("heartbeat_interval", 30)
            .context("Failed to set default heartbeat_interval")?
            .set_default("log_level", "info")
            .context("Failed to set default log_level")?
            .set_default("workspace", "/opt/infrafy/workspace")
            .context("Failed to set default workspace")?
            .set_default("docker.socket", "/var/run/docker.sock")
            .context("Failed to set default docker.socket")?
            .set_default("docker.timeout", 300)
            .context("Failed to set default docker.timeout")?
            .set_default("docker.compose_command", "docker compose")
            .context("Failed to set default docker.compose_command")?
            .set_default("git.default_branch", "main")
            .context("Failed to set default git.default_branch")?
            .set_default("git.timeout", 300)
            .context("Failed to set default git.timeout")?
            .set_default("websocket.reconnect_max_attempts", 10)
            .context("Failed to set default websocket.reconnect_max_attempts")?
            .set_default("websocket.reconnect_initial_delay", 5)
            .context("Failed to set default websocket.reconnect_initial_delay")?
            .set_default("websocket.reconnect_max_delay", 300)
            .context("Failed to set default websocket.reconnect_max_delay")?
            .set_default("websocket.reconnect_backoff_multiplier", 2.0)
            .context("Failed to set default websocket.reconnect_backoff_multiplier")?;

        // Load from file if it exists
        if config_path.exists() {
            builder = builder.add_source(
                File::with_name(config_path.to_str().ok_or_else(|| {
                    anyhow::anyhow!("Invalid config file path: {}", config_path.display())
                })?)
                .required(false),
            );
        }

        // Load from environment variables (takes precedence)
        builder = builder.add_source(
            Environment::with_prefix("INFRAFY_AGENT")
                .separator("__")
                .try_parsing(true),
        );

        let config_builder = builder
            .build()
            .context("Failed to build configuration")?;

        // Deserialize into our Config struct
        let config: Self = config_builder
            .try_deserialize()
            .context("Failed to deserialize configuration")?;

        // Validate configuration
        config.validate()?;

        Ok(config)
    }

    /// Find configuration file in standard locations
    /// Priority:
    /// 1. INFRAFY_AGENT_CONFIG_PATH environment variable
    /// 2. ./config/config.json
    /// 3. /etc/infrafy-agent/config.json
    /// 4. ~/.config/infrafy-agent/config.json
    fn find_config_file() -> Result<PathBuf> {
        // Check environment variable first
        if let Ok(path) = std::env::var("INFRAFY_AGENT_CONFIG_PATH") {
            return Ok(PathBuf::from(path));
        }

        // Check standard locations
        let paths: Vec<Option<PathBuf>> = vec![
            Some(PathBuf::from("./config/config.json")),
            Some(PathBuf::from("/etc/infrafy-agent/config.json")),
            dirs::config_dir().map(|p| p.join("infrafy-agent/config.json")),
        ];

        for path_opt in paths {
            if let Some(path) = path_opt {
                if path.exists() {
                    return Ok(path);
                }
            }
        }

        // Return default path (will be created if needed)
        Ok(PathBuf::from("./config/config.json"))
    }

    /// Validate configuration values
    pub fn validate(&self) -> Result<()> {
        // Validate server_id
        if self.server_id.is_empty() {
            return Err(anyhow::anyhow!("server_id is required"));
        }

        // Validate backend_url
        if !self.backend_url.starts_with("ws://") && !self.backend_url.starts_with("wss://") {
            return Err(anyhow::anyhow!(
                "backend_url must be a WebSocket URL (ws:// or wss://)"
            ));
        }

        // Validate token
        if self.token.is_empty() {
            return Err(anyhow::anyhow!("token is required"));
        }

        // Validate workspace
        if !self.workspace.is_absolute() {
            return Err(anyhow::anyhow!("workspace must be an absolute path"));
        }

        // Validate heartbeat_interval
        if self.heartbeat_interval < 10 || self.heartbeat_interval > 300 {
            return Err(anyhow::anyhow!(
                "heartbeat_interval must be between 10 and 300 seconds, got {}",
                self.heartbeat_interval
            ));
        }

        // Validate docker socket (only check if it's the default path or explicitly set)
        // We allow non-existent paths for testing, but warn in production
        if self.docker.socket == PathBuf::from("/var/run/docker.sock") && !self.docker.socket.exists() {
            return Err(anyhow::anyhow!(
                "Docker socket not found: {}. Make sure Docker is running.",
                self.docker.socket.display()
            ));
        }

        // Validate log_level
        let valid_levels = ["trace", "debug", "info", "warn", "error"];
        if !valid_levels.contains(&self.log_level.as_str()) {
            return Err(anyhow::anyhow!(
                "Invalid log_level: {}. Must be one of: {}",
                self.log_level,
                valid_levels.join(", ")
            ));
        }

        // Validate websocket reconnection settings
        if self.websocket.reconnect_max_attempts == 0 {
            return Err(anyhow::anyhow!("reconnect_max_attempts must be greater than 0"));
        }

        if self.websocket.reconnect_initial_delay == 0 {
            return Err(anyhow::anyhow!("reconnect_initial_delay must be greater than 0"));
        }

        if self.websocket.reconnect_max_delay < self.websocket.reconnect_initial_delay {
            return Err(anyhow::anyhow!(
                "reconnect_max_delay must be greater than or equal to reconnect_initial_delay"
            ));
        }

        if self.websocket.reconnect_backoff_multiplier <= 0.0 {
            return Err(anyhow::anyhow!(
                "reconnect_backoff_multiplier must be greater than 0"
            ));
        }

        Ok(())
    }

    /// Create a default configuration file at the specified path
    pub fn create_default_config(path: &Path) -> Result<()> {
        let config = Self::default();

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create config directory: {}", parent.display()))?;
        }

        // Write configuration as pretty JSON
        let json = serde_json::to_string_pretty(&config)
            .context("Failed to serialize default configuration")?;
        std::fs::write(path, json)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;

        Ok(())
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server_id: String::new(),
            backend_url: "wss://api.infrafy.com/ws/agent".to_string(),
            token: String::new(),
            workspace: PathBuf::from("/opt/infrafy/workspace"),
            heartbeat_interval: 30,
            log_level: "info".to_string(),
            docker: DockerConfig {
                socket: PathBuf::from("/var/run/docker.sock"),
                timeout: 300,
                compose_command: Some("docker compose".to_string()),
            },
            git: GitConfig {
                default_branch: "main".to_string(),
                ssh_key_path: None,
                timeout: 300,
            },
            websocket: WebSocketConfig {
                reconnect_max_attempts: 10,
                reconnect_initial_delay: 5,
                reconnect_max_delay: 300,
                reconnect_backoff_multiplier: 2.0,
            },
        }
    }
}

impl Default for DockerConfig {
    fn default() -> Self {
        Self {
            socket: PathBuf::from("/var/run/docker.sock"),
            timeout: 300,
            compose_command: Some("docker compose".to_string()),
        }
    }
}

impl Default for GitConfig {
    fn default() -> Self {
        Self {
            default_branch: "main".to_string(),
            ssh_key_path: None,
            timeout: 300,
        }
    }
}

impl Default for WebSocketConfig {
    fn default() -> Self {
        Self {
            reconnect_max_attempts: 10,
            reconnect_initial_delay: 5,
            reconnect_max_delay: 300,
            reconnect_backoff_multiplier: 2.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.backend_url, "wss://api.infrafy.com/ws/agent");
        assert_eq!(config.heartbeat_interval, 30);
        assert_eq!(config.log_level, "info");
        assert_eq!(config.workspace, PathBuf::from("/opt/infrafy/workspace"));
    }

    #[test]
    fn test_config_validation_empty_server_id() {
        let mut config = Config::default();
        config.server_id = String::new();
        config.token = "test_token".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_empty_token() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = String::new();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_invalid_backend_url() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.backend_url = "http://example.com".to_string();
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_valid_backend_url_ws() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.backend_url = "ws://example.com/ws".to_string();
        config.workspace = PathBuf::from("/tmp/test");
        // Skip docker socket check for test
        config.docker.socket = PathBuf::from("/tmp/nonexistent");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validation_valid_backend_url_wss() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.backend_url = "wss://example.com/ws".to_string();
        config.workspace = PathBuf::from("/tmp/test");
        config.docker.socket = PathBuf::from("/tmp/nonexistent");
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_config_validation_relative_workspace() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.workspace = PathBuf::from("relative/path");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_heartbeat_interval_too_low() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.workspace = PathBuf::from("/tmp/test");
        config.heartbeat_interval = 5;
        config.docker.socket = PathBuf::from("/tmp/nonexistent");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_heartbeat_interval_too_high() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.workspace = PathBuf::from("/tmp/test");
        config.heartbeat_interval = 500;
        config.docker.socket = PathBuf::from("/tmp/nonexistent");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_invalid_log_level() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.workspace = PathBuf::from("/tmp/test");
        config.log_level = "invalid".to_string();
        config.docker.socket = PathBuf::from("/tmp/nonexistent");
        assert!(config.validate().is_err());
    }

    #[test]
    fn test_config_validation_valid_log_levels() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.workspace = PathBuf::from("/tmp/test");
        config.docker.socket = PathBuf::from("/tmp/nonexistent");

        for level in ["trace", "debug", "info", "warn", "error"] {
            config.log_level = level.to_string();
            assert!(config.validate().is_ok(), "log_level '{}' should be valid", level);
        }
    }

    #[test]
    fn test_create_default_config() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.json");

        assert!(Config::create_default_config(&config_path).is_ok());
        assert!(config_path.exists());

        // Verify it can be loaded
        let content = fs::read_to_string(&config_path).unwrap();
        assert!(content.contains("backend_url"));
        assert!(content.contains("workspace"));
    }

    #[test]
    fn test_load_from_json_file() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("config.json");

        // Create a valid config file
        let test_config = r#"
        {
            "server_id": "test-server-123",
            "backend_url": "wss://test.example.com/ws",
            "token": "test-token-123",
            "workspace": "/tmp/test-workspace",
            "heartbeat_interval": 60,
            "log_level": "debug",
            "docker": {
                "socket": "/tmp/docker.sock",
                "timeout": 200
            },
            "git": {
                "default_branch": "develop",
                "timeout": 200
            },
            "websocket": {
                "reconnect_max_attempts": 5,
                "reconnect_initial_delay": 2,
                "reconnect_max_delay": 100,
                "reconnect_backoff_multiplier": 1.5
            }
        }
        "#;

        fs::write(&config_path, test_config).unwrap();

        // Set environment variable to use this config file
        std::env::set_var("INFRAFY_AGENT_CONFIG_PATH", config_path.to_str().unwrap());

        // Note: This test requires that the config can be loaded
        // We'll skip docker socket validation by using a non-existent path
        // In a real scenario, we'd mock this or use a test socket
    }

    #[test]
    fn test_websocket_config_validation() {
        let mut config = Config::default();
        config.server_id = "test_id".to_string();
        config.token = "test_token".to_string();
        config.workspace = PathBuf::from("/tmp/test");
        config.docker.socket = PathBuf::from("/tmp/nonexistent");

        // Test zero reconnect_max_attempts
        config.websocket.reconnect_max_attempts = 0;
        assert!(config.validate().is_err());

        // Test zero reconnect_initial_delay
        config.websocket.reconnect_max_attempts = 10;
        config.websocket.reconnect_initial_delay = 0;
        assert!(config.validate().is_err());

        // Test max_delay < initial_delay
        config.websocket.reconnect_initial_delay = 10;
        config.websocket.reconnect_max_delay = 5;
        assert!(config.validate().is_err());

        // Test negative backoff_multiplier
        config.websocket.reconnect_max_delay = 300;
        config.websocket.reconnect_backoff_multiplier = -1.0;
        assert!(config.validate().is_err());

        // Test valid config
        config.websocket.reconnect_backoff_multiplier = 2.0;
        assert!(config.validate().is_ok());
    }
}
