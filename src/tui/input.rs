use std::collections::BTreeSet;
use std::ops::Range;
use std::time::Duration;

use ashyo::chat::INPUT_LIMIT;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use uuid::Uuid;

use super::app::{Act, Action, App, Capture, Command, Confirmation, Drag, End, Failure, Outcome, Pointed, Selection};
use super::board::Board;
use super::chat::{Edit, Rows};
use super::clipboard;
use super::commands::{
    CHAT, CLOSE, COMMANDS, COPY, DELETE, FORK, HIDE, INSPECT, LIBRARY, LOG, MODEL, MOVE, NEW, QUIT, RENAME, SEND,
    SETTINGS, UNHIDE, Unnumbered, lookup, message_numbers, number, sent_from,
};
use super::completion::Dock;
use super::composer::Composer;
use super::editor::{EditKind, Editing, Grid, copying, line_breaks};
use super::field::Target;
use super::format::{self, clusters};
use super::markdown::Fenced;
use super::popup::Popup;
use super::scroll::WHEEL_STEP;
use super::session::Session;
use super::surface::Surface;

pub const NO_CHAT: &str = "no chat is shown";

pub const OPENING: &str = "the chat is still opening";

pub const FORKING: &str = "the fork is still opening";

pub const NOTHING_TO_COPY: &str = "The chat has no messages to copy.";

pub const SAVING: &str = "the chat is still saving; try again in a moment";

const DOUBLE_ESCAPE: Duration = Duration::from_millis(300);

fn control(key: &KeyEvent, c: char) -> bool {
    key.code == KeyCode::Char(c)
        && key.modifiers.contains(KeyModifiers::CONTROL)
        && !key.modifiers.contains(KeyModifiers::ALT)
}

fn plain(key: &KeyEvent, code: KeyCode) -> bool {
    key.code == code && key.modifiers.is_empty()
}

fn byte_after(text: &str, column: usize) -> usize {
    let mut taken = 0;
    for (cluster, cluster_width) in clusters(text) {
        if taken >= column {
            return cluster.start;
        }
        taken += cluster_width;
    }
    text.len()
}

fn fenced(text: &str, (fences, hidden): (&[Fenced], &[Range<usize>]), from: usize, to: usize) -> Option<String> {
    let (mut said, mut at) = (String::new(), from);
    for hide in hidden.iter().filter(|hide| hide.start < to && from < hide.end) {
        said.push_str(text.get(at..hide.start.max(at))?);
        let (rest, blank) = (text.get(hide.end..)?, said.ends_with('\n') && said.lines().next_back() == Some(""));
        at = text.len() - rest.strip_prefix('\n').or(rest.strip_prefix("\r\n")).filter(|_| blank).unwrap_or(rest).len();
    }
    said.push_str(text.get(at.min(to)..to)?);
    for fence in fences {
        let (open, code) = (fence.open.end, &fence.code);
        let starts = (open..=code.end).contains(&from);
        let ends = (open + 1..=code.end).contains(&to);
        let whole = starts && from <= code.start && to == code.end;
        if let Some(line) = text.get(fence.open.clone())
            && starts
            && (whole || to > code.end)
        {
            said = format!("{line}\n{said}");
        }
        if let Some(line) = text.get(fence.close.clone())
            && ends
            && (whole || from < open)
        {
            said = format!("{said}\n{line}");
        }
    }
    Some(said)
}

fn usage_hinted(name: &str) -> Failure {
    let hint = lookup(COMMANDS, name).and_then(|command| command.argument).unwrap_or_default();
    Failure::refusal(format!("usage: {name} {hint}"))
}

