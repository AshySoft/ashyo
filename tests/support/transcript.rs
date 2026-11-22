#![allow(dead_code)]

use std::sync::Arc;

use ashyo::chat::{Chat, Message, Role, SYSTEM_NAME, Source, Turn};
use uuid::Uuid;

pub const SYSTEM_PROMPT: &str = "You are a concise, imaginative storyteller.\nKeep replies under three sentences.";

pub fn model_message(chat: &Chat, content: &str) -> Message {
    let mut message = Message::model(chat);
    message.content = Arc::new(content.into());
    message
}

pub fn turn(message: Message) -> Turn {
    Turn::with_source(message, &Source::default())
}

pub fn add_turn(chat: &mut Chat, message: impl FnOnce(&Chat) -> Message) -> Uuid {
    let message = message(chat);
    let id = message.id;
    chat.register_turn(turn(message));
    id
}

pub fn add_player_turn(chat: &mut Chat, content: &str) -> Uuid {
    add_turn(chat, |chat| Message::human(chat, content.to_owned()))
}

pub fn add_model_turn(chat: &mut Chat, content: &str) -> Uuid {
    add_turn(chat, |chat| model_message(chat, content))
}

pub fn add_system_turn(chat: &mut Chat, content: &str) -> Uuid {
    add_turn(chat, |_| Message::with_participant(Role::System, SYSTEM_NAME, content.to_owned(), &Source::default()))
}

pub fn tail_turn_id(chat: &Chat) -> Uuid {
    chat.turns.last().unwrap().id
}

pub fn populate_standard_transcript(chat: &mut Chat) {
    add_player_turn(chat, "Hello there. How are you today?");
    add_model_turn(chat, "I'm doing well, thank you! How can I help?  \n");
    add_player_turn(chat, "Tell me a story about a naïve café — with an émoji 😀.");
    add_model_turn(chat, "Once upon a time, a café opened at dawn.\nIts first customer was the sunrise itself.");
}

pub fn populate_greeting_first_transcript(chat: &mut Chat) {
    add_model_turn(chat, "Welcome, traveler. The fire is warm.");
    add_player_turn(chat, "Thank you. May I sit?");
    add_model_turn(chat, "Of course. Rest your feet.");
}

pub fn populate_past_participant_transcript(chat: &mut Chat) {
    add_turn(chat, |chat| {
        let mut message = Message::human(chat, "The road forks ahead.".to_owned());
        message.participant = "Wanderer".into();
        message
    });
    add_turn(chat, |chat| {
        let mut message = model_message(chat, "Take the left path, past the old mill.");
        message.participant = "Nyx".into();
        message
    });
    add_player_turn(chat, "And after the mill?");
    add_model_turn(chat, "A stone bridge, then the village.");
}

pub fn populate_long_transcript(chat: &mut Chat, pairs: usize) {
    for index in 1..=pairs {
        add_player_turn(chat, &format!("Question {index} about the road past the old mill."));
        add_model_turn(chat, &format!("Answer {index}: it climbs toward the quiet village."));
    }
    add_player_turn(chat, "And what lies beyond the village?");
}
