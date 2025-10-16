//! NATS client application for recording control
//!
//! This application subscribes to NATS messages on the "rec.control" topic
//! and processes recording control commands (start, stop, status).

use async_nats::{connect, Client};
use futures::StreamExt;
use nats01_cl::models::CommandMessage;
use nats01_cl::{create_response, CONTROL_TOPIC, NATS_SERVER};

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
