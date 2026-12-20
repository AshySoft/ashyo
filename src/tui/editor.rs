use std::cell::RefCell;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::format::{clusters, wrap_ranges};
use super::theme::P;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditKind {
    Word,
    Space,
    Delete,
    Other,
}

static CHANGES: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Grid {
    pub area: Rect,
    pub row: usize,
    pub columns: usize,
}

impl Grid {
    fn at(&self, editor: &Editor, x: u16, y: u16) -> (usize, bool) {
        let row = self.row + usize::from(y.saturating_sub(self.area.y));
        editor.position(self.columns, row, usize::from(x.saturating_sub(self.area.x)))
    }
}

fn change() -> u64 {
    CHANGES.fetch_add(1, Ordering::Relaxed) + 1
}

type Laid = (u64, usize, Vec<Range<usize>>);

#[derive(Debug, Clone, Default)]
pub struct Editor {
    text: String,
    cursor: usize,
    anchor: Option<usize>,
    ends: bool,
    secret: bool,
    width: Option<usize>,
    changed: u64,
    laid: RefCell<Vec<Laid>>,
}

impl PartialEq for Editor {
    fn eq(&self, other: &Editor) -> bool {
        (&self.text, self.cursor, self.anchor, self.width) == (&other.text, other.cursor, other.anchor, other.width)
    }
}

impl Eq for Editor {}

fn space(c: char) -> bool {
    c.is_whitespace()
}

pub fn line_breaks(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn inserted(key: &KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Enter if key.modifiers == KeyModifiers::SHIFT || key.modifiers == KeyModifiers::ALT => Some('\n'),
        KeyCode::Char('j') if key.modifiers == KeyModifiers::CONTROL => Some('\n'),
        KeyCode::Char(c) if (key.modifiers - KeyModifiers::SHIFT).is_empty() => Some(c),
        _ => None,
    }
}

pub fn copying(key: &KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char('c' | 'C'))
        && key.modifiers.contains(KeyModifiers::CONTROL)
        && !key.modifiers.contains(KeyModifiers::ALT)
}

impl Editor {
    pub fn new(text: impl Into<String>) -> Editor {
        let text = text.into();
        Editor { cursor: text.len(), text, changed: change(), ..Editor::default() }
    }

    pub fn masked(self, secret: bool) -> Editor {
        Editor { secret, ..self }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn changed(&self) -> u64 {
        self.changed
    }

    pub fn take(&mut self) -> String {
        self.put(0);
        self.anchor = None;
        self.changed = change();
        std::mem::take(&mut self.text)
    }

    pub fn set(&mut self, text: String, cursor: usize) {
        self.put(cursor.min(text.len()));
        self.text = text;
        self.anchor = None;
        self.changed = change();
    }

    pub fn splice(&mut self, range: Range<usize>, with: &str, cursor: usize) {
        self.text.replace_range(range, with);
        self.put(cursor);
        self.anchor = None;
        self.changed = change();
    }

    pub fn set_width(&mut self, width: usize) {
        self.width = Some(width.max(1));
    }

    pub fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor.filter(|&anchor| anchor != self.cursor)?;
        Some(anchor.min(self.cursor)..anchor.max(self.cursor))
    }

    pub fn selected_text(&self) -> Option<&str> {
        self.selection().map(|range| &self.text[range])
    }

    pub fn clear_selection(&mut self) {
        self.anchor = None;
    }

    pub fn delete_selection(&mut self) -> bool {
        let Some(range) = self.selection() else {
            return false;
        };
        self.text.replace_range(range.clone(), "");
        self.put(range.start);
        self.anchor = None;
        self.changed = change();
        true
    }

    pub fn insert_str(&mut self, text: &str) {
        self.delete_selection();
        self.text.insert_str(self.cursor, text);
        self.put(self.cursor + text.len());
        self.anchor = None;
        self.changed = change();
    }

    pub fn begin_selection(&mut self, at: (usize, bool)) {
        self.go(at, false);
        self.anchor = Some(self.cursor);
    }

    pub fn press(&mut self, grid: Grid, x: u16, y: u16) -> bool {
        let pressed = grid.area.contains(Position::new(x, y));
        if pressed {
            self.begin_selection(grid.at(self, x, y));
        }
        pressed
    }

