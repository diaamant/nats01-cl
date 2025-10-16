//! Common test utilities and mock data

#![allow(dead_code)]

use nats01_cl::models::{
    AppStatus, CommandMessage, CommandPayload, CommandType, MsgStatus, ResponseMessage,
    ResponsePayload,
};

/// Create a mock command message for testing
pub fn create_mock_command(
    task_id: &str,
    cmd_type: CommandType,
    payload: Option<CommandPayload>,
) -> CommandMessage {
    CommandMessage {
        task_id: task_id.to_string(),
        cmd: cmd_type,
        payload,
    }
}

/// Create a mock response message for testing
pub fn create_mock_response(
    task_id: &str,
    msg_status: MsgStatus,
    app_status: AppStatus,
    payload: ResponsePayload,
) -> ResponseMessage {
    ResponseMessage {
        task_id: task_id.to_string(),
        msg_status,
        app_status,
        payload,
    }
}

/// Create a mock command payload for testing
pub fn create_mock_payload() -> CommandPayload {
    CommandPayload {
        segment_time: Some(300.0),
        snd_source: Some("test_source".to_string()),
        snd_byterate: Some(96),
        vid_stream: Some("main".to_string()),
        vid_byterate: Some(2000),
    }
}

/// Create a mock response payload for testing
pub fn create_mock_response_payload() -> ResponsePayload {
    ResponsePayload {
        segment_time: Some(300.0),
        file_path: Some("/test/recording.wav".to_string()),
        at_started: Some("2025-10-15T10:00:00Z".to_string()),
        at_stopped: None,
    }
}

/// Test JSON strings for command messages
pub mod test_json {
    pub const START_COMMAND: &str = r#"{
        "task_id": "test_start",
        "cmd": "start",
        "payload": {
            "segment_time": 300.0,
            "snd_source": "pulse_src",
            "snd_byterate": 96,
            "vid_stream": "main",
            "vid_byterate": 2000
        }
    }"#;

    pub const STOP_COMMAND: &str = r#"{
        "task_id": "test_stop",
        "cmd": "stop"
    }"#;

    pub const STATUS_COMMAND: &str = r#"{
        "task_id": "test_status",
        "cmd": "status"
    }"#;

    pub const MINIMAL_COMMAND: &str = r#"{
        "task_id": "minimal",
        "cmd": "start"
    }"#;
}
