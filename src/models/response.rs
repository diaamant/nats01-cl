//! Response message structures for sending command results

use serde::{Deserialize, Serialize};

/// Status of the message processing
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum MsgStatus {
    /// Message processed successfully
    Success,
    /// Error occurred during processing
    Error,
}

/// Application status
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum AppStatus {
    /// Recording is running
    Started,
    /// Recording is stopped
    Stopped,
    /// Error state
    Error,
}

/// Response payload containing result data
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ResponsePayload {
    /// Segment time in seconds
    pub segment_time: Option<f64>,
    /// Path to the recorded file
    pub file_path: Option<String>,
    /// Timestamp when recording started
    pub at_started: Option<String>,
    /// Timestamp when recording stopped
    pub at_stopped: Option<String>,
}

/// Main response message structure
#[derive(Debug, Serialize, Deserialize)]
pub struct ResponseMessage {
    /// Task identifier from the command
    pub task_id: String,
    /// Status of message processing
    pub msg_status: MsgStatus,
    /// Current application status
    pub app_status: AppStatus,
    /// Response data
    pub payload: ResponsePayload,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_response_message_serialization() {
        let response = ResponseMessage {
            task_id: "test_response".to_string(),
            msg_status: MsgStatus::Success,
            app_status: AppStatus::Started,
            payload: ResponsePayload {
                segment_time: Some(300.0),
                file_path: Some("/test/path.wav".to_string()),
                at_started: Some("2025-10-15T10:00:00Z".to_string()),
                at_stopped: None,
            },
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"task_id\":\"test_response\""));
        assert!(json.contains("\"msg_status\":\"success\""));
        assert!(json.contains("\"app_status\":\"started\""));
        assert!(json.contains("\"segment_time\":300.0"));
        assert!(json.contains("\"file_path\":\"/test/path.wav\""));
        assert!(json.contains("\"at_started\":\"2025-10-15T10:00:00Z\""));
        assert!(json.contains("\"at_stopped\":null"));
    }

    #[test]
    fn test_response_message_stopped_status() {
        let response = ResponseMessage {
            task_id: "test_stopped".to_string(),
            msg_status: MsgStatus::Success,
            app_status: AppStatus::Stopped,
            payload: ResponsePayload {
                segment_time: Some(300.0),
                file_path: Some("/test/stopped.wav".to_string()),
                at_started: Some("2025-10-15T10:00:00Z".to_string()),
                at_stopped: Some("2025-10-15T10:05:00Z".to_string()),
            },
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"app_status\":\"stopped\""));
        assert!(json.contains("\"at_stopped\":\"2025-10-15T10:05:00Z\""));
    }

    #[test]
    fn test_response_message_error_status() {
        let response = ResponseMessage {
            task_id: "test_error".to_string(),
            msg_status: MsgStatus::Error,
            app_status: AppStatus::Error,
            payload: ResponsePayload {
                segment_time: None,
                file_path: None,
                at_started: None,
                at_stopped: None,
            },
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"msg_status\":\"error\""));
        assert!(json.contains("\"app_status\":\"error\""));
    }

    #[test]
    fn test_response_payload_empty_values() {
        let payload = ResponsePayload {
            segment_time: None,
            file_path: None,
            at_started: None,
            at_stopped: None,
        };

        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("\"segment_time\":null"));
        assert!(json.contains("\"file_path\":null"));
        assert!(json.contains("\"at_started\":null"));
        assert!(json.contains("\"at_stopped\":null"));
    }

    #[test]
    fn test_response_payload_with_empty_string() {
        let payload = ResponsePayload {
            segment_time: Some(0.0),
            file_path: Some("".to_string()),
            at_started: Some("".to_string()),
            at_stopped: Some("".to_string()),
        };

        let json = serde_json::to_string(&payload).unwrap();
        assert!(json.contains("\"segment_time\":0.0"));
        assert!(json.contains("\"file_path\":\"\""));
        assert!(json.contains("\"at_started\":\"\""));
        assert!(json.contains("\"at_stopped\":\"\""));
    }

    #[test]
    fn test_msg_status_variants() {
        // Test all enum variants can be serialized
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
    fn test_app_status_variants() {
        // Test all enum variants can be serialized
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
    fn test_response_message_debug_display() {
        let response = ResponseMessage {
            task_id: "debug_response".to_string(),
            msg_status: MsgStatus::Success,
            app_status: AppStatus::Started,
            payload: ResponsePayload {
                segment_time: Some(123.45),
                file_path: Some("/debug/test.wav".to_string()),
                at_started: Some("2025-10-15T12:34:56Z".to_string()),
                at_stopped: None,
            },
        };

        let debug_str = format!("{:?}", response);
        assert!(debug_str.contains("debug_response"));
        assert!(debug_str.contains("Success"));
        assert!(debug_str.contains("Started"));
        assert!(debug_str.contains("123.45"));
    }
}
