use std::borrow::Cow;
use std::path::Path;

use ashyo::chat::collapse_extra_whitespace;
use ashyo::config::{ChatSortBy, Ui};
use ashyo::runtime::{CatalogEntry, Runtime};
use ashyo::transcript::Format;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use serde_json::{Value, json};
use strum::VariantArray;

use super::app::{Action, Command};
use super::board::{Sorting, sort_chord};
use super::field::Target;
use super::files::{ChatExport, Pick};
use super::format::{self, truncate, width, wrap_words};
use super::frame::Footer;
use super::popup::{self, Outcome, Popup};
use super::scroll::{PAD, draw_empty, draw_list, draw_rows, follow_row, list_columns, nearest_row, row_at, scrolled};
use super::surface::Pane;
use super::theme::{P, bold, fg, highlight};

#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub id: String,
    pub label: String,
    pub catalog: Option<CatalogEntry>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Row<'a> {
    Chat(&'a Entry),
    Rule,
}

const DETAILS: &str = "Details";
const RENAME: &str = "Rename";
pub const EXPORT: &str = "Export…";
const DELETE: &str = "Delete";

pub const EXPORT_AS: &str = "Export as";

const SAVING: &str = "Saving…";

const SORT_BY: &str = "chat_sort_by";
const ASCENDING: &str = "chat_sort_ascending";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Menu,
    Rename,
    Delete,
    Format,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    Rows,
    Popup(Box<Popup>, Step),
    Details(usize),
}

pub struct Picker {
    pub open: Vec<Entry>,
    pub disk: Vec<Entry>,
    pub saving: Vec<String>,
    pub cursor: usize,
    pub offset: usize,
    pub mode: Mode,
    sort_by: ChatSortBy,
    name: String,
}

fn on(mut popup: Popup, item: &str, step: Step) -> Mode {
    popup.cursor = popup.items.iter().position(|shown| shown == item).unwrap_or(0);
    Mode::Popup(Box::new(popup), step)
}

fn noted(label: &str, note: &str, columns: usize) -> Line<'static> {
    let label = truncate(label, columns.saturating_sub(width(note) + 1));
    let gap = columns.saturating_sub(width(&label) + width(note));
    Line::from(vec![Span::raw(label), Span::raw(" ".repeat(gap)), Span::styled(note.to_owned(), fg(P.muted))])
}

