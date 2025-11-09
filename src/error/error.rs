use thiserror::Error;

/// Main error type for the Infrafy Agent
#[derive(Error, Debug)]
pub enum AgentError {
    // Configuration errors
    #[error("Configuration error: {0}")]
    Config(String),

    // WebSocket errors
    #[error("WebSocket error: {0}")]
    WebSocket(String),

    #[error("WebSocket connection failed: {0}")]
    WebSocketConnection(String),

    #[error("WebSocket message error: {0}")]
    WebSocketMessage(String),

    // Command errors
    #[error("Command execution failed: {0}")]
    CommandExecution(String),

    #[error("Command not found: {0}")]
    CommandNotFound(String),

    #[error("Command validation failed: {0}")]
    CommandValidation(String),

    #[error("Command cancelled: {0}")]
    CommandCancelled(String),

    // Docker errors
    #[error("Docker error: {0}")]
    Docker(String),

    #[error("Docker Compose error: {0}")]
    DockerCompose(String),

    #[error("Container not found: {0}")]
    ContainerNotFound(String),

    // Git errors
    #[error("Git error: {0}")]
    Git(String),

    #[error("Repository not found: {0}")]
    RepositoryNotFound(String),

    #[error("Git authentication failed: {0}")]
    GitAuthFailed(String),

    #[error("Git clone failed: {0}")]
    GitCloneFailed(String),

    // File System errors
    #[error("File system error: {0}")]
    FileSystem(String),

    #[error("Path validation failed: {0}")]
    PathValidation(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    // Process errors
    #[error("Process execution failed: {0}")]
    ProcessExecution(String),

    #[error("Process timeout: {0}")]
    ProcessTimeout(String),

    // Validation errors
    #[error("Validation error: {0}")]
    Validation(String),

    // Timeout errors
    #[error("Operation timeout: {0}")]
    Timeout(String),

    // Internal errors
    #[error("Internal error: {0}")]
    Internal(String),
}

// Conversion from std::io::Error
impl From<std::io::Error> for AgentError {
    fn from(err: std::io::Error) -> Self {
        AgentError::FileSystem(format!("IO error: {}", err))
    }
}

// Conversion from config::ConfigError
impl From<config::ConfigError> for AgentError {
    fn from(err: config::ConfigError) -> Self {
        AgentError::Config(format!("{}", err))
    }
}

// Conversion from serde_json::Error
impl From<serde_json::Error> for AgentError {
    fn from(err: serde_json::Error) -> Self {
        AgentError::WebSocketMessage(format!("JSON serialization error: {}", err))
    }
}

// Conversion from anyhow::Error
impl From<anyhow::Error> for AgentError {
    fn from(err: anyhow::Error) -> Self {
        AgentError::Internal(format!("{}", err))
    }
}

// Helper methods for creating specific error types
impl AgentError {
    /// Create a configuration error
    pub fn config(msg: impl Into<String>) -> Self {
        AgentError::Config(msg.into())
    }

    /// Create a WebSocket error
    pub fn websocket(msg: impl Into<String>) -> Self {
        AgentError::WebSocket(msg.into())
    }

    /// Create a WebSocket connection error
    pub fn websocket_connection(msg: impl Into<String>) -> Self {
        AgentError::WebSocketConnection(msg.into())
    }

    /// Create a WebSocket message error
    pub fn websocket_message(msg: impl Into<String>) -> Self {
        AgentError::WebSocketMessage(msg.into())
    }

    /// Create a command execution error
    pub fn command_execution(msg: impl Into<String>) -> Self {
        AgentError::CommandExecution(msg.into())
    }

    /// Create a command not found error
    pub fn command_not_found(msg: impl Into<String>) -> Self {
        AgentError::CommandNotFound(msg.into())
    }

    /// Create a command validation error
    pub fn command_validation(msg: impl Into<String>) -> Self {
        AgentError::CommandValidation(msg.into())
    }

    /// Create a command cancelled error
    pub fn command_cancelled(msg: impl Into<String>) -> Self {
        AgentError::CommandCancelled(msg.into())
    }

    /// Create a Docker error
    pub fn docker(msg: impl Into<String>) -> Self {
        AgentError::Docker(msg.into())
    }

    /// Create a Docker Compose error
    pub fn docker_compose(msg: impl Into<String>) -> Self {
        AgentError::DockerCompose(msg.into())
    }

    /// Create a container not found error
    pub fn container_not_found(msg: impl Into<String>) -> Self {
        AgentError::ContainerNotFound(msg.into())
    }

