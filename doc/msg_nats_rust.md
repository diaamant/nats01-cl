# Rust Best Practices

Вот минимальные реализации NATS-клиентов на **Rust** и **Python**, которые используют твои структуры сообщений для обмена через NATS в режиме Request/Reply.

---

## 🦀 Rust: NATS-сервис (исполнитель)

### 📦 `Cargo.toml`

```toml
[dependencies]
async-nats = "0.33"
tokio = { version = "1", features = ["full"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### 🧩 `main.rs`

```rust
use async_nats::connect;
use futures::StreamExt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
enum CommandType {
    Start,
    Stop,
    Status,
}

#[derive(Debug, Deserialize)]
struct CommandPayload {
    segment_time: Option<f64>,
    snd_source: Option<String>,
    snd_byterate: Option<u32>,
    vid_stream: Option<String>,
    vid_byterate: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct CommandMessage {
    task_id: String,
    cmd: CommandType,
    payload: Option<CommandPayload>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum MsgStatus {
    Success,
    Error,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum AppStatus {
    Started,
    Stopped,
    Error,
}

#[derive(Debug, Serialize)]
struct ResponsePayload {
    segment_time: Option<f64>,
    file_path: Option<String>,
    at_started: Option<String>,
    at_stopped: Option<String>,
}

#[derive(Debug, Serialize)]
struct ResponseMessage {
    task_id: String,
    msg_status: MsgStatus,
    app_status: AppStatus,
    payload: ResponsePayload,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = connect("localhost").await?;
    let mut sub = client.subscribe("rec.control".into()).await?;

    while let Some(msg) = sub.next().await {
        let cmd: CommandMessage = serde_json::from_slice(&msg.data)?;
        println!("Получена команда: {:?}", cmd);

        let response = ResponseMessage {
            task_id: cmd.task_id,
            msg_status: MsgStatus::Success,
            app_status: match cmd.cmd {
                CommandType::Start => AppStatus::Started,
                CommandType::Stop => AppStatus::Stopped,
                CommandType::Status => AppStatus::Started,
            },
            payload: ResponsePayload {
                segment_time: Some(300.0),
                file_path: Some("/mnt/rec001.wav".into()),
                at_started: Some("2025-10-15T08:55:00Z".into()),
                at_stopped: match cmd.cmd {
                    CommandType::Stop | CommandType::Status => Some("2025-10-15T09:00:00Z".into()),
                    _ => Some("".into()),
                },
            },
        };

        let reply = serde_json::to_vec(&response)?;
        if let Some(reply_to) = msg.reply {
            client.publish(reply_to, reply.into()).await?;
        }
    }

    Ok(())
}
```