impl App {
    pub fn handle_input(&mut self, event: Event) {
        if let Event::FocusGained | Event::FocusLost = event {
            self.terminal_focused = event == Event::FocusGained;
            return;
        }
        if let Event::Mouse(mouse) = event {
            self.pointer = Some(Position::new(mouse.column, mouse.row));
            if mouse.kind == MouseEventKind::Moved {
                return;
            }
        }
        if !self.saving.is_empty() {
            return;
        }
        self.settle();
        match event {
            Event::Key(key) if key.kind == KeyEventKind::Press => self.handle_key(key),
            Event::Mouse(mouse) => self.handle_mouse(mouse),
            Event::Paste(text) if !self.too_small() => self.paste(&text),
            Event::Resize(columns, rows) => self.resize((columns, rows)),
            _ => {}
        }
        self.shown.iter_mut().for_each(|session| session.kept = None);
    }

    pub fn takes_clipboard(&self) -> bool {
        self.saving.is_empty()
            && !self.too_small()
            && !self.quit_prompt
            && self.search.is_none()
            && self.boxes.last().map_or_else(|| self.confirmation().is_none(), |surface| surface.reads_clipboard())
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        self.shown.iter_mut().for_each(|session| session.kept = None);
        let doubled = self.escaped.take().is_some_and(|at| self.now().saturating_duration_since(at) <= DOUBLE_ESCAPE);
        if self.capture_key(&key) || self.too_small() {
            return;
        }
        self.dismiss_notice();
        if self.quit_prompt {
            return self.quit_prompt_key(key);
        }
        if control(&key, 'q') {
            return if self.live().is_some() { self.perform(Action::Stop) } else { self.quit() };
        }
        if key.code == KeyCode::Char('v') && key.modifiers == KeyModifiers::ALT && self.boxes.is_empty() {
            return self.flip_verbose();
        }
        if self.selection_key(&key) {
            return;
        }
        if self.search.is_some() {
            return self.search_key(key);
        }
        if !self.boxes.is_empty() {
            if control(&key, 'v') && self.takes_clipboard() {
                return self.paste_key();
            }
            return self.box_key(key);
        }
        if self.dock_key(&key) {
            return;
        }
        if self.confirmation().is_some() {
            return self.confirmation_key(key);
        }
        let (chord, composing) = (key.modifiers == KeyModifiers::CONTROL, !self.edit_focused());
        match key.code {
            KeyCode::PageUp | KeyCode::PageDown if key.modifiers.is_empty() => {
                return self.page(key.code == KeyCode::PageUp);
            }
            KeyCode::Home | KeyCode::End if chord && composing => {
                return self.scroll_end(key.code == KeyCode::Home);
            }
            _ => {}
        }
        if !composing && self.edit_key(&key) {
            return;
        }
        if control(&key, 'v') {
            return self.paste_key();
        }
        if control(&key, 'f') {
            return self.open_search();
        }
        if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::ALT {
            return self.open_picker();
        }
        if control(&key, 's') {
            return self.perform(Action::OpenSettings);
        }
        if control(&key, 'l') {
            return self.perform(Action::OpenLogs);
        }
        if key.code == KeyCode::Char('l') && key.modifiers == KeyModifiers::ALT {
            return self.perform(Action::OpenLibrary);
        }
        if key.code == KeyCode::Char('w') && key.modifiers == KeyModifiers::ALT {
            return self.perform(Action::CloseChat);
        }
        if key.modifiers == KeyModifiers::ALT && composing {
            match key.code {
                KeyCode::Char('m') => return self.perform(Action::PickModel(Target::Connection("model"))),
                KeyCode::Char('n') => return self.perform(Action::CreateChat),
                _ => {}
            }
        }
        if !composing {
            return;
        }
        if plain(&key, KeyCode::Esc) {
            return self.escape(doubled);
        }
        self.composer_key(key);
    }