    pub fn drag(&mut self, grid: Grid, x: u16, y: u16) {
        self.go(grid.at(self, x, y), true);
    }

    fn previous_boundary(&self, at: usize) -> usize {
        clusters(&self.text[..at]).next_back().map_or(at, |(cluster, _)| cluster.start)
    }

    fn next_boundary(&self, at: usize) -> usize {
        clusters(&self.text[at..]).next().map_or(at, |(cluster, _)| at + cluster.end)
    }

    fn word_forward(&self, at: usize) -> usize {
        let (rest, space) = (&self.text[at..], |c: char| !self.secret && space(c));
        let word = rest.find(|c| !space(c)).unwrap_or(rest.len());
        let end = rest[word..].find(space).map_or(rest.len(), |end| word + end);
        at + end
    }

    fn word_backward(&self, at: usize) -> usize {
        let (before, space) = (&self.text[..at], |c: char| !self.secret && space(c));
        let word = before.trim_end_matches(space);
        word.rfind(space).map_or(0, |i| i + word[i..].chars().next().map_or(1, char::len_utf8))
    }

    fn laid<R>(&self, width: usize, read: impl FnOnce(&[Range<usize>]) -> R) -> R {
        let mut laid = self.laid.borrow_mut();
        laid.retain(|&(changed, ..)| changed == self.changed);
        let at = if let Some(at) = laid.iter().position(|&(_, at, _)| at == width) {
            at
        } else {
            if laid.len() > 1 {
                laid.remove(0);
            }
            laid.push((self.changed, width, self.wrapped(width)));
            laid.len() - 1
        };
        read(&laid[at].2)
    }

    fn wrapped(&self, width: usize) -> Vec<Range<usize>> {
        if !self.secret {
            return wrap_ranges(&self.text, width);
        }
        let breaks = self.cells(0..self.text.len()).skip(width).step_by(width.max(1)).map(|(cell, _)| cell.start);
        let starts: Vec<usize> = std::iter::once(0).chain(breaks).collect();
        let ends = starts[1..].iter().copied().chain([self.text.len()]);
        starts.iter().zip(ends).map(|(&start, end)| start..end).collect()
    }

