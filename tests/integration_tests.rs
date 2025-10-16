//! Integration tests for the NATS client application

use nats01_cl::models::{AppStatus, CommandMessage, CommandType, MsgStatus};
use nats01_cl::{create_response, create_response_payload, determine_app_status};

mod common;

#[test]
fn test_determine_app_status() {
    assert_eq!(
        determine_app_status(&CommandType::Start),
        AppStatus::Started
    );
    assert_eq!(determine_app_status(&CommandType::Stop), AppStatus::Stopped);
    assert_eq!(
        determine_app_status(&CommandType::Status),
        AppStatus::Started
    );
}

#[test]
fn test_create_response_payload_for_start() {
    let payload = create_response_payload(&CommandType::Start);

    assert_eq!(payload.segment_time, Some(300.0));
    assert_eq!(payload.file_path, Some("/mnt/rec001.wav".to_string()));
    assert_eq!(payload.at_started, Some("2025-10-15T08:55:00Z".to_string()));
    assert_eq!(payload.at_stopped, None);
}

#[test]
fn test_create_response_payload_for_stop() {
    let payload = create_response_payload(&CommandType::Stop);

    assert_eq!(payload.segment_time, Some(300.0));
    assert_eq!(payload.file_path, Some("/mnt/rec001.wav".to_string()));
    assert_eq!(payload.at_started, Some("2025-10-15T08:55:00Z".to_string()));
    assert_eq!(payload.at_stopped, Some("2025-10-15T09:00:00Z".to_string()));
}

#[test]
fn test_create_response_payload_for_status() {
    let payload = create_response_payload(&CommandType::Status);

    assert_eq!(payload.at_stopped, Some("2025-10-15T09:00:00Z".to_string()));
}

#[test]
fn test_create_response_function() {
    let command = common::create_mock_command("test_response", CommandType::Start, None);
    let response = create_response(command);

    assert_eq!(response.task_id, "test_response");
    assert_eq!(response.msg_status, MsgStatus::Success);
    assert_eq!(response.app_status, AppStatus::Started);
    assert_eq!(response.payload.segment_time, Some(300.0));
    assert_eq!(
        response.payload.file_path,
        Some("/mnt/rec001.wav".to_string())
    );
}

#[test]
fn test_create_response_for_all_command_types() {
    let commands = vec![
        (CommandType::Start, AppStatus::Started, None),
        (
            CommandType::Stop,
            AppStatus::Stopped,
            Some("2025-10-15T09:00:00Z".to_string()),
        ),
        (
            CommandType::Status,
            AppStatus::Started,
            Some("2025-10-15T09:00:00Z".to_string()),
        ),
    ];

    for (cmd_type, expected_app_status, expected_at_stopped) in commands {
        let command = common::create_mock_command("test_cmd", cmd_type, None);
        let response = create_response(command);

        assert_eq!(response.msg_status, MsgStatus::Success);
        assert_eq!(response.app_status, expected_app_status);
        assert_eq!(response.payload.at_stopped, expected_at_stopped);
    }
}

#[test]
fn test_response_with_command_payload() {
    let command = CommandMessage {
        task_id: "payload_test".to_string(),
        cmd: CommandType::Start,
        payload: Some(common::create_mock_payload()),
    };

    let response = create_response(command);

    assert_eq!(response.task_id, "payload_test");
    assert_eq!(response.msg_status, MsgStatus::Success);
    assert_eq!(response.app_status, AppStatus::Started);
}

#[test]
fn test_constants() {
    use nats01_cl::{CONTROL_TOPIC, DEFAULT_FILE_PATH, DEFAULT_SEGMENT_TIME, NATS_SERVER};

    assert_eq!(NATS_SERVER, "localhost");
    assert_eq!(CONTROL_TOPIC, "rec.control");
    assert_eq!(DEFAULT_SEGMENT_TIME, 300.0);
    assert_eq!(DEFAULT_FILE_PATH, "/mnt/rec001.wav");
}

#[test]
fn test_response_task_id_preservation() {
    let task_ids = vec!["task1", "task2", "special-task-123", "тестовая_задача"];

    for task_id in task_ids {
        let command = common::create_mock_command(task_id, CommandType::Start, None);
        let response = create_response(command);

        assert_eq!(response.task_id, task_id);
    }
}