    fn capture_key(&mut self, key: &KeyEvent) -> bool {
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match self.capture.take() {
            Some(Capture::Asked) if alt && key.code == KeyCode::Char(']') => {
                self.capture = Some(Capture::Arriving(String::new()));
                true
            }
            Some(Capture::Arriving(reply)) if control(key, 'g') || (alt && key.code == KeyCode::Char('\\')) => {
                if let Some(text) = clipboard::answer(&reply) {
                    self.paste(&text);
                }
                true
            }
            Some(Capture::Arriving(mut reply)) => match key.code {
                KeyCode::Char(c) if !alt && !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    reply.push(c);
                    self.capture = Some(Capture::Arriving(reply));
                    true
                }
                _ => false,
            },
            _ => false,
        }
    }

    fn quit_prompt_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('y') if key.modifiers.is_empty() => self.leave(),
            KeyCode::Char('n') | KeyCode::Esc if key.modifiers.is_empty() => self.quit_prompt = false,
            _ => {}
        }
    }

    pub fn selected_text(&self) -> Option<&str> {
        match self.boxes.last() {
            Some(surface) => surface.text(),
            None if self.search.is_some() => None,
            None if self.edit_focused() => self.chat()?.edit.as_ref()?.field.editor.selected_text(),
            None => self.composer()?.editor.selected_text(),
        }
    }

    fn field_mut(&mut self) -> Option<&mut Composer> {
        let Session { chat, transcript, composer, .. } = self.shown.as_mut()?;
        if let Some(edit) = chat.edit.as_mut().filter(|edit| edit.focused) {
            transcript.follow = true;
            return Some(&mut edit.field);
        }
        Some(composer)
    }

    fn transcript_text(&self) -> String {
        let Some((Session { chat, transcript, .. }, (start, end))) =
            self.shown.as_ref().and_then(|session| Some((session, session.selection_bounds()?)))
        else {
            return String::new();
        };
        let blocks = &transcript.blocks;
        let look = self.look();
        let built: Vec<Rows> = (start.0..=end.0).map(|at| chat.block_rows(&blocks.list()[at], &look)).collect();
        let mut slices: Vec<(usize, usize, usize, usize)> = Vec::new();
        for (block, rows) in built.iter().enumerate() {
            for (row, each) in rows.drawn.iter().enumerate() {
                let spot = (start.0 + block, row);
                let (first, last) = (spot == (start.0, start.1), spot == (end.0, end.1));
                let Some(source) =
                    each.source.as_ref().filter(|_| ((start.0, start.1)..=(end.0, end.1)).contains(&spot))
                else {
                    continue;
                };
                let (from, to) = match &source.rendered {
                    None => {
                        let text = &rows.texts[source.text][source.range.clone()];
                        let from = if first { format::fitting(text, start.2.saturating_sub(source.indent)) } else { 0 };
                        let to =
                            if last { byte_after(text, (end.2 + 1).saturating_sub(source.indent)) } else { text.len() };
                        (source.range.start + from, source.range.start + to.max(from))
                    }
                    Some(rendered) => {
                        let range = &source.range;
                        let from = match start.2.checked_sub(source.indent) {
                            Some(column @ 1..) if first => rendered.at(column).map_or(range.end, |said| said.start),
                            _ => range.start,
                        };
                        let to = match end.2.checked_sub(source.indent) {
                            _ if !last => range.end,
                            Some(column) => rendered.at(column).map_or(range.end, |said| said.end),
                            None => range.start,
                        };
                        (from, to.max(from))
                    }
                };
                match slices.last_mut() {
                    Some((at, text, _, kept)) if (*at, *text) == (block, source.text) => *kept = (*kept).max(to),
                    _ => slices.push((block, source.text, from, to)),
                }
            }
        }
        (slices.iter())
            .filter_map(|&(block, text, from, to)| {
                let rows = &built[block];
                fenced(&rows.texts[text], (&rows.fences[text], &rows.hidden[text]), from, to)
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    fn clear_selection(&mut self) {
        if let Some(surface) = self.boxes.last_mut() {
            surface.clear_selection();
        } else if let Some(Session { chat, selection, composer, .. }) = &mut self.shown {
            *selection = Selection::default();
            chat.edit.iter_mut().for_each(|edit| edit.field.editor.clear_selection());
            composer.editor.clear_selection();
        }
    }

    fn copy(&mut self) {
        if let Some(text) = self.selected_text().map(str::to_owned) {
            self.copy_out(&text);
        }
        self.clear_selection();
    }

    fn selection_key(&mut self, key: &KeyEvent) -> bool {
        if self.selected_text().is_none() {
            return false;
        }
        if plain(key, KeyCode::Esc) && self.search.is_none() && !self.boxes.is_empty() {
            self.clear_selection();
            return true;
        }
        if copying(key) {
            self.copy();
            return true;
        }
        let cut =
            (self.boxes.last_mut().filter(|_| control(key, 'x'))).and_then(Surface::board_mut).and_then(Board::cut);
        if let Some(text) = cut {
            self.copy_out(&text);
            return true;
        }
        if control(key, 'x') && self.boxes.is_empty() {
            let text = self.selected_text().unwrap_or_default().to_owned();
            self.copy_out(&text);
            if let Some(field) = self.field_mut() {
                field.edit(EditKind::Other, |editor| {
                    editor.delete_selection();
                });
            }
            if let Some(session) = &mut self.shown {
                session.selection = Selection::default();
            }
            self.derive_dock();
            return true;
        }
        false
    }

    fn box_key(&mut self, key: KeyEvent) {
        let window = self.box_content();
        let command = self.boxes.last_mut().map_or(Command::None, |surface| surface.handle_key(key, window));
        self.run(command);
    }

    pub fn frame_area(&self) -> Rect {
        Rect::new(0, 0, self.size.0, self.size.1)
    }

    fn dock_key(&mut self, key: &KeyEvent) -> bool {
        let visible = usize::from(self.layout.dock).max(1);
        let Some(dock) = &mut self.dock else {
            return false;
        };
        if !key.modifiers.is_empty() {
            return false;
        }
        match key.code {
            KeyCode::Up => dock.step(-1),
            KeyCode::Down => dock.step(1),
            KeyCode::PageUp => dock.scroll(-(visible as isize), visible),
            KeyCode::PageDown => dock.scroll(visible as isize, visible),
            KeyCode::Tab => {
                let text = dock.accepted();
                self.put_composer(text);
                self.derive_dock();
            }
            KeyCode::Enter => {
                let text = dock.accepted();
                self.put_composer(text);
                self.submit();
            }
            KeyCode::Esc => self.dock = None,
            _ => return false,
        }
        true
    }

    fn put_composer(&mut self, text: String) {
        if let Some(composer) = self.composer_mut() {
            composer.edit(EditKind::Other, |editor| {
                let end = text.len();
                editor.set(text, end);
            });
        }
    }

    fn composer_text(&self) -> String {
        self.composer().map(|composer| composer.text().to_owned()).unwrap_or_default()
    }

    fn derive_dock(&mut self) {
        let shown = self.shown.as_ref().filter(|_| !self.edit_focused());
        self.dock = shown.and_then(|session| Dock::derive(session.composer.text(), session.chat.inspector));
    }

    fn history_key(&mut self, up: bool) -> bool {
        let text = self.composer_text();
        if self.recall.as_ref().is_none_or(|(_, recalled)| *recalled != text) {
            self.recall = None;
            if !text.is_empty() {
                return false;
            }
        }
        let index = self.recall.as_ref().map(|(index, _)| *index);
        match (up, index) {
            (true, _) => return self.recall_entry(index.map_or(0, |index| index + 1)) || index.is_some(),
            (false, None) => return false,
            (false, Some(0)) => {
                self.recall = None;
                self.put_composer(String::new());
            }
            (false, Some(index)) => _ = self.recall_entry(index - 1),
        }
        true
    }

    fn recall_entry(&mut self, index: usize) -> bool {
        let Some(chat) = self.chat() else {
            return false;
        };
        let input = self.runtime.with_chat(&chat.id, |chat| chat.inputs.get(index).cloned());
        let Some(text) = input.ok().flatten() else {
            return false;
        };
        self.dock = None;
        self.put_composer(text.clone());
        self.recall = Some((index, text));
        true
    }

    pub fn record_input(&mut self, id: Option<String>, text: &str) {
        self.recall = None;
        if let Some(id) = id {
            let _ = self.runtime.with_chat(&id, |chat| chat.keep_input(text, INPUT_LIMIT));
        }
    }

    pub fn paste(&mut self, text: &str) {
        self.dismiss_notice();
        self.escaped = None;
        if text.is_empty() || self.quit_prompt {
            return;
        }
        let ran = self.search_ran();
        if let Some(search) = &mut self.search {
            if !ran {
                search.paste(text);
            }
            return;
        }
        if let Some(surface) = self.boxes.last_mut() {
            return surface.paste(text);
        }
        if self.confirmation().is_some() {
            return;
        }
        let text = line_breaks(text);
        let before = self.composer_text();
        if let Some(field) = self.field_mut() {
            field.edit(EditKind::Other, |editor| editor.insert_str(&text));
        }
        if self.composer_text() != before {
            self.derive_dock();
        }
    }

    pub fn edit_focused(&self) -> bool {
        self.chat().and_then(|chat| chat.edit.as_ref()).is_some_and(|edit| edit.focused)
    }

    fn escape(&mut self, doubled: bool) {
        if !doubled {
            self.escaped = Some(self.now());
            return;
        }
        let text = self.composer_text().trim().to_owned();
        self.record_input(self.chat().map(|chat| chat.id.clone()), &text);
        self.put_composer(String::new());
    }

    fn page(&mut self, up: bool) {
        let rows = self.layout.visible().max(1) as isize;
        self.scroll_transcript(if up { -rows } else { rows });
    }

    fn scroll_transcript(&mut self, rows: isize) {
        if let Some((session, look, visible)) = self.session() {
            session.scroll(rows, &look, visible);
        }
    }

    fn composer_key(&mut self, key: KeyEvent) {
        if plain(&key, KeyCode::Enter) {
            return self.submit();
        }
        let arrow = plain(&key, KeyCode::Up) || plain(&key, KeyCode::Down);
        if arrow && self.history_key(key.code == KeyCode::Up) {
            return;
        }
        let Some(Session { chat, composer, .. }) = &mut self.shown else {
            return;
        };
        if let Some(command) = chat.composer_key(key, composer.text()) {
            return self.run(command);
        }
        let before = composer.text().to_owned();
        composer.handle_key(key);
        if composer.text() != before {
            self.derive_dock();
        }
    }

    fn submit(&mut self) {
        self.dock = None;
        if self.forking.is_some() {
            return self.fail(Failure::refusal(FORKING));
        }
        let Some(Session { chat, composer, .. }) = &self.shown else {
            return;
        };
        let (shown, text) = (chat.id.clone(), composer.text().trim().to_owned());
        if self.held(&text) {
            return;
        }
        if text.starts_with('/') {
            let kept = composer.clone();
            if let Some(composer) = self.composer_mut() {
                composer.take();
            }
            let name = text.split_whitespace().next().unwrap_or_default();
            let argument = text[name.len()..].trim();
            let usage = |usage: &str| Err(Failure::refusal(format!("usage: {usage}")));
            let bare = lookup(COMMANDS, name).is_some_and(|command| !command.takes_argument());
            let outcome = match name {
                _ if bare && !argument.is_empty() => usage(name),
                QUIT => {
                    self.quit();
                    Ok(())
                }
                SETTINGS => self.command(Action::OpenSettings),
                LIBRARY => self.command(Action::OpenLibrary),
                LOG => self.command(Action::OpenLogs),
                CHAT => {
                    self.open_picker();
                    Ok(())
                }
                NEW => self.command(Action::CreateChat),
                CLOSE => self.command(Action::CloseChat),
                MODEL => self.command(Action::PickModel(Target::Connection("model"))),
                DELETE | HIDE | UNHIDE | MOVE => self.by_number(name, argument),
                COPY => self.copy_messages(argument),
                FORK => self.fork(argument),
                INSPECT => {
                    if let Some(chat) = self.chat_mut() {
                        chat.inspector = !chat.inspector;
                    }
                    Ok(())
                }
                RENAME => self.command(Action::RenameChat(argument.to_owned())),
                SEND => match sent_from(argument) {
                    Some((role, text)) => self.command(Action::AddMessage(role, text.to_owned())),
                    None => Err(usage_hinted(name)),
                },
                _ => Err(Failure::refusal(format!("unknown command {name}"))),
            };
            return match outcome {
                Ok(()) => self.record_input((name != QUIT).then_some(shown), &text),
                Err(failure) => {
                    if let Some(session) = self.open_session_mut(&shown) {
                        session.composer = kept;
                    }
                    self.fail(failure);
                }
            };
        }
        if let Some(command) = chat.composer_key(KeyEvent::from(KeyCode::Enter), composer.text()) {
            self.run(command);
        }
    }

    fn quit(&mut self) {
        (self.quit_prompt, self.dock) = (true, None);
    }

    fn held(&self, text: &str) -> bool {
        let command = lookup(COMMANDS, text.split_whitespace().next().unwrap_or_default());
        self.chat().zip(command.and_then(|command| command.held)).is_some_and(|(chat, held)| held(chat))
    }

    fn numbered(name: &str, list: &str, count: usize) -> Result<BTreeSet<usize>, Failure> {
        message_numbers(list, count).map_err(|unnumbered| match unnumbered {
            Unnumbered::Malformed => usage_hinted(name),
            Unnumbered::Missing(number) => {
                let count = format::count(count, "message");
                Failure::refusal(format!("no message #{number}; the chat has {count}"))
            }
        })
    }

    fn copy_messages(&mut self, argument: &str) -> Outcome {
        let Some(chat) = self.chat() else {
            return Ok(());
        };
        let numbers = match chat.turns.len() {
            count if !argument.is_empty() => App::numbered(COPY, argument, count)?,
            0 => return Err(Failure::refusal(NOTHING_TO_COPY)),
            last => BTreeSet::from([last]),
        };
        let text = chat.copied(&numbers);
        self.copy_out(&text);
        Ok(())
    }

    fn by_number(&mut self, name: &str, argument: &str) -> Outcome {
        let Some(chat) = self.chat() else {
            return Ok(());
        };
        let count = chat.turns.len();
        let (list, position) = match name {
            MOVE => argument.rsplit_once(char::is_whitespace).ok_or_else(|| usage_hinted(name))?,
            _ => (argument, ""),
        };
        let numbers = App::numbered(name, list, count)?;
        let turns: Vec<_> = numbers.into_iter().map(|number| chat.turns[number - 1].id).collect();
        self.command(match name {
            DELETE => Action::DeleteTurns(turns),
            MOVE => {
                let fits = |&at: &usize| at > 0 && at - 1 + turns.len() <= count;
                let at = number(position).filter(fits).ok_or_else(|| usage_hinted(name))?;
                Action::MoveTurns(turns, at - 1)
            }
            _ => Action::SetTurnsHidden(turns, name == HIDE),
        })
    }

    fn fork(&mut self, argument: &str) -> Outcome {
        let Some(chat) = self.chat() else {
            return Ok(());
        };
        let through = (!argument.is_empty()).then(|| {
            let at = number(argument).filter(|at| (1..=chat.turns.len()).contains(at));
            at.map(|at| chat.turns[at - 1].id).ok_or_else(|| usage_hinted(FORK))
        });
        self.command(Action::ForkChat(through.transpose()?))
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) {
        if self.too_small() {
            return;
        }
        let (x, y) = (mouse.column, mouse.row);
        let heard =
            if self.boxes.is_empty() { self.center() } else { self.box_areas().0 }.contains(Position::new(x, y));
        let covered = self.dock.is_some() && (self.layout.dock_top()..=self.layout.composer_top()).contains(&y);
        let closes = !heard && self.boxes.last().is_some_and(|surface| surface.closable());
        match mouse.kind {
            MouseEventKind::Up(MouseButton::Left) => self.release(),
            _ if self.confirmation().is_some() => {}
            MouseEventKind::Drag(MouseButton::Left) => self.drag_to(x, y),
            MouseEventKind::Down(MouseButton::Left) if closes => self.run(Command::Back),
            _ if !heard => {}
            MouseEventKind::ScrollUp => self.wheel(x, y, -WHEEL_STEP),
            MouseEventKind::ScrollDown => self.wheel(x, y, WHEEL_STEP),
            MouseEventKind::Down(MouseButton::Left) if !covered => self.click(x, y),
            _ => {}
        }
    }

    fn wheel(&mut self, x: u16, y: u16, rows: isize) {
        let window = self.box_content();
        if let Some(surface) = self.boxes.last_mut() {
            return surface.wheel(x, y, rows, window);
        }
        let layout = self.layout;
        if let Some(dock) = &mut self.dock
            && (layout.dock_top()..=layout.composer_top()).contains(&y)
        {
            return dock.scroll(rows, usize::from(layout.dock));
        }
        if (layout.text_top() - 1..layout.status_top()).contains(&y) {
            let (width, visible) = (self.transcript_width(), usize::from(layout.body));
            if let Some(Session { composer, composer_offset, .. }) = &mut self.shown {
                *composer_offset = composer.scroll(*composer_offset, rows, visible, width);
            }
            return;
        }
        let top = self.search.as_ref().and(self.search_line()).map_or(0, |(_, line)| line.bottom());
        if (top..layout.visible()).contains(&y) {
            self.scroll_transcript(rows);
        }
    }

    fn transcript_cell(&self, x: u16, y: u16) -> Option<End> {
        let view = &self.shown.as_ref()?.transcript;
        let blocks = &view.blocks;
        let (at, row) = blocks.locate((view.top + usize::from(y)).min(blocks.total().saturating_sub(1)))?;
        let column = usize::from(x.saturating_sub(self.transcript_left()));
        Some(End { key: blocks.list()[at].key, at, row, column })
    }

    fn composer_grid(&self) -> Grid {
        let (left, columns) = (self.transcript_left(), self.transcript_width());
        let area = Rect::new(left, self.layout.text_top(), columns as u16 + 1, self.layout.body);
        Grid { area, row: self.shown.as_ref().map_or(0, |session| session.composer_offset), columns }
    }

    pub fn click_act(&mut self, act: Act, turn: Uuid) {
        let forking = self.forking.is_some();
        let Some((chat, at)) = self.chat().and_then(|chat| Some((chat, chat.place(turn)?))) else {
            return;
        };
        let command = match act {
            Act::Copy => {
                let text = chat.copied(&BTreeSet::from([at + 1]));
                return self.copy_out(&text);
            }
            Act::Itemize if chat.loading.is_none() && chat.itemizes(at) => {
                Command::Do(Action::Itemization(chat.turns[at].active().id))
            }
            Act::Itemize => return,
            Act::Edit | Act::Delete if forking => return self.fail(Failure::refusal(FORKING)),
            _ if chat.busy() => return,
            Act::Up | Act::Down => {
                let to = if act == Act::Up { at.checked_sub(1) } else { (at + 1 < chat.turns.len()).then_some(at + 1) };
                to.map_or(Command::None, |to| Command::Do(Action::MoveTurns(vec![turn], to)))
            }
            Act::Hide => Command::Do(Action::SetTurnsHidden(vec![turn], !chat.turns[at].hidden)),
            Act::Edit => {
                let message = chat.turns[at].active();
                let field = Composer::new(message.content.to_string());
                let edit = Edit { turn, message: message.id, field, focused: true };
                if let Some(Session { chat, transcript, .. }) = &mut self.shown {
                    (chat.edit, transcript.follow) = (Some(edit), true);
                }
                self.dock = None;
                return;
            }
            Act::Delete => {
                if let Some(session) = &mut self.shown {
                    session.confirmation = Some(Confirmation { turn, popup: Popup::confirm("Delete?", None) });
                }
                self.dock = None;
                return;
            }
        };
        self.run(command);
    }

    fn click(&mut self, x: u16, y: u16) {
        if self.search.is_some() && self.search_line().is_some_and(|(taken, _)| taken.contains(Position::new(x, y))) {
            let ran = self.search_ran();
            if !ran && self.search.as_mut().is_some_and(|search| search.click(x, y)) {
                self.drag = Some(Drag::Search);
            }
            return;
        }
        let window = self.box_content();
        if let Some(surface) = self.boxes.last_mut() {
            let (dragging, command) = surface.click(x, y, window);
            self.drag = dragging.then_some(Drag::Box);
            return self.run(command);
        }
        self.clear_selection();
        self.drag = None;
        let at = Position::new(x, y);
        let inside = |turn: Uuid| {
            self.editing.area.contains(at) || self.cards.iter().any(|&(card, id)| id == turn && card.contains(at))
        };
        if self.chat().and_then(|chat| chat.edit.as_ref()).is_some_and(|edit| !inside(edit.turn))
            && let Some(chat) = self.chat_mut()
        {
            chat.edit = None;
        }
        match self.pointed(at) {
            Some(Pointed::Model) => return self.perform(Action::PickModel(Target::Connection("model"))),
            Some(Pointed::Thought(message)) => return self.fold(message),
            Some(Pointed::Act(act, turn)) => return self.click_act(act, turn),
            Some(Pointed::Card(_)) | None => {}
        }
        let editing = self.editing;
        if let Some(edit) = self.chat_mut().and_then(|chat| chat.edit.as_mut())
            && edit.field.press(editing, x, y)
        {
            edit.focused = true;
            (self.dock, self.drag) = (None, Some(Drag::Edit));
            return;
        }
        let layout = self.layout;
        if y < layout.prompt_top() {
            let cell = (self.chat().is_some() && y < layout.visible()).then(|| self.transcript_cell(x, y));
            if let Some(cell) = cell {
                if let Some(session) = &mut self.shown {
                    session.selection = Selection { anchor: cell.clone(), head: cell, on: false };
                }
                self.drag = Some(Drag::Transcript);
            }
        } else if self.search.is_none() && (layout.composer_top()..layout.status_top()).contains(&y) {
            let grid = self.composer_grid();
            let x = x.clamp(grid.area.x, grid.area.right() - 1);
            if self.composer_mut().is_some_and(|composer| composer.press(grid, x, y)) {
                self.drag = Some(Drag::Composer);
            }
        }
    }

    fn drag_to(&mut self, x: u16, y: u16) {
        let top = self.search.as_ref().and(self.search_line()).map_or(0, |(_, line)| line.bottom());
        let y = y.max(top);
        match self.drag {
            Some(Drag::Composer) => {
                let grid = self.composer_grid();
                if let Some(composer) = self.composer_mut() {
                    composer.drag(grid, x, y);
                }
            }
            Some(Drag::Transcript) => {
                let bottom = self.layout.visible();
                if bottom == 0 || self.shown.as_ref().is_none_or(|session| session.selection.anchor.is_none()) {
                    return;
                }
                let y = if y >= bottom {
                    self.scroll_transcript(1);
                    bottom.saturating_sub(1)
                } else {
                    y
                };
                let head = self.transcript_cell(x, y);
                if let Some(Session { selection, .. }) = &mut self.shown {
                    selection.head = head;
                    selection.on = selection.anchor != selection.head;
                }
            }
            Some(Drag::Box) => {
                let window = self.box_content();
                if let Some(surface) = self.boxes.last_mut() {
                    surface.drag_to(x, y, window);
                }
            }
            Some(Drag::Edit) => {
                let editing = self.editing;
                if let Some(edit) = self.chat_mut().and_then(|chat| chat.edit.as_mut()) {
                    edit.field.drag(editing, x, y);
                }
            }
            Some(Drag::Search) => {
                if let Some(search) = &mut self.search {
                    search.drag(x);
                }
            }
            None => {}
        }
    }

    fn release(&mut self) {
        if self.drag.take() != Some(Drag::Transcript) {
            return;
        }
        let text = self.shown.as_ref().is_some_and(|session| session.selection.on).then(|| self.transcript_text());
        if let Some(session) = &mut self.shown {
            session.selection = Selection::default();
        }
        if let Some(text) = text.filter(|text| !text.trim().is_empty()) {
            self.copy_out(&text);
        }
    }
}
