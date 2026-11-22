use serde_json::{Value, json};

use super::{Conversation, Said};
use crate::chat::{Message, Role};

fn role(from: &str) -> Option<Role> {
    match from {
        "human" | "user" => Some(Role::Player),
        "gpt" | "assistant" | "model" => Some(Role::Narrator),
        "system" => Some(Role::System),
        _ => None,
    }
}

pub(super) fn write(messages: &[&Message]) -> String {
    let conversations: Vec<Value> = (messages.iter())
        .map(|said| json!({"from": said.role.pick(["human", "gpt", "system"]), "value": said.content.as_str()}))
        .collect();
    serde_json::to_string_pretty(&json!({"conversations": conversations})).expect("a JSON value serializes")
}

pub(super) fn read(value: &Value) -> Option<Vec<Conversation>> {
    match value {
        Value::Object(_) => Some(vec![conversation(value)?]),
        Value::Array(conversations) if !conversations.is_empty() => conversations.iter().map(conversation).collect(),
        _ => None,
    }
}

fn conversation(value: &Value) -> Option<Conversation> {
    let mut entries = Vec::new();
    for entry in value.get("conversations")?.as_array()? {
        let Some(role) = role(entry.get("from")?.as_str()?) else {
            continue;
        };
        let content = entry.get("value")?.as_str()?.to_owned();
        entries.push(Said { role, content });
    }
    Some(Conversation(entries))
}
