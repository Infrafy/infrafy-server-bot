use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Incoming messages from the backend
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Message {
    #[serde(rename = "command")]
    Command(CommandMessage),
    #[serde(rename = "ping")]
    Ping(PingMessage),
    #[serde(rename = "cancel_command")]
    CancelCommand(CancelCommandMessage),
}

/// Outgoing messages to the backend
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ResponseMessage {
    #[serde(rename = "command_response")]
    CommandResponse(CommandResponse),
    #[serde(rename = "log")]
    Log(LogMessage),
    #[serde(rename = "progress")]
    Progress(ProgressMessage),
    #[serde(rename = "heartbeat")]
    Heartbeat(HeartbeatMessage),
    #[serde(rename = "pong")]
    Pong(PongMessage),
    #[serde(rename = "register")]
    Register(RegisterMessage),
    #[serde(rename = "error")]
    Error(ErrorMessage),
}

// ============================================================================
// Incoming Message Types
// ============================================================================

/// Command message from backend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub data: CommandData,
}

/// Command data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandData {
    pub command: String,
    pub params: serde_json::Value,
}

/// Ping message from backend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PingMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
}

/// Cancel command message from backend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelCommandMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub data: CancelCommandData,
}

/// Cancel command data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelCommandData {
    pub command_id: String,
}

// ============================================================================
// Outgoing Message Types
// ============================================================================

/// Command response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponse {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub data: CommandResponseData,
}

/// Command response data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResponseData {
    pub command_id: String,
    pub status: String, // "success", "error", "cancelled"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorData>,
}

/// Error data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorData {
    pub code: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
}

/// Log message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub data: LogData,
}

/// Log data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogData {
    pub command_id: String,
    pub level: String, // "info", "warn", "error", "debug"
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<serde_json::Value>,
}

/// Progress message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub data: ProgressData,
}

/// Progress data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressData {
    pub command_id: String,
    pub progress: u8, // 0-100
    pub stage: String,
    pub message: String,
}

/// Heartbeat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub data: HeartbeatData,
}

/// Heartbeat data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatData {
    pub server_id: String,
    pub status: String, // "idle", "busy"
    pub resources: Resources,
}

/// System resources information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Resources {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disk: DiskInfo,
}

/// CPU information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub usage: f64, // Percentage 0-100
}

/// Memory information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total: u64,      // Bytes
    pub used: u64,       // Bytes
    pub available: u64,  // Bytes
}

/// Disk information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub total: u64,      // Bytes
    pub used: u64,       // Bytes
    pub available: u64,  // Bytes
}

/// System information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub os: String,
    pub arch: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docker_version: Option<String>,
    pub rust_version: String,
}

/// Pong message (response to ping)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PongMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
}

/// Register message (agent registration)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub data: RegisterData,
}

/// Register data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterData {
    pub server_id: String,
    pub version: String,
    pub capabilities: Vec<String>,
    pub system: SystemInfo,
}

