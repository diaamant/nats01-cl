//! Tests for JSON serialization and deserialization

use nats01_cl::models::{
    AppStatus, CommandMessage, CommandType, MsgStatus, ResponseMessage, ResponsePayload,
};
use serde_json;

mod common;

#[test]
fn test_command_deserialization_from_json() {
    let json = common::test_json::START_COMMAND;
    let command: CommandMessage = serde_json::from_str(json).unwrap();

    assert_eq!(command.task_id, "test_start");
    assert!(matches!(command.cmd, CommandType::Start));
    assert!(command.payload.is_some());

    let payload = command.payload.unwrap();
    assert_eq!(payload.segment_time, Some(300.0));
    assert_eq!(payload.snd_source, Some("pulse_src".to_string()));
}

#[test]
fn test_stop_command_deserialization() {
    let json = common::test_json::STOP_COMMAND;
    let command: CommandMessage = serde_json::from_str(json).unwrap();

    assert_eq!(command.task_id, "test_stop");
    assert!(matches!(command.cmd, CommandType::Stop));
    assert!(command.payload.is_none());
}

#[test]
fn test_status_command_deserialization() {
    let json = common::test_json::STATUS_COMMAND;
    let command: CommandMessage = serde_json::from_str(json).unwrap();

    assert_eq!(command.task_id, "test_status");
    assert!(matches!(command.cmd, CommandType::Status));
}

#[test]
fn test_response_serialization() {
    let response = ResponseMessage {
        task_id: "test_serialize".to_string(),
        msg_status: MsgStatus::Success,
        app_status: AppStatus::Started,
        payload: ResponsePayload {
            segment_time: Some(300.0),
            file_path: Some("/test/file.wav".to_string()),
            at_started: Some("2025-10-15T10:00:00Z".to_string()),
            at_stopped: None,
        },
    };

    let json = serde_json::to_string(&response).unwrap();

    assert!(json.contains("\"task_id\":\"test_serialize\""));
    assert!(json.contains("\"msg_status\":\"success\""));
    assert!(json.contains("\"app_status\":\"started\""));
    assert!(json.contains("\"segment_time\":300.0"));
}

#[test]
fn test_response_serialization_pretty() {
    let response = common::create_mock_response(
        "pretty_test",
        MsgStatus::Success,
        AppStatus::Stopped,
        common::create_mock_response_payload(),
    );

    let json = serde_json::to_string_pretty(&response).unwrap();

    assert!(json.contains("\"task_id\": \"pretty_test\""));
    assert!(json.contains("\"msg_status\": \"success\""));
    assert!(json.contains("\"app_status\": \"stopped\""));
}

#[test]
fn test_json_roundtrip_command() {
    let original_command = common::create_mock_command(
        "roundtrip",
        CommandType::Start,
        Some(common::create_mock_payload()),
    );

    let json = serde_json::to_string(&original_command).unwrap();
    let parsed_command: CommandMessage = serde_json::from_str(&json).unwrap();

    assert_eq!(original_command.task_id, parsed_command.task_id);
    assert_eq!(original_command.cmd, parsed_command.cmd);
    assert!(parsed_command.payload.is_some());
}

#[test]
fn test_json_roundtrip_response() {
    let original_response = common::create_mock_response(
        "roundtrip_response",
        MsgStatus::Success,
        AppStatus::Started,
        common::create_mock_response_payload(),
    );

    let json = serde_json::to_string(&original_response).unwrap();
    let parsed_response: ResponseMessage = serde_json::from_str(&json).unwrap();

    assert_eq!(original_response.task_id, parsed_response.task_id);
    assert_eq!(original_response.msg_status, parsed_response.msg_status);
    assert_eq!(original_response.app_status, parsed_response.app_status);
    assert_eq!(
        original_response.payload.segment_time,
        parsed_response.payload.segment_time
    );
}

#[test]
fn test_command_type_serialization() {
    assert_eq!(
        serde_json::to_string(&CommandType::Start).unwrap(),
        "\"start\""
    );
    assert_eq!(
        serde_json::to_string(&CommandType::Stop).unwrap(),
        "\"stop\""
    );
    assert_eq!(
        serde_json::to_string(&CommandType::Status).unwrap(),
        "\"status\""
    );
}

#[test]
fn test_msg_status_serialization() {
    assert_eq!(
        serde_json::to_string(&MsgStatus::Success).unwrap(),
        "\"success\""
    );
    assert_eq!(
        serde_json::to_string(&MsgStatus::Error).unwrap(),
        "\"error\""
    );
}

#[test]
fn test_app_status_serialization() {
    assert_eq!(
        serde_json::to_string(&AppStatus::Started).unwrap(),
        "\"started\""
    );
    assert_eq!(
        serde_json::to_string(&AppStatus::Stopped).unwrap(),
        "\"stopped\""
    );
    assert_eq!(
        serde_json::to_string(&AppStatus::Error).unwrap(),
        "\"error\""
    );
}

#[test]
fn test_invalid_command_type_deserialization() {
    let invalid_json = r#"{"task_id": "test", "cmd": "invalid_command"}"#;
    let result: Result<CommandMessage, _> = serde_json::from_str(invalid_json);
    assert!(result.is_err());
}

#[test]
fn test_missing_required_field() {
    let invalid_json = r#"{"task_id": "test"}"#; // Missing 'cmd' field
    let result: Result<CommandMessage, _> = serde_json::from_str(invalid_json);
    assert!(result.is_err());
}

#[test]
fn test_null_payload_fields() {
    let json_with_nulls = r#"{
        "task_id": "null_test",
        "cmd": "start",
        "payload": {
            "segment_time": null,
            "snd_source": null,
            "snd_byterate": null,
            "vid_stream": null,
            "vid_byterate": null
        }
    }"#;

    let command: CommandMessage = serde_json::from_str(json_with_nulls).unwrap();
    assert!(command.payload.is_some());

    let payload = command.payload.unwrap();
    assert_eq!(payload.segment_time, None);
    assert_eq!(payload.snd_source, None);
    assert_eq!(payload.snd_byterate, None);
}

#[test]
fn test_response_with_empty_strings() {
    let response = ResponseMessage {
        task_id: "".to_string(),
        msg_status: MsgStatus::Success,
        app_status: AppStatus::Started,
        payload: ResponsePayload {
            segment_time: Some(0.0),
            file_path: Some("".to_string()),
            at_started: Some("".to_string()),
            at_stopped: Some("".to_string()),
        },
    };

    let json = serde_json::to_string(&response).unwrap();
    let parsed: ResponseMessage = serde_json::from_str(&json).unwrap();

    assert_eq!(parsed.task_id, "");
    assert_eq!(parsed.payload.file_path, Some("".to_string()));
}