    /// Create a Git error
    pub fn git(msg: impl Into<String>) -> Self {
        AgentError::Git(msg.into())
    }

    /// Create a repository not found error
    pub fn repository_not_found(msg: impl Into<String>) -> Self {
        AgentError::RepositoryNotFound(msg.into())
    }

    /// Create a Git authentication error
    pub fn git_auth_failed(msg: impl Into<String>) -> Self {
        AgentError::GitAuthFailed(msg.into())
    }

    /// Create a Git clone error
    pub fn git_clone_failed(msg: impl Into<String>) -> Self {
        AgentError::GitCloneFailed(msg.into())
    }

    /// Create a file system error
    pub fn filesystem(msg: impl Into<String>) -> Self {
        AgentError::FileSystem(msg.into())
    }

    /// Create a path validation error
    pub fn path_validation(msg: impl Into<String>) -> Self {
        AgentError::PathValidation(msg.into())
    }

    /// Create a permission denied error
    pub fn permission_denied(msg: impl Into<String>) -> Self {
        AgentError::PermissionDenied(msg.into())
    }

    /// Create a process execution error
    pub fn process_execution(msg: impl Into<String>) -> Self {
        AgentError::ProcessExecution(msg.into())
    }

    /// Create a process timeout error
    pub fn process_timeout(msg: impl Into<String>) -> Self {
        AgentError::ProcessTimeout(msg.into())
    }

    /// Create a validation error
    pub fn validation(msg: impl Into<String>) -> Self {
        AgentError::Validation(msg.into())
    }

    /// Create a timeout error
    pub fn timeout(msg: impl Into<String>) -> Self {
        AgentError::Timeout(msg.into())
    }

    /// Create an internal error
    pub fn internal(msg: impl Into<String>) -> Self {
        AgentError::Internal(msg.into())
    }

    /// Get error code for API responses
    pub fn error_code(&self) -> &'static str {
        match self {
            AgentError::Config(_) => "CONFIG_ERROR",
            AgentError::WebSocket(_) => "WEBSOCKET_ERROR",
            AgentError::WebSocketConnection(_) => "WEBSOCKET_CONNECTION_ERROR",
            AgentError::WebSocketMessage(_) => "WEBSOCKET_MESSAGE_ERROR",
            AgentError::CommandExecution(_) => "COMMAND_EXECUTION_ERROR",
            AgentError::CommandNotFound(_) => "COMMAND_NOT_FOUND",
            AgentError::CommandValidation(_) => "COMMAND_VALIDATION_ERROR",
            AgentError::CommandCancelled(_) => "COMMAND_CANCELLED",
            AgentError::Docker(_) => "DOCKER_ERROR",
            AgentError::DockerCompose(_) => "DOCKER_COMPOSE_ERROR",
            AgentError::ContainerNotFound(_) => "CONTAINER_NOT_FOUND",
            AgentError::Git(_) => "GIT_ERROR",
            AgentError::RepositoryNotFound(_) => "REPOSITORY_NOT_FOUND",
            AgentError::GitAuthFailed(_) => "GIT_AUTH_FAILED",
            AgentError::GitCloneFailed(_) => "GIT_CLONE_FAILED",
            AgentError::FileSystem(_) => "FILESYSTEM_ERROR",
            AgentError::PathValidation(_) => "PATH_VALIDATION_ERROR",
            AgentError::PermissionDenied(_) => "PERMISSION_DENIED",
            AgentError::ProcessExecution(_) => "PROCESS_EXECUTION_ERROR",
            AgentError::ProcessTimeout(_) => "PROCESS_TIMEOUT",
            AgentError::Validation(_) => "VALIDATION_ERROR",
            AgentError::Timeout(_) => "TIMEOUT",
            AgentError::Internal(_) => "INTERNAL_ERROR",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display() {
        let err = AgentError::Config("Test config error".to_string());
        assert!(err.to_string().contains("Configuration error"));
        assert!(err.to_string().contains("Test config error"));
    }

    #[test]
    fn test_error_code() {
        assert_eq!(AgentError::Config("".to_string()).error_code(), "CONFIG_ERROR");
        assert_eq!(
            AgentError::WebSocket("".to_string()).error_code(),
            "WEBSOCKET_ERROR"
        );
        assert_eq!(
            AgentError::CommandNotFound("test".to_string()).error_code(),
            "COMMAND_NOT_FOUND"
        );
        assert_eq!(
            AgentError::Docker("".to_string()).error_code(),
            "DOCKER_ERROR"
        );
        assert_eq!(
            AgentError::Git("".to_string()).error_code(),
            "GIT_ERROR"
        );
        assert_eq!(
            AgentError::FileSystem("".to_string()).error_code(),
            "FILESYSTEM_ERROR"
        );
        assert_eq!(
            AgentError::ProcessTimeout("".to_string()).error_code(),
            "PROCESS_TIMEOUT"
        );
    }

    #[test]
    fn test_error_from_io_error() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
        let agent_err: AgentError = io_err.into();
        match agent_err {
            AgentError::FileSystem(msg) => {
                assert!(msg.contains("IO error"));
                assert!(msg.contains("File not found"));
            }
            _ => panic!("Expected FileSystem error"),
        }
    }

