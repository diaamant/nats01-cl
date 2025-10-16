//! Command message structures for receiving control commands

use serde::{Deserialize, Serialize};

/// Type of command to execute
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum CommandType {
    /// Start recording
    Start,
    /// Stop recording
    Stop,
    /// Get current status
    Status,
}

/// Payload containing command parameters
#[derive(Debug, Serialize, Deserialize, Clone)]
#[allow(dead_code)]
pub struct CommandPayload {
    /// Segment time in seconds
    pub segment_time: Option<f64>,
    /// Sound source path or identifier
    pub snd_source: Option<String>,
    /// Sound bitrate
    pub snd_byterate: Option<u32>,
    /// Video stream path or identifier
    pub vid_stream: Option<String>,
    /// Video bitrate
    pub vid_byterate: Option<u32>,
}

/// Main command message structure
#[derive(Debug, Serialize, Deserialize)]
#[allow(dead_code)]
pub struct CommandMessage {
    /// Unique task identifier
    pub task_id: String,
    /// Command type to execute
    pub cmd: CommandType,
    /// Optional command parameters
    pub payload: Option<CommandPayload>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_command_type_deserialization() {
        let json_start = r#"{"task_id": "test1", "cmd": "start"}"#;
        let cmd: CommandMessage = serde_json::from_str(json_start).unwrap();
        assert_eq!(cmd.task_id, "test1");
        assert!(matches!(cmd.cmd, CommandType::Start));

        let json_stop = r#"{"task_id": "test2", "cmd": "stop"}"#;
        let cmd: CommandMessage = serde_json::from_str(json_stop).unwrap();
        assert_eq!(cmd.task_id, "test2");
        assert!(matches!(cmd.cmd, CommandType::Stop));

        let json_status = r#"{"task_id": "test3", "cmd": "status"}"#;
        let cmd: CommandMessage = serde_json::from_str(json_status).unwrap();
        assert_eq!(cmd.task_id, "test3");
        assert!(matches!(cmd.cmd, CommandType::Status));
    }

    #[test]
    fn test_command_message_with_payload() {
        let json_with_payload = r#"{
            "task_id": "test_payload",
            "cmd": "start",
            "payload": {
                "segment_time": 300.0,
                "snd_source": "test_source",
                "snd_byterate": 96,
                "vid_stream": "main",
                "vid_byterate": 2000
            }
        }"#;

        let cmd: CommandMessage = serde_json::from_str(json_with_payload).unwrap();
        assert_eq!(cmd.task_id, "test_payload");
        assert!(matches!(cmd.cmd, CommandType::Start));

        let payload = cmd.payload.unwrap();
        assert_eq!(payload.segment_time, Some(300.0));
        assert_eq!(payload.snd_source, Some("test_source".to_string()));
        assert_eq!(payload.snd_byterate, Some(96));
        assert_eq!(payload.vid_stream, Some("main".to_string()));
        assert_eq!(payload.vid_byterate, Some(2000));
    }

    #[test]
    fn test_command_message_without_payload() {
        let json_minimal = r#"{"task_id": "test_minimal", "cmd": "status"}"#;

        let cmd: CommandMessage = serde_json::from_str(json_minimal).unwrap();
        assert_eq!(cmd.task_id, "test_minimal");
        assert!(matches!(cmd.cmd, CommandType::Status));
        assert!(cmd.payload.is_none());
    }

    #[test]
    fn test_command_payload_partial_data() {
        let json_partial = r#"{
            "task_id": "test_partial",
            "cmd": "start",
            "payload": {
                "segment_time": 150.0,
                "snd_source": "partial_source"
            }
        }"#;

        let cmd: CommandMessage = serde_json::from_str(json_partial).unwrap();
        let payload = cmd.payload.unwrap();

        assert_eq!(payload.segment_time, Some(150.0));
        assert_eq!(payload.snd_source, Some("partial_source".to_string()));
        assert_eq!(payload.snd_byterate, None);
        assert_eq!(payload.vid_stream, None);
        assert_eq!(payload.vid_byterate, None);
    }

    #[test]
    fn test_command_debug_display() {
        let cmd = CommandMessage {
            task_id: "debug_test".to_string(),
            cmd: CommandType::Start,
            payload: None,
        };

        let debug_str = format!("{:?}", cmd);
        assert!(debug_str.contains("debug_test"));
        assert!(debug_str.contains("Start"));
    }
}
