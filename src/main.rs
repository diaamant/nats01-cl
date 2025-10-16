//! NATS client application for recording control
//!
//! This application subscribes to NATS messages on the "rec.control" topic
//! and processes recording control commands (start, stop, status).

mod models;

use async_nats::{connect, Client};
use futures::StreamExt;

use models::{
    AppStatus, CommandMessage, CommandType, MsgStatus, ResponseMessage, ResponsePayload,
};

/// NATS server address
const NATS_SERVER: &str = "localhost";

/// Control topic for receiving commands
const CONTROL_TOPIC: &str = "rec.control";

/// Default segment time in seconds
const DEFAULT_SEGMENT_TIME: f64 = 300.0;

/// Default recording file path
const DEFAULT_FILE_PATH: &str = "/mnt/rec001.wav";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Connect to NATS server
    let client = connect(NATS_SERVER).await?;
    println!("Подключено к NATS серверу: {}", NATS_SERVER);

    // Subscribe to control topic
    let mut subscriber = client.subscribe(CONTROL_TOPIC).await?;
    println!("Подписка на топик: {}", CONTROL_TOPIC);

    // Message processing loop
    while let Some(message) = subscriber.next().await {
        if let Err(e) = process_message(&client, message).await {
            eprintln!("Ошибка обработки сообщения: {}", e);
        }
    }

    Ok(())
}

/// Process incoming NATS message and send response
async fn process_message(
    client: &Client,
    message: async_nats::Message,
) -> Result<(), Box<dyn std::error::Error>> {
    // Parse command from message payload
    let command: CommandMessage = serde_json::from_slice(&message.payload)?;
    println!("Получена команда: {:?}", command);

    // Create response based on command
    let response = create_response(command);

    // Serialize and send response if reply_to is present
    if let Some(reply_to) = message.reply {
        let reply_data = serde_json::to_vec(&response)?;
        client.publish(reply_to, reply_data.into()).await?;
        println!("Отправлен ответ для задачи: {}", response.task_id);
    }

    Ok(())
}

/// Create response message based on command
fn create_response(command: CommandMessage) -> ResponseMessage {
    let app_status = determine_app_status(&command.cmd);
    let payload = create_response_payload(&command.cmd);

    ResponseMessage {
        task_id: command.task_id,
        msg_status: MsgStatus::Success,
        app_status,
        payload,
    }
}

/// Determine application status based on command type
fn determine_app_status(cmd_type: &CommandType) -> AppStatus {
    match cmd_type {
        CommandType::Start => AppStatus::Started,
        CommandType::Stop => AppStatus::Stopped,
        CommandType::Status => AppStatus::Started,
    }
}

/// Create response payload with appropriate data
fn create_response_payload(cmd_type: &CommandType) -> ResponsePayload {
    ResponsePayload {
        segment_time: Some(DEFAULT_SEGMENT_TIME),
        file_path: Some(DEFAULT_FILE_PATH.to_string()),
        at_started: Some("2025-10-15T08:55:00Z".to_string()),
        at_stopped: match cmd_type {
            CommandType::Stop | CommandType::Status => {
                Some("2025-10-15T09:00:00Z".to_string())
            }
            CommandType::Start => None,
        },
    }
}