    fn cells(&self, range: Range<usize>) -> impl Iterator<Item = (Range<usize>, usize)> + '_ {
        let (start, secret) = (range.start, self.secret);
        clusters(&self.text[range])
            .map(move |(cell, width)| (start + cell.start..start + cell.end, if secret { 1 } else { width }))
    }

    pub fn layout(&self, width: usize) -> Vec<Range<usize>> {
        self.laid(width, <[Range<usize>]>::to_vec)
    }

    pub fn rows_from(&self, width: usize, offset: usize, count: usize) -> Vec<Range<usize>> {
        self.laid(width, |rows| rows.iter().skip(offset).take(count).cloned().collect())
    }

    pub fn rows(&self, width: usize) -> usize {
        self.laid(width, <[Range<usize>]>::len)
    }

    pub fn place(&self, width: usize) -> (usize, usize) {
        let at = self.cursor;
        let (row, range) = self.laid(width, |rows| {
            let row = rows.partition_point(|range| range.start <= at).saturating_sub(1);
            let row = row - usize::from(self.ends && row > 0 && rows[row - 1].end == at);
            (row, rows[row].clone())
        });
        let end = at.clamp(range.start, range.end);
        (row, self.cells(range.start..end).map(|(_, width)| width).sum())
    }

    pub fn cursor_row(&self, width: usize) -> usize {
        self.place(width).0
    }

    pub fn position(&self, width: usize, row: usize, column: usize) -> (usize, bool) {
        let Some(range) = self.laid(width, |rows| rows.get(row).cloned()) else {
            return (self.text.len(), false);
        };
        let mut taken = 0;
        let fit = self.cells(range.clone()).find(|&(_, width)| {
            taken += width;
            taken > column
        });
        let at = fit.map_or(range.end, |(cell, _)| cell.start);
        (at, at == range.end)
    }

    pub fn vertical(&self, down: bool, step: usize) -> (usize, bool) {
        let width = self.width.unwrap_or(usize::MAX);
        let (row, column) = self.place(width);
        let rows = self.rows(width);
        match (down, row) {
            (false, 0) => (0, false),
            (false, row) => self.position(width, row.saturating_sub(step), column),
            (true, row) if row + 1 >= rows => (self.text.len(), false),
            (true, row) => self.position(width, (row + step).min(rows - 1), column),
        }
    }

    fn put(&mut self, at: usize) {
        self.cursor = at;
        self.ends = false;
    }

    pub fn go(&mut self, (to, ends): (usize, bool), select: bool) {
        if select {
            self.anchor.get_or_insert(self.cursor);
        } else {
            self.anchor = None;
        }
        self.cursor = to;
        self.ends = ends;
    }

    fn delete_to(&mut self, to: usize) {
        if self.delete_selection() {
            return;
        }
        let range = self.cursor.min(to)..self.cursor.max(to);
        self.text.replace_range(range.clone(), "");
        self.put(range.start);
        self.anchor = None;
        self.changed = change();
    }

    pub fn insertion(&self) -> (usize, &str) {
        let range = self.selection().unwrap_or(self.cursor..self.cursor);
        (range.start, &self.text[range.end..])
    }

    pub fn row(&self, range: Range<usize>, cursor: bool) -> Line<'static> {
        let selection = self.selection().unwrap_or(0..0);
        let underline = Style::new().add_modifier(Modifier::UNDERLINED);
        let shared = self.shared();
        let mut spans: Vec<Span<'static>> = Vec::new();
        for (cell, _) in self.cells(range.clone()) {
            let mut style = Style { bg: selection.contains(&cell.start).then_some(P.selection), ..Style::new() };
            if cursor && cell.start == self.cursor && !(shared && self.ends) {
                style = style.patch(underline);
            }
            let glyph = if self.secret { "•" } else { &self.text[cell] };
            spans.push(Span::styled(glyph.to_owned(), style));
        }
        if cursor && self.cursor == range.end && (self.ends || !shared) {
            spans.push(Span::styled(" ", underline));
        }
        Line::from(spans)
    }

    fn shared(&self) -> bool {
        let (Some(width), at) = (self.width, self.cursor) else {
            return false;
        };
        self.laid(width, |rows| {
            let next = rows.partition_point(|range| range.start < at);
            next > 0 && rows.get(next).is_some_and(|range| range.start == at) && rows[next - 1].end == at
        })
    }
}

pub trait Editing {
    fn handle_key(&mut self, key: KeyEvent) -> Option<EditKind>;
}

impl Editing for Editor {
    fn handle_key(&mut self, key: KeyEvent) -> Option<EditKind> {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        let word = control || alt;
        let width = self.width.unwrap_or(usize::MAX);
        if let Some(c) = inserted(&key) {
            self.insert_str(c.encode_utf8(&mut [0; 4]));
            return Some(if space(c) { EditKind::Space } else { EditKind::Word });
        }
        match key.code {
            KeyCode::Char('a') if control && !alt && !shift => {
                self.anchor = Some(0);
                self.put(self.text.len());
            }
            KeyCode::Backspace if !control => {
                let to = if alt { self.word_backward(self.cursor) } else { self.previous_boundary(self.cursor) };
                self.delete_to(to);
                return Some(EditKind::Delete);
            }
            KeyCode::Delete => {
                let to = if word { self.word_forward(self.cursor) } else { self.next_boundary(self.cursor) };
                self.delete_to(to);
                return Some(EditKind::Delete);
            }
            KeyCode::Left => {
                let to = if word { self.word_backward(self.cursor) } else { self.previous_boundary(self.cursor) };
                self.go((to, false), shift);
            }
            KeyCode::Right => {
                let to = if word { self.word_forward(self.cursor) } else { self.next_boundary(self.cursor) };
                self.go((to, false), shift);
            }
            KeyCode::Up if !word => self.go(self.vertical(false, 1), shift),
            KeyCode::Down if !word => self.go(self.vertical(true, 1), shift),
            KeyCode::Home if !word => self.go(self.position(width, self.place(width).0, 0), shift),
            KeyCode::End if !word => self.go(self.position(width, self.place(width).0, usize::MAX), shift),
            _ => return None,
        }
        Some(EditKind::Other)
    }
}
