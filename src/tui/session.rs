use std::time::Instant;

use super::app::{Confirmation, Selection, Transcript};
use super::chat::{Blocks, Chat};
use super::composer::Composer;
use super::transcript::Kept;

pub struct Session {
    pub chat: Chat,
    pub transcript: Transcript,
    pub composer: Composer,
    pub composer_offset: usize,
    pub kept: Option<Kept>,
    pub selection: Selection,
    pub confirmation: Option<Confirmation>,
    pub idle_since: Option<Instant>,
}

impl Session {
    pub fn new(chat: Chat, blocks: Blocks, draft: String) -> Session {
        let transcript = Transcript { blocks, pinned: true, ..Transcript::default() };
        let (composer, selection) = (Composer::new(draft), Selection::default());
        let (composer_offset, kept, confirmation, idle_since) = (0, None, None, None);
        Session { chat, transcript, composer, composer_offset, kept, selection, confirmation, idle_since }
    }
}