fn shown_path(path: &Path) -> String {
    let home = super::files::home();
    match path.strip_prefix(&home) {
        Ok(rest) if home.parent().is_some() => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

fn listed<'a>(open: &'a [Entry], disk: &'a [Entry]) -> Vec<Row<'a>> {
    let rule = (!open.is_empty() && !disk.is_empty()).then_some(Row::Rule);
    open.iter().map(Row::Chat).chain(rule).chain(disk.iter().map(Row::Chat)).collect()
}

impl Picker {
    pub fn new(open: Vec<Entry>, disk: Vec<Entry>, ui: &Ui) -> Picker {
        let mut picker = Picker {
            open: Vec::new(),
            disk: Vec::new(),
            saving: Vec::new(),
            cursor: 0,
            offset: 0,
            mode: Mode::Rows,
            sort_by: ui.chat_sort_by,
            name: String::new(),
        };
        picker.refresh(open, disk, ui);
        picker
    }

    pub fn refresh(&mut self, open: Vec<Entry>, disk: Vec<Entry>, ui: &Ui) {
        let was = self.chosen().map(|entry| entry.id.clone());
        (self.open, self.disk) = (open, disk);
        self.sort_by = ui.chat_sort_by;
        let arrow = if ui.chat_sort_ascending { '↑' } else { '↓' };
        self.name = format!("Chats — {} {arrow}", <&str>::from(self.sort_by));
        self.place(was.as_deref());
        if self.chosen().map(|entry| &entry.id) != was.as_ref() {
            self.mode = Mode::Rows;
        }
    }

    pub fn ask_format(&mut self, loading: &[String]) {
        if !self.chosen().is_some_and(|entry| loading.contains(&entry.id)) {
            let labels = Format::VARIANTS.iter().map(|format| format.label().to_owned()).collect();
            self.mode = Mode::Popup(Box::new(Popup::choice(EXPORT_AS, None, labels)), Step::Format);
        }
    }

    fn saved(&self) -> bool {
        self.chosen().is_some_and(|entry| entry.catalog.is_some())
    }

    fn menu() -> Popup {
        Popup::menu([DETAILS, RENAME, EXPORT, DELETE].map(str::to_owned).to_vec())
    }

    pub fn rows(&self) -> Vec<Row<'_>> {
        listed(&self.open, &self.disk)
    }

    pub fn chosen(&self) -> Option<&Entry> {
        match self.rows().get(self.cursor) {
            Some(Row::Chat(entry)) => Some(entry),
            _ => None,
        }
    }

    pub fn place(&mut self, was: Option<&str>) {
        let rows = self.rows();
        let at = rows.iter().position(|row| matches!(row, Row::Chat(entry) if Some(entry.id.as_str()) == was));
        let chat = |i: usize| matches!(rows[i], Row::Chat(_));
        self.cursor = at.unwrap_or_else(|| nearest_row(0, 1, rows.len(), chat));
    }

    fn step(&mut self, delta: isize) {
        let rows = self.rows();
        let chat = |i: usize| matches!(rows[i], Row::Chat(_));
        let target = self.cursor.saturating_add_signed(delta);
        self.cursor = if delta < 0 && self.cursor == 0 { 0 } else { nearest_row(target, delta, rows.len(), chat) };
    }

    pub fn popup(&self) -> Option<&Popup> {
        match &self.mode {
            Mode::Popup(popup, _) => Some(popup),
            Mode::Rows | Mode::Details(_) => None,
        }
    }

    fn back(&mut self, step: Step) {
        self.mode = match step {
            Step::Menu => Mode::Rows,
            Step::Rename => on(Picker::menu(), RENAME, Step::Menu),
            Step::Delete => on(Picker::menu(), DELETE, Step::Menu),
            Step::Format => on(Picker::menu(), EXPORT, Step::Menu),
        };
    }

    fn chose(&mut self, at: usize, step: Step) -> Command {
        let Mode::Popup(popup, _) = std::mem::replace(&mut self.mode, Mode::Rows) else {
            return Command::None;
        };
        match step {
            Step::Menu => match popup.items[at].as_str() {
                DETAILS => self.mode = Mode::Details(0),
                RENAME => {
                    let label = self.chosen().map_or_else(String::new, |entry| entry.label.clone());
                    self.mode = Mode::Popup(Box::new(Popup::field(RENAME, label)), Step::Rename);
                }
                EXPORT => return Command::Do(Action::StartExport),
                _ => {
                    let label = self.chosen().map_or("", |entry| entry.label.as_str());
                    let question = Popup::confirm(format!("Delete {label}?"), None);
                    self.mode = Mode::Popup(Box::new(question), Step::Delete);
                }
            },
            Step::Delete if at == popup::DELETE => {
                if let Some(entry) = self.chosen() {
                    return Command::Do(Action::DeleteChat(entry.id.clone()));
                }
            }
            Step::Delete | Step::Rename => {}
            Step::Format => {
                if let Some(entry) = self.chosen() {
                    let (chat, label, format) = (entry.id.clone(), entry.label.clone(), Format::VARIANTS[at]);
                    return Command::Do(Action::OpenFiles(Pick::ExportTranscript(ChatExport { chat, label, format })));
                }
            }
        }
        Command::None
    }

    fn rename(&mut self, text: &str) -> Command {
        let chosen = self.chosen().map(|entry| (entry.id.clone(), collapse_extra_whitespace(&entry.label)));
        match chosen {
            Some((id, label)) if collapse_extra_whitespace(text) != label => {
                Command::Do(Action::RenameListedChat(id, text.to_owned()))
            }
            _ => {
                self.mode = Mode::Rows;
                Command::None
            }
        }
    }

    fn rows_key(&mut self, key: KeyEvent, visible: usize) -> Command {
        if let Some(sorting) = sort_chord(&key) {
            let (setting, value) = match sorting {
                Sorting::Next => (SORT_BY, json!(self.sort_by.next())),
                Sorting::Ascending(ascending) => (ASCENDING, Value::Bool(ascending)),
            };
            return Command::Do(Action::Set(Target::Ui(setting), value));
        }
        let page = visible.max(1) as isize;
        match key.code {
            KeyCode::Esc => return Command::Back,
            KeyCode::Up => self.step(-1),
            KeyCode::Down => self.step(1),
            KeyCode::PageUp => self.scroll(-page, visible),
            KeyCode::PageDown => self.scroll(page, visible),
            KeyCode::Enter => {
                if let Some(entry) = self.chosen() {
                    return Command::Do(Action::OpenChat(entry.id.clone()));
                }
            }
            KeyCode::Char('i') if key.modifiers == KeyModifiers::ALT => return Command::Do(Action::ImportTranscript),
            KeyCode::Char('n') if key.modifiers == KeyModifiers::ALT => return Command::Do(Action::CreateChat),
            KeyCode::Char('s') if key.modifiers == KeyModifiers::CONTROL => return Command::Do(Action::OpenSettings),
            KeyCode::Char('l') if key.modifiers == KeyModifiers::CONTROL => return Command::Do(Action::OpenLibrary),
            KeyCode::Tab if key.modifiers.is_empty() && self.saved() => {
                self.mode = Mode::Popup(Box::new(Picker::menu()), Step::Menu);
            }
            _ => {}
        }
        Command::None
    }

    fn details(&self, columns: usize) -> Vec<Line<'static>> {
        let Some(entry) = self.chosen().and_then(|entry| entry.catalog.as_ref()) else {
            return Vec::new();
        };
        let meta = &entry.meta;
        let mut lines: Vec<Line> =
            wrap_words(&entry.display_name, columns).into_iter().map(|line| Line::styled(line, bold(P.text))).collect();
        let excerpt = if meta.last_message_excerpt.is_empty() {
            "No message excerpt."
        } else {
            meta.last_message_excerpt.as_str()
        };
        lines.push(Line::styled(truncate(excerpt, columns), fg(P.muted)));
        lines.push(Line::default());
        let none = |name: &str| {
            if name.is_empty() { "None".to_owned() } else { name.to_owned() }
        };
        let fields = [
            ("Player", none(&meta.player)),
            ("Narrator", none(&meta.narrator)),
            ("Turns", meta.turn_count.to_string()),
            ("Size", format::size(entry.stamp.size)),
            ("Path", shown_path(&entry.path)),
            ("Created", format::time(meta.time_created)),
            ("Modified", format::maybe_time(meta.time_modified)),
            ("Duration", format::duration(meta.duration)),
        ];
        let column = fields.iter().map(|(label, _)| width(label)).max().unwrap_or(0) + 2;
        for (label, value) in fields {
            let tag = format!("{label}:");
            lines.push(Line::from(vec![Span::styled(format!("{tag:<column$}"), fg(P.muted)), Span::raw(value)]));
        }
        lines
    }
}

