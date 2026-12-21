use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::text::{Line, Span};

use super::editor::Editor;
use super::format::{clusters, fitting, width};
use super::popup::{line_key, paste_line};
use super::theme::{P, fg};

const GLASS: &str = "🔍 ";

const CUT: &str = "…";

pub fn no_matches(term: &str) -> String {
    format!("No matches for \"{term}\".")
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Search {
    field: Editor,
    start: usize,
    area: Rect,
}

impl Search {
    pub fn text(&self) -> &str {
        self.field.text()
    }

    pub fn is_empty(&self) -> bool {
        self.text().is_empty()
    }

    pub fn clear(&mut self) {
        self.field.take();
        self.start = 0;
    }

    pub fn paste(&mut self, text: &str) {
        paste_line(&mut self.field, text);
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Option<bool> {
        let rows = matches!(key.code, KeyCode::Up | KeyCode::Down | KeyCode::PageUp | KeyCode::PageDown);
        let typed = matches!(key.code, KeyCode::Char(_)) && (key.modifiers - KeyModifiers::SHIFT).is_empty();
        if rows || !typed && self.is_empty() {
            return None;
        }
        let before = self.text().to_owned();
        self.edit(key).then(|| self.text() != before)
    }

    pub fn edit(&mut self, key: KeyEvent) -> bool {
        line_key(&mut self.field, key)
    }

    pub fn listed(&self, visible: usize) -> usize {
        visible.saturating_sub(usize::from(!self.is_empty()))
    }

    fn end(&self, start: usize, room: usize) -> usize {
        start + fitting(&self.text()[start..], room.saturating_sub(1 + usize::from(start > 0)))
    }

    fn window(&self, room: usize) -> (usize, usize) {
        let (text, cursor) = (self.text(), self.field.cursor());
        let starts: Vec<usize> = clusters(text).map(|(cluster, _)| cluster.start).collect();
        let shows = |start: usize| {
            let end = self.end(start, room);
            cursor < end || cursor == end && end == text.len()
        };
        let mut at = starts.iter().rposition(|&start| start <= self.start.min(cursor)).unwrap_or(0);
        while starts.get(at).is_some_and(|&start| start < cursor && !shows(start)) {
            at += 1;
        }
        while at > 0 && self.end(starts[at - 1], room) == text.len() {
            at -= 1;
        }
        let start = starts.get(at).copied().unwrap_or(text.len());
        (start, self.end(start, room))
    }

    pub fn list(&self, area: Rect) -> Rect {
        let line = u16::from(!self.is_empty()).min(area.height);
        Rect { y: area.y + line, height: area.height - line, ..area }
    }

    pub fn draw(&mut self, buffer: &mut Buffer, area: Rect) -> Rect {
        let list = self.list(area);
        self.area = Rect::default();
        if list != area {
            self.line(buffer, Rect { height: area.height - list.height, ..area }, true);
        }
        list
    }

    fn byte_at(&self, x: u16) -> usize {
        let lead = width(GLASS) + if self.start > 0 { width(CUT) } else { 0 };
        let column = usize::from(x.saturating_sub(self.area.x)).saturating_sub(lead);
        let mut taken = 0;
        let fit = clusters(&self.text()[self.start..]).find(|&(_, cells)| {
            taken += cells;
            taken > column
        });
        fit.map_or(self.text().len(), |(cluster, _)| self.start + cluster.start)
    }

    pub fn click(&mut self, x: u16, y: u16) -> bool {
        let pressed = self.area.contains(Position::new(x, y));
        if pressed {
            self.field.begin_selection((self.byte_at(x), false));
        }
        pressed
    }

    pub fn drag(&mut self, x: u16) {
        self.field.go((self.byte_at(x), false), true);
    }

    pub fn line(&mut self, buffer: &mut Buffer, area: Rect, cursor: bool) {
        let (start, end) = self.window(usize::from(area.width).saturating_sub(width(GLASS)));
        (self.start, self.area) = (start, area);
        let text = fg(P.text);
        let shown = self.field.row(start..end, cursor).spans.into_iter();
        let spans = std::iter::once(Span::raw(GLASS))
            .chain((start > 0).then(|| Span::styled(CUT, text)))
            .chain(shown.map(|span| Span { style: text.patch(span.style), ..span }))
            .chain((end < self.text().len()).then(|| Span::styled(CUT, text)));
        buffer.set_line(area.x, area.y, &Line::from_iter(spans), area.width);
    }
}