/// Error message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorMessage {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub error: ErrorData,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_message_serialization() {
        let message = Message::Command(CommandMessage {
            id: "test-123".to_string(),
            timestamp: Utc::now(),
            data: CommandData {
                command: "deploy".to_string(),
                params: serde_json::json!({
                    "workspace": "/tmp/test",
                    "docker_compose": "version: '3.8'"
                }),
            },
        });

        let json = serde_json::to_string(&message).unwrap();
        assert!(json.contains("command"));
        assert!(json.contains("deploy"));
        assert!(json.contains("test-123"));

        let deserialized: Message = serde_json::from_str(&json).unwrap();
        match deserialized {
            Message::Command(cmd) => {
                assert_eq!(cmd.id, "test-123");
                assert_eq!(cmd.data.command, "deploy");
            }
            _ => panic!("Expected Command message"),
        }
    }

    #[test]
    fn test_ping_pong_serialization() {
        let ping = Message::Ping(PingMessage {
            id: "ping-123".to_string(),
            timestamp: Utc::now(),
        });

        let json = serde_json::to_string(&ping).unwrap();
        assert!(json.contains("ping"));
        assert!(json.contains("ping-123"));

        let pong = ResponseMessage::Pong(PongMessage {
            id: "ping-123".to_string(),
            timestamp: Utc::now(),
        });

        let json = serde_json::to_string(&pong).unwrap();
        assert!(json.contains("pong"));
    }

    #[test]
    fn test_command_response_serialization() {
        let response = ResponseMessage::CommandResponse(CommandResponse {
            id: "resp-123".to_string(),
            timestamp: Utc::now(),
            data: CommandResponseData {
                command_id: "cmd-456".to_string(),
                status: "success".to_string(),
                result: Some(serde_json::json!({
                    "containers": ["container1", "container2"]
                })),
                error: None,
            },
        });

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("command_response"));
        assert!(json.contains("success"));
        assert!(json.contains("cmd-456"));

        let deserialized: ResponseMessage = serde_json::from_str(&json).unwrap();
        match deserialized {
            ResponseMessage::CommandResponse(resp) => {
                assert_eq!(resp.data.status, "success");
                assert_eq!(resp.data.command_id, "cmd-456");
            }
            _ => panic!("Expected CommandResponse"),
        }
    }

    #[test]
    fn test_command_response_with_error() {
        let response = ResponseMessage::CommandResponse(CommandResponse {
            id: "resp-123".to_string(),
            timestamp: Utc::now(),
            data: CommandResponseData {
                command_id: "cmd-456".to_string(),
                status: "error".to_string(),
                result: None,
                error: Some(ErrorData {
                    code: "DOCKER_ERROR".to_string(),
                    message: "Container failed to start".to_string(),
                    details: Some("Detailed error message".to_string()),
                }),
            },
        });

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("error"));
        assert!(json.contains("DOCKER_ERROR"));
    }

    #[test]
    fn test_log_message_serialization() {
        let log = ResponseMessage::Log(LogMessage {
            id: "log-123".to_string(),
            timestamp: Utc::now(),
            data: LogData {
                command_id: "cmd-456".to_string(),
                level: "info".to_string(),
                message: "Deployment started".to_string(),
                context: Some(serde_json::json!({
                    "workspace": "/tmp/test"
                })),
            },
        });

        let json = serde_json::to_string(&log).unwrap();
        assert!(json.contains("log"));
        assert!(json.contains("info"));
        assert!(json.contains("Deployment started"));
    }

    #[test]
    fn test_progress_message_serialization() {
        let progress = ResponseMessage::Progress(ProgressMessage {
            id: "prog-123".to_string(),
            timestamp: Utc::now(),
            data: ProgressData {
                command_id: "cmd-456".to_string(),
                progress: 50,
                stage: "pulling".to_string(),
                message: "Pulling images...".to_string(),
            },
        });

        let json = serde_json::to_string(&progress).unwrap();
        assert!(json.contains("progress"));
        assert!(json.contains("50"));
        assert!(json.contains("pulling"));
    }

    #[test]
    fn test_heartbeat_message_serialization() {
        let heartbeat = ResponseMessage::Heartbeat(HeartbeatMessage {
            id: "hb-123".to_string(),
            timestamp: Utc::now(),
            data: HeartbeatData {
                server_id: "server-001".to_string(),
                status: "idle".to_string(),
                resources: Resources {
                    cpu: CpuInfo { usage: 25.5 },
                    memory: MemoryInfo {
                        total: 16_000_000_000,
                        used: 8_000_000_000,
                        available: 8_000_000_000,
                    },
                    disk: DiskInfo {
                        total: 500_000_000_000,
                        used: 250_000_000_000,
                        available: 250_000_000_000,
                    },
                },
            },
        });

        let json = serde_json::to_string(&heartbeat).unwrap();
        assert!(json.contains("heartbeat"));
        assert!(json.contains("server-001"));
        assert!(json.contains("idle"));
        assert!(json.contains("25.5"));
    }

    #[test]
    fn test_register_message_serialization() {
        let register = ResponseMessage::Register(RegisterMessage {
            id: "reg-123".to_string(),
            timestamp: Utc::now(),
            data: RegisterData {
                server_id: "server-001".to_string(),
                version: "0.1.0".to_string(),
                capabilities: vec![
                    "deploy".to_string(),
                    "clone_repo".to_string(),
                    "docker_compose".to_string(),
                ],
                system: SystemInfo {
                    os: "linux".to_string(),
                    arch: "x86_64".to_string(),
                    docker_version: Some("24.0.0".to_string()),
                    rust_version: "1.70.0".to_string(),
                },
            },
        });

        let json = serde_json::to_string(&register).unwrap();
        assert!(json.contains("register"));
        assert!(json.contains("server-001"));
        assert!(json.contains("deploy"));
        assert!(json.contains("linux"));
    }

    #[test]
    fn test_cancel_command_message_serialization() {
        let cancel = Message::CancelCommand(CancelCommandMessage {
            id: "cancel-123".to_string(),
            timestamp: Utc::now(),
            data: CancelCommandData {
                command_id: "cmd-456".to_string(),
            },
        });

        let json = serde_json::to_string(&cancel).unwrap();
        assert!(json.contains("cancel_command"));
        assert!(json.contains("cmd-456"));

        let deserialized: Message = serde_json::from_str(&json).unwrap();
        match deserialized {
            Message::CancelCommand(cmd) => {
                assert_eq!(cmd.data.command_id, "cmd-456");
            }
            _ => panic!("Expected CancelCommand message"),
        }
    }

    #[test]
    fn test_error_message_serialization() {
        let error = ResponseMessage::Error(ErrorMessage {
            id: "err-123".to_string(),
            timestamp: Utc::now(),
            error: ErrorData {
                code: "WEBSOCKET_ERROR".to_string(),
                message: "Connection failed".to_string(),
                details: Some("Network timeout".to_string()),
            },
        });

        let json = serde_json::to_string(&error).unwrap();
        assert!(json.contains("error"));
        assert!(json.contains("WEBSOCKET_ERROR"));
        assert!(json.contains("Connection failed"));
    }

    #[test]
    fn test_message_type_discrimination() {
        // Test that serde correctly discriminates message types
        let command_json = r#"{"type":"command","id":"test","timestamp":"2024-01-01T00:00:00Z","data":{"command":"deploy","params":{}}}"#;
        let ping_json = r#"{"type":"ping","id":"test","timestamp":"2024-01-01T00:00:00Z"}"#;
        let cancel_json = r#"{"type":"cancel_command","id":"test","timestamp":"2024-01-01T00:00:00Z","data":{"command_id":"cmd-123"}}"#;

        let cmd: Message = serde_json::from_str(command_json).unwrap();
        assert!(matches!(cmd, Message::Command(_)));

        let ping: Message = serde_json::from_str(ping_json).unwrap();
        assert!(matches!(ping, Message::Ping(_)));

        let cancel: Message = serde_json::from_str(cancel_json).unwrap();
        assert!(matches!(cancel, Message::CancelCommand(_)));
    }

    #[test]
    fn test_response_message_type_discrimination() {
        // Test that serde correctly discriminates response message types
        let response_json = r#"{"type":"command_response","id":"test","timestamp":"2024-01-01T00:00:00Z","data":{"command_id":"cmd-123","status":"success","result":{}}}"#;
        let log_json = r#"{"type":"log","id":"test","timestamp":"2024-01-01T00:00:00Z","data":{"command_id":"cmd-123","level":"info","message":"test"}}"#;
        let heartbeat_json = r#"{"type":"heartbeat","id":"test","timestamp":"2024-01-01T00:00:00Z","data":{"server_id":"server-001","status":"idle","resources":{"cpu":{"usage":0.0},"memory":{"total":0,"used":0,"available":0},"disk":{"total":0,"used":0,"available":0}}}}"#;

        let resp: ResponseMessage = serde_json::from_str(response_json).unwrap();
        assert!(matches!(resp, ResponseMessage::CommandResponse(_)));

        let log: ResponseMessage = serde_json::from_str(log_json).unwrap();
        assert!(matches!(log, ResponseMessage::Log(_)));

        let hb: ResponseMessage = serde_json::from_str(heartbeat_json).unwrap();
        assert!(matches!(hb, ResponseMessage::Heartbeat(_)));
    }
}