impl Pane for Picker {
    fn name(&self) -> Cow<'_, str> {
        Cow::Borrowed(&self.name)
    }

    fn footer(&self) -> Footer {
        Footer::keys(match &self.mode {
            Mode::Rows if self.saved() => {
                "enter: open, alt+n: new, alt+i: import, ctrl+s: settings, ctrl+l: library, tab: actions, esc: close"
            }
            Mode::Rows if self.chosen().is_none() => {
                "alt+n: new, alt+i: import, ctrl+s: settings, ctrl+l: library, esc: close"
            }
            Mode::Rows => "enter: open, alt+n: new, alt+i: import, ctrl+s: settings, ctrl+l: library, esc: close",
            Mode::Details(_) => "esc: back",
            Mode::Popup(popup, _) => popup.keys(),
        })
    }

    fn render(&mut self, buffer: &mut Buffer, window: Rect) {
        if let Mode::Details(offset) = self.mode {
            let lines = self.details(usize::from(window.width));
            self.mode = Mode::Details(draw_rows(buffer, window, lines.len(), offset, |row| lines[row].clone()));
            return;
        }
        let visible = usize::from(window.height);
        let rows = listed(&self.open, &self.disk);
        let text = usize::from(list_columns(window));
        if rows.is_empty() {
            return draw_empty(buffer, window, "(no chats)");
        }
        self.offset = follow_row(self.offset, self.cursor, visible, rows.len());
        let lines: Vec<Line> = (rows.iter())
            .map(|row| match row {
                Row::Rule => Line::styled("─".repeat(text), fg(P.border)),
                Row::Chat(entry) if self.saving.contains(&entry.id) => noted(&entry.label, SAVING, text),
                Row::Chat(entry) => Line::raw(truncate(&entry.label, text)),
            })
            .collect();
        let chosen = matches!(rows.get(self.cursor), Some(Row::Chat(_))).then_some((self.cursor, highlight()));
        draw_list(buffer, window, &lines, self.offset, chosen);
        let row = self.cursor.checked_sub(self.offset).filter(|&row| row < visible);
        if let (Mode::Popup(popup, _), Some(row)) = (&mut self.mode, row) {
            popup.draw(buffer, window, (window.x + PAD, window.y + row as u16), P.raised);
        }
    }

    fn handle_key(&mut self, key: KeyEvent, window: Rect) -> Command {
        let visible = usize::from(window.height);
        match &mut self.mode {
            Mode::Rows => self.rows_key(key, visible),
            Mode::Popup(popup, step) => {
                let step = *step;
                match popup.handle_key(key) {
                    Outcome::Chose(at) => return self.chose(at, step),
                    Outcome::Gave(text) => return self.rename(&text),
                    Outcome::Back => self.back(step),
                    Outcome::None => {}
                }
                Command::None
            }
            Mode::Details(_) => {
                match key.code {
                    KeyCode::Esc => self.mode = Mode::Rows,
                    KeyCode::Up => self.scroll(-1, visible),
                    KeyCode::Down => self.scroll(1, visible),
                    KeyCode::PageUp => self.scroll(-(visible.max(1) as isize), visible),
                    KeyCode::PageDown => self.scroll(visible.max(1) as isize, visible),
                    _ => {}
                }
                Command::None
            }
        }
    }

    fn takes_input(&self) -> bool {
        matches!(self.mode, Mode::Popup(_, Step::Rename))
    }

    fn paste(&mut self, text: &str) {
        if let Mode::Popup(popup, _) = &mut self.mode {
            popup.paste(text);
        }
    }

    fn scroll(&mut self, rows: isize, visible: usize) {
        if self.popup().is_some() {
            return;
        }
        if let Mode::Details(offset) = &mut self.mode {
            *offset = offset.saturating_add_signed(rows);
            return;
        }
        let listed = listed(&self.open, &self.disk);
        let (offset, dragged) = scrolled(self.offset, self.cursor, rows, visible, listed.len());
        self.offset = offset;
        self.cursor = nearest_row(dragged, rows, listed.len(), |i| matches!(listed[i], Row::Chat(_)));
    }

    fn click(&mut self, x: u16, y: u16, window: Rect) -> (bool, Command) {
        let at = row_at(window, self.offset, x, y).filter(|_| self.mode == Mode::Rows);
        self.cursor = at.filter(|&at| matches!(self.rows().get(at), Some(Row::Chat(_)))).unwrap_or(self.cursor);
        (false, Command::None)
    }

    fn refuse(&mut self, text: &str) -> bool {
        let Mode::Popup(popup, Step::Rename) = &mut self.mode else {
            return false;
        };
        popup.error = Some(text.to_owned());
        true
    }

    fn tick(&mut self, runtime: &Runtime) {
        self.saving = runtime.saving();
    }
}