    #[test]
    fn test_error_from_config_error() {
        let config_err = config::ConfigError::NotFound("test".to_string());
        let agent_err: AgentError = config_err.into();
        match agent_err {
            AgentError::Config(_) => {}
            _ => panic!("Expected Config error"),
        }
    }

    #[test]
    fn test_error_from_serde_json_error() {
        let json_err = serde_json::from_str::<serde_json::Value>("invalid json");
        assert!(json_err.is_err());
        if let Err(err) = json_err {
            let agent_err: AgentError = err.into();
            match agent_err {
                AgentError::WebSocketMessage(msg) => {
                    assert!(msg.contains("JSON serialization error"));
                }
                _ => panic!("Expected WebSocketMessage error"),
            }
        }
    }

    #[test]
    fn test_helper_methods() {
        assert!(matches!(
            AgentError::config("test"),
            AgentError::Config(_)
        ));
        assert!(matches!(
            AgentError::websocket("test"),
            AgentError::WebSocket(_)
        ));
        assert!(matches!(
            AgentError::command_not_found("test"),
            AgentError::CommandNotFound(_)
        ));
        assert!(matches!(
            AgentError::docker("test"),
            AgentError::Docker(_)
        ));
        assert!(matches!(
            AgentError::git("test"),
            AgentError::Git(_)
        ));
        assert!(matches!(
            AgentError::filesystem("test"),
            AgentError::FileSystem(_)
        ));
        assert!(matches!(
            AgentError::validation("test"),
            AgentError::Validation(_)
        ));
        assert!(matches!(
            AgentError::timeout("test"),
            AgentError::Timeout(_)
        ));
        assert!(matches!(
            AgentError::internal("test"),
            AgentError::Internal(_)
        ));
    }

    #[test]
    fn test_all_error_variants() {
        // Test all error variants exist and can be created
        let _ = AgentError::Config("test".to_string());
        let _ = AgentError::WebSocket("test".to_string());
        let _ = AgentError::WebSocketConnection("test".to_string());
        let _ = AgentError::WebSocketMessage("test".to_string());
        let _ = AgentError::CommandExecution("test".to_string());
        let _ = AgentError::CommandNotFound("test".to_string());
        let _ = AgentError::CommandValidation("test".to_string());
        let _ = AgentError::CommandCancelled("test".to_string());
        let _ = AgentError::Docker("test".to_string());
        let _ = AgentError::DockerCompose("test".to_string());
        let _ = AgentError::ContainerNotFound("test".to_string());
        let _ = AgentError::Git("test".to_string());
        let _ = AgentError::RepositoryNotFound("test".to_string());
        let _ = AgentError::GitAuthFailed("test".to_string());
        let _ = AgentError::GitCloneFailed("test".to_string());
        let _ = AgentError::FileSystem("test".to_string());
        let _ = AgentError::PathValidation("test".to_string());
        let _ = AgentError::PermissionDenied("test".to_string());
        let _ = AgentError::ProcessExecution("test".to_string());
        let _ = AgentError::ProcessTimeout("test".to_string());
        let _ = AgentError::Validation("test".to_string());
        let _ = AgentError::Timeout("test".to_string());
        let _ = AgentError::Internal("test".to_string());
    }

    #[test]
    fn test_error_implements_std_error() {
        // This test ensures AgentError implements std::error::Error
        // which is required by thiserror
        fn assert_error<E: std::error::Error>() {}
        assert_error::<AgentError>();
    }

    #[test]
    fn test_error_conversion_to_anyhow() {
        let agent_err = AgentError::Config("test error".to_string());
        let anyhow_err: anyhow::Error = agent_err.into();
        assert!(anyhow_err.to_string().contains("test error"));
    }
}
