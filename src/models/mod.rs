//! Data models for NATS message handling

pub mod command;
pub mod response;

pub use command::{CommandMessage, CommandPayload, CommandType};
pub use response::{AppStatus, MsgStatus, ResponseMessage, ResponsePayload};
