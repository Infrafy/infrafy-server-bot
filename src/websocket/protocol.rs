/// WebSocket protocol constants and utilities

/// Protocol version
pub const PROTOCOL_VERSION: &str = "1.0";

/// Message type constants
pub mod message_types {
    // Incoming message types
    pub const COMMAND: &str = "command";
    pub const PING: &str = "ping";
    pub const CANCEL_COMMAND: &str = "cancel_command";

    // Outgoing message types
    pub const COMMAND_RESPONSE: &str = "command_response";
    pub const LOG: &str = "log";
    pub const PROGRESS: &str = "progress";
    pub const HEARTBEAT: &str = "heartbeat";
    pub const PONG: &str = "pong";
    pub const REGISTER: &str = "register";
    pub const ERROR: &str = "error";
}

/// Command status constants
pub mod command_status {
    pub const SUCCESS: &str = "success";
    pub const ERROR: &str = "error";
    pub const CANCELLED: &str = "cancelled";
}

/// Log level constants
pub mod log_levels {
    pub const TRACE: &str = "trace";
    pub const DEBUG: &str = "debug";
    pub const INFO: &str = "info";
    pub const WARN: &str = "warn";
    pub const ERROR: &str = "error";
}

/// Agent status constants
pub mod agent_status {
    pub const IDLE: &str = "idle";
    pub const BUSY: &str = "busy";
}

/// Helper functions for message creation
pub mod helpers {
    use super::super::message::*;
    use chrono::Utc;
    use uuid::Uuid;

    /// Create a new message ID
    pub fn new_message_id() -> String {
        Uuid::new_v4().to_string()
    }

    /// Create a command response with success status
    pub fn create_success_response(
        command_id: String,
        result: serde_json::Value,
    ) -> ResponseMessage {
        ResponseMessage::CommandResponse(CommandResponse {
            id: new_message_id(),
            timestamp: Utc::now(),
            data: CommandResponseData {
                command_id,
                status: super::command_status::SUCCESS.to_string(),
                result: Some(result),
                error: None,
            },
        })
    }

    /// Create a command response with error status
    pub fn create_error_response(
        command_id: String,
        error_code: String,
        error_message: String,
        error_details: Option<String>,
    ) -> ResponseMessage {
        ResponseMessage::CommandResponse(CommandResponse {
            id: new_message_id(),
            timestamp: Utc::now(),
            data: CommandResponseData {
                command_id,
                status: super::command_status::ERROR.to_string(),
                result: None,
                error: Some(ErrorData {
                    code: error_code,
                    message: error_message,
                    details: error_details,
                }),
            },
        })
    }

    /// Create a log message
    pub fn create_log_message(
        command_id: String,
        level: String,
        message: String,
        context: Option<serde_json::Value>,
    ) -> ResponseMessage {
        ResponseMessage::Log(LogMessage {
            id: new_message_id(),
            timestamp: Utc::now(),
            data: LogData {
                command_id,
                level,
                message,
                context,
            },
        })
    }

    /// Create a progress message
    pub fn create_progress_message(
        command_id: String,
        progress: u8,
        stage: String,
        message: String,
    ) -> ResponseMessage {
        ResponseMessage::Progress(ProgressMessage {
            id: new_message_id(),
            timestamp: Utc::now(),
            data: ProgressData {
                command_id,
                progress,
                stage,
                message,
            },
        })
    }

    /// Create a pong message (response to ping)
    pub fn create_pong_message(ping_id: String) -> ResponseMessage {
        ResponseMessage::Pong(PongMessage {
            id: ping_id,
            timestamp: Utc::now(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::websocket::message::*;

    #[test]
    fn test_message_id_generation() {
        let id1 = helpers::new_message_id();
        let id2 = helpers::new_message_id();
        assert_ne!(id1, id2);
        assert!(!id1.is_empty());
        assert!(!id2.is_empty());
    }

    #[test]
    fn test_create_success_response() {
        let response = helpers::create_success_response(
            "cmd-123".to_string(),
            serde_json::json!({"result": "ok"}),
        );

        match response {
            ResponseMessage::CommandResponse(resp) => {
                assert_eq!(resp.data.command_id, "cmd-123");
                assert_eq!(resp.data.status, command_status::SUCCESS);
                assert!(resp.data.result.is_some());
                assert!(resp.data.error.is_none());
            }
            _ => panic!("Expected CommandResponse"),
        }
    }

    #[test]
    fn test_create_error_response() {
        let response = helpers::create_error_response(
            "cmd-123".to_string(),
            "TEST_ERROR".to_string(),
            "Test error message".to_string(),
            Some("Details".to_string()),
        );

        match response {
            ResponseMessage::CommandResponse(resp) => {
                assert_eq!(resp.data.command_id, "cmd-123");
                assert_eq!(resp.data.status, command_status::ERROR);
                assert!(resp.data.result.is_none());
                assert!(resp.data.error.is_some());
                if let Some(err) = resp.data.error {
                    assert_eq!(err.code, "TEST_ERROR");
                    assert_eq!(err.message, "Test error message");
                }
            }
            _ => panic!("Expected CommandResponse"),
        }
    }

    #[test]
    fn test_create_log_message() {
        let log = helpers::create_log_message(
            "cmd-123".to_string(),
            log_levels::INFO.to_string(),
            "Test log message".to_string(),
            None,
        );

        match log {
            ResponseMessage::Log(log_msg) => {
                assert_eq!(log_msg.data.command_id, "cmd-123");
                assert_eq!(log_msg.data.level, log_levels::INFO);
                assert_eq!(log_msg.data.message, "Test log message");
            }
            _ => panic!("Expected Log message"),
        }
    }

    #[test]
    fn test_create_progress_message() {
        let progress = helpers::create_progress_message(
            "cmd-123".to_string(),
            50,
            "pulling".to_string(),
            "Pulling images...".to_string(),
        );

        match progress {
            ResponseMessage::Progress(prog) => {
                assert_eq!(prog.data.command_id, "cmd-123");
                assert_eq!(prog.data.progress, 50);
                assert_eq!(prog.data.stage, "pulling");
            }
            _ => panic!("Expected Progress message"),
        }
    }
}
