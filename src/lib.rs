//! NATS client library for recording control
//!
//! This library provides data models and business logic for processing
//! recording control commands via NATS messaging.

pub mod models;

use models::{AppStatus, CommandMessage, CommandType, MsgStatus, ResponseMessage, ResponsePayload};

/// NATS server address
pub const NATS_SERVER: &str = "localhost";

/// Control topic for receiving commands
pub const CONTROL_TOPIC: &str = "rec.control";

/// Default segment time in seconds
pub const DEFAULT_SEGMENT_TIME: f64 = 300.0;

/// Default recording file path
pub const DEFAULT_FILE_PATH: &str = "/mnt/rec001.wav";

/// Determine application status based on command type
pub fn determine_app_status(cmd_type: &CommandType) -> AppStatus {
    match cmd_type {
        CommandType::Start => AppStatus::Started,
        CommandType::Stop => AppStatus::Stopped,
        CommandType::Status => AppStatus::Started,
    }
}

/// Create response payload with appropriate data
pub fn create_response_payload(cmd_type: &CommandType) -> ResponsePayload {
    ResponsePayload {
        segment_time: Some(DEFAULT_SEGMENT_TIME),
        file_path: Some(DEFAULT_FILE_PATH.to_string()),
        at_started: Some("2025-10-15T08:55:00Z".to_string()),
        at_stopped: match cmd_type {
            CommandType::Stop | CommandType::Status => Some("2025-10-15T09:00:00Z".to_string()),
            CommandType::Start => None,
        },
    }
}

/// Create response message based on command
pub fn create_response(command: CommandMessage) -> ResponseMessage {
    let app_status = determine_app_status(&command.cmd);
    let payload = create_response_payload(&command.cmd);

    ResponseMessage {
        task_id: command.task_id,
        msg_status: MsgStatus::Success,
        app_status,
        payload,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_constants_values() {
        assert_eq!(NATS_SERVER, "localhost");
        assert_eq!(CONTROL_TOPIC, "rec.control");
        assert_eq!(DEFAULT_SEGMENT_TIME, 300.0);
        assert_eq!(DEFAULT_FILE_PATH, "/mnt/rec001.wav");
    }

    #[test]
    fn test_determine_app_status_all_types() {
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
    fn test_create_response_payload_timestamps() {
        let start_payload = create_response_payload(&CommandType::Start);
        assert_eq!(start_payload.at_stopped, None);

        let stop_payload = create_response_payload(&CommandType::Stop);
        assert_eq!(
            stop_payload.at_stopped,
            Some("2025-10-15T09:00:00Z".to_string())
        );

        let status_payload = create_response_payload(&CommandType::Status);
        assert_eq!(
            status_payload.at_stopped,
            Some("2025-10-15T09:00:00Z".to_string())
        );
    }

    #[test]
    fn test_create_response_complete() {
        let command = CommandMessage {
            task_id: "lib_test".to_string(),
            cmd: CommandType::Start,
            payload: None,
        };

        let response = create_response(command);

        assert_eq!(response.task_id, "lib_test");
        assert_eq!(response.msg_status, MsgStatus::Success);
        assert_eq!(response.app_status, AppStatus::Started);
        assert_eq!(response.payload.segment_time, Some(DEFAULT_SEGMENT_TIME));
        assert_eq!(
            response.payload.file_path,
            Some(DEFAULT_FILE_PATH.to_string())
        );
    }
}
