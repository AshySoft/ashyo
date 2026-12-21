use ashyo::config::ColorScheme;
use ashyo::view::Loading;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Widget};
use uuid::Uuid;

use super::app::{Act, App, Report, Selection};
use super::board::Board;
use super::chat::{Blocks, Key};
use super::commands::{COMMANDS, argument_hint};
use super::completion::LIMIT;
use super::editor::Grid;
use super::format::{cut, truncate, width, wrap_words};
use super::scroll::{LIST_CHROME, PAD, cover, draw_list, follow_row};
use super::session::Session;
use super::status;
use super::surface::Surface;
use super::theme::{self, P, bold, fg, highlight};
use super::transcript::Drawn;

pub const MIN_WIDTH: u16 = 24;
pub const MIN_HEIGHT: u16 = 12;

const MIN_TRANSCRIPT_ROWS: i32 = 6;
const MAX_BODY_ROWS: i32 = 12;
const FIXED_ROWS: i32 = 5;
const TRANSCRIPT_GUTTER: u16 = 3;

const ACTS_WIDTH: usize = 2 * Act::ALL.len() - 1;

type Tip = (Rect, &'static str);

fn draw_acts(
    buffer: &mut Buffer,
    (x, y): (u16, u16),
    hidden: bool,
    (first, last, itemizes): (bool, bool, bool),
    pointer: Option<Position>,
) -> (Vec<(Rect, Act)>, Option<Tip>) {
    let (mut acts, mut tip) = (Vec::new(), None);
    for (n, act) in (0..).step_by(2).zip(Act::ALL) {
        let cell = Rect::new(x + n, y, 1, 1);
        let (letter, name) = match act {
            Act::Copy => ("c", "copy"),
            Act::Itemize => ("i", "itemize"),
            Act::Edit => ("e", "edit"),
            Act::Up => ("u", "move up"),
            Act::Down => ("d", "move down"),
            Act::Hide if hidden => ("s", "unhide"),
            Act::Hide => ("h", "hide"),
            Act::Delete => ("x", "delete"),
        };
        let dead = (act == Act::Up && first) || (act == Act::Down && last) || (act == Act::Itemize && !itemizes);
        let lit = !dead && pointer.is_some_and(|at| cell.contains(at));
        buffer[(cell.x, y)].set_symbol(letter).set_style(fg(if lit { P.accent } else { P.muted }));
        tip = tip.or(lit.then_some((cell, name)));
        if !dead {
            acts.push((cell, act));
        }
    }
    (acts, tip)
}

fn draw_tip(buffer: &mut Buffer, (cell, name): Tip, (left, text, rows): (u16, u16, u16)) {
    let y = if cell.y == 0 { 1 } else { cell.y - 1 };
    let label = format!(" {name} ");
    let cells = width(&label) as u16;
    if y >= rows || cells > text {
        return;
    }
    let x = cell.x.saturating_sub(cells / 2).clamp(left, left + text - cells);
    buffer.set_line(x, y, &Line::styled(label, fg(P.text).bg(P.shadow)), cells);
}
pub const PAGE: usize = 150;
const NOTE_ROWS: usize = 2;
const FOOTER_CHROME: usize = 2;

pub const IDLE_QUIT_QUESTION: &str = "Quit? [y/N]";
const OPEN: [&str; 3] = ["a generation is running", "a message edit is open", "the text editor has unsaved changes"];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Layout {
    pub transcript: u16,
    pub prompt: u16,
    pub refusal: u16,
    pub body: u16,
    pub dock: u16,
}

impl Layout {
    pub fn new(height: u16, asked: bool, refused: bool, text: usize, rows: usize) -> Layout {
        let height = i32::from(height);
        let (prompt, refusal) = (u16::from(asked), u16::from(refused));
        let avail = height - i32::from(prompt + refusal) - FIXED_ROWS;
        let cap = (height / 4).min(MAX_BODY_ROWS).min(avail - MIN_TRANSCRIPT_ROWS);
        let body = (text as i32).clamp(1, cap.max(1));
        let transcript = (avail - body).max(0) as u16;
        let dock = rows.min(LIMIT).min(usize::from(transcript + refusal + 1)) as u16;
        Layout { transcript, prompt, refusal, body: body as u16, dock }
    }

    pub fn visible(&self) -> u16 {
        self.transcript.min(self.dock_top())
    }

    pub fn prompt_top(&self) -> u16 {
        self.transcript
    }

    pub fn refusal_top(&self) -> u16 {
        self.prompt_top() + self.prompt
    }

    pub fn composer_top(&self) -> u16 {
        self.refusal_top() + self.refusal
    }

    pub fn text_top(&self) -> u16 {
        self.composer_top() + 2
    }

    pub fn dock_top(&self) -> u16 {
        self.composer_top() + 1 - self.dock
    }

    pub fn status_top(&self) -> u16 {
        self.text_top() + self.body + 1
    }
}

pub fn box_areas(screen: Rect, width: u16) -> (Rect, Rect, Rect) {
    let height = screen.height * 3 / 4;
    let area = Rect::new((screen.width - width) / 2, (screen.height - height) / 2, width, height);
    let content = Rect::new(area.x + 2, area.y + 1, area.width.saturating_sub(4), area.height.saturating_sub(2));
    let title = Rect { height: 1, ..content };
    let window = Rect { y: content.y + 2, height: content.height.saturating_sub(2), ..content };
    (area, title, window)
}

pub fn width_at(screen: u16) -> usize {
    usize::from(screen.saturating_sub(2 * TRANSCRIPT_GUTTER)).min(PAGE)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Footer {
    pub note: Option<Line<'static>>,
    pub notice: Option<Line<'static>>,
    pub question: Option<String>,
}

fn footer_lines(footer: &Footer, window: Rect) -> Vec<Line<'static>> {
    let (width, rows) = (usize::from(window.width), usize::from(window.height));
    let wrap = |note: &Option<Line<'static>>, room: usize| -> Vec<Line<'static>> {
        note.as_ref().map_or_else(Vec::new, |note| {
            let rows = cut(wrap_words(&note.to_string(), width), room.min(NOTE_ROWS), width);
            rows.into_iter().map(|row| Line::styled(row, note.style)).collect()
        })
    };
    let question: Vec<Line> =
        footer.question.iter().map(|text| Line::styled(truncate(text, width), fg(P.warning))).collect();
    let notice = wrap(&footer.notice, NOTE_ROWS);
    let note = wrap(&footer.note, rows.saturating_sub(FOOTER_CHROME + notice.len() + question.len()));
    let lines = [note, notice, question].concat();
    if lines.is_empty() { lines } else { [vec![Line::default()], lines].concat() }
}

fn draw_footer(buffer: &mut Buffer, footer: &Footer, window: Rect) {
    let lines = footer_lines(footer, window);
    for (y, line) in (window.bottom() - lines.len() as u16..).zip(&lines) {
        buffer.set_line(window.x, y, line, window.width);
    }
}

impl App {
    pub fn scheme(&self) -> ColorScheme {
        (self.boxes.last().and_then(|surface| surface.board()?.previewed_scheme())).unwrap_or(self.ui.color_scheme)
    }

    pub fn too_small(&self) -> bool {
        self.size.0 < MIN_WIDTH || self.size.1 < MIN_HEIGHT
    }

    pub fn reading(&self) -> Option<u16> {
        (self.transcript_width() == PAGE).then(|| (self.size.0 - PAGE as u16) / 2)
    }

    pub fn transcript_left(&self) -> u16 {
        self.reading().unwrap_or(TRANSCRIPT_GUTTER)
    }

    pub fn transcript_width(&self) -> usize {
        width_at(self.size.0)
    }

    pub fn center(&self) -> Rect {
        let x = self.transcript_left() - TRANSCRIPT_GUTTER;
        Rect::new(x, 0, self.transcript_width() as u16 + 2 * TRANSCRIPT_GUTTER, self.size.1)
    }

    fn quit_question(&self) -> String {
        let unsaved = self.boxes.iter().filter_map(Surface::board).any(Board::unsaved_text);
        let open = [self.streaming(), self.editing(), unsaved];
        let named: Vec<&str> = OPEN.into_iter().zip(open).filter_map(|(what, on)| on.then_some(what)).collect();
        let Some((last, rest)) = named.split_last() else {
            return IDLE_QUIT_QUESTION.to_owned();
        };
        let listed = if rest.is_empty() { (*last).to_owned() } else { format!("{} and {last}", rest.join(", ")) };
        let mut question = format!("{listed}. Quit anyway? [y/N]");
        question[..1].make_ascii_uppercase();
        question
    }

    fn reported(&self) -> Option<(String, Color)> {
        match self.notice.as_ref()? {
            Report::Failure(message) => Some((message.clone(), P.error)),
            Report::Notice(message) => Some((message.clone(), P.muted)),
        }
    }

    pub fn aside(&self) -> Option<Line<'static>> {
        let (text, color) =
            if let Some(lined) = self.reported().filter(|_| self.boxes.is_empty() || self.paged_notice()) {
                lined
            } else if let Some(Loading { read, total }) = self.chat()?.loading {
                let count = |turns: usize| status::count(turns as i64);
                (format!("loading {}/{} messages", count(read), count(total)), P.muted)
            } else {
                let forking = self.forking.as_ref()?;
                let (_, label) = self.opening.iter().find(|(id, _)| id == forking)?;
                (format!("Opening {label}…"), P.muted)
            };
        let row = text.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join(" ");
        Some(Line::styled(truncate(&row, self.transcript_width()), fg(color)))
    }

    pub fn transcript_rows(&self) -> usize {
        usize::from(self.layout_with(0).transcript).max(1)
    }

    pub fn box_areas(&self) -> (Rect, Rect, Rect) {
        let screen = self.frame_area();
        let picker = matches!(self.boxes.last(), Some(Surface::Picker(_)));
        box_areas(screen, if picker { screen.width / 2 } else { screen.width * 3 / 4 })
    }

    fn layout_with(&self, dock: usize) -> Layout {
        let width = self.transcript_width();
        let (refused, composer) =
            (self.aside().is_some(), self.composer().map_or(1, |composer| composer.editor.rows(width)));
        Layout::new(self.size.1, self.quit_prompt && self.boxes.is_empty(), refused, composer, dock)
    }

    pub fn lay_out(&mut self) {
        let width = self.transcript_width();
        if let Some(composer) = self.composer_mut() {
            composer.editor.set_width(width);
        }
        let rows = self.dock.as_ref().map_or(0, |dock| dock.rows.len());
        self.layout = self.layout_with(rows);
        if let Some(dock) = &mut self.dock {
            let visible = usize::from(self.layout.dock);
            dock.offset = follow_row(dock.offset, dock.cursor, visible, dock.rows.len());
        }
    }

    pub fn resize(&mut self, size: (u16, u16)) {
        if size != self.size {
            self.size = size;
            if let Some(session) = &mut self.shown {
                session.selection = Selection::default();
            }
        }
    }

    pub fn render(&mut self, frame: &mut Frame) {
        let area = frame.area();
        self.resize((area.width, area.height));
        self.paint(frame.buffer_mut());
        if self.too_small() {
            return;
        }
        self.notice_drawn |= self.layout.refusal_top() < self.layout.dock_top();
        if !self.boxes.is_empty() {
            let (lit, buffer) = (self.box_areas().0, frame.buffer_mut());
            for position in buffer.area.positions().filter(|&position| !lit.contains(position)) {
                let cell = &mut buffer[position];
                (cell.fg, cell.bg) = (theme::dim(cell.fg, P.text), theme::dim(cell.bg, P.base));
            }
        }
    }

    pub fn settle(&mut self) {
        self.paint(&mut Buffer::empty(self.frame_area()));
    }

    fn paint(&mut self, buffer: &mut Buffer) {
        theme::show(self.scheme());
        buffer.set_style(buffer.area, theme::screen());
        if self.too_small() {
            return self.render_resize(buffer);
        }
        self.lay_out();
        buffer.set_style(buffer.area, Style::new().bg(P.shadow));
        buffer.set_style(self.center(), theme::screen());
        self.render_transcript(buffer);
        self.render_prompt(buffer);
        self.render_composer(buffer);
        self.render_dock(buffer);
        let (left, columns) = (self.transcript_left() - 1, self.transcript_width() as u16 + 2);
        let pointer = self.pointer.and_then(|at| self.status_column(at));
        let (status, model) = status::line(self.shown.as_ref(), self.flashed(), self.now(), (columns.into(), pointer));
        self.model_name = model;
        buffer.set_line(left, self.layout.status_top(), &status, columns);
        self.render_box(buffer);
        self.render_search(buffer);
    }

    pub fn search_line(&self) -> Option<(Rect, Rect)> {
        let rows = self.layout.visible().min(1);
        let line = Rect::new(self.transcript_left(), 0, self.transcript_width() as u16, rows);
        (line.height > 0).then_some((Rect { height: rows, ..self.center() }, line))
    }

    fn render_search(&mut self, buffer: &mut Buffer) {
        let Some((taken, line)) = self.search_line() else {
            return self.end_search();
        };
        let ran = self.search_ran();
        let Some(search) = &mut self.search else {
            return;
        };
        cover(buffer, taken, P.base);
        search.line(buffer, line, !ran);
    }

    fn render_resize(&self, buffer: &mut Buffer) {
        let area = buffer.area;
        let (w, h) = self.size;
        let mut short = Vec::new();
        if h < MIN_HEIGHT {
            short.push(format!("{MIN_HEIGHT} rows (have {h})"));
        }
        if w < MIN_WIDTH {
            short.push(format!("{MIN_WIDTH} columns (have {w})"));
        }
        let text = format!("Terminal too small: need at least {}. Please resize.", short.join(" and "));
        let lines: Vec<Line> = wrap_words(&text, w.into())
            .into_iter()
            .map(|line| Line::styled(line, fg(P.error)).alignment(Alignment::Center))
            .collect();
        let top = h.saturating_sub(lines.len() as u16) / 2;
        let rect = Rect::new(0, top, w, h - top).intersection(area);
        Paragraph::new(lines).render(rect, buffer);
    }

    fn render_transcript(&mut self, buffer: &mut Buffer) {
        let scheme = self.scheme();
        self.thoughts.clear();
        (self.acts, self.cards) = (Vec::new(), Vec::new());
        self.editing = Grid::default();
        let pointer = self.pointer.filter(|_| self.boxes.is_empty() && self.confirmation().is_none());
        let searching = self.search.is_some();
        let (left, text) = (self.transcript_left(), self.transcript_width() as u16);
        let Some((session, look, visible)) = self.session() else {
            let waiting = match (self.saving.first(), self.opening.last()) {
                (Some((_, name)), _) => Some(format!("Saving {name}…")),
                (None, Some((_, name))) => Some(format!("Opening {name}…")),
                (None, None) => None,
            };
            if let Some(text) = waiting {
                let line = Line::styled(text, fg(P.muted));
                buffer.set_line(self.transcript_left(), 0, &line, self.transcript_width() as u16);
            }
            return;
        };
        let view = &mut session.transcript;
        if view.current >= view.matches.len() {
            view.current = 0;
        }
        let follow = view.follow;
        session.lay_out(&look, visible);
        if follow {
            session.follow(&look, visible);
        }
        let asked = session.confirmation.as_ref().map(|asked| asked.turn);
        let mut shown = session.window(&look, visible, scheme);
        let at_asked = |shown: &[Drawn], blocks: &Blocks| {
            let mut rows = shown
                .iter()
                .enumerate()
                .filter(|(_, ((block, _), ..))| asked.is_some_and(|turn| blocks.list()[*block].key == Key::Turn(turn)));
            let cut = rows.clone().next().filter(|(_, ((_, row), ..))| *row > 0);
            rows.find(|(_, (_, row, _))| row.header).or(cut).map(|(y, _)| y)
        };
        if let Some(turn) = asked.filter(|_| at_asked(&shown, &session.transcript.blocks).is_none()) {
            session.show_turn(turn, &look, visible);
            shown = session.window(&look, visible, scheme);
        }
        let bounds = session.selection_bounds().filter(|_| session.selection.on);
        let (mut thoughts, mut editing) = (Vec::new(), Grid { columns: usize::from(text), ..Grid::default() });
        let (mut acts, mut cards, mut tip) = (Vec::new(), Vec::<(Rect, Uuid)>::new(), None);
        let over = pointer.filter(|at| (left..left + text).contains(&at.x));
        let hovered = over.and_then(|at| shown.get(usize::from(at.y))).map(|((block, _), ..)| *block);
        for (i, (spot, row, lit)) in shown.iter().enumerate() {
            let y = i as u16;
            if let Key::Turn(turn) = session.transcript.blocks.list()[spot.0].key {
                match cards.last_mut() {
                    Some((area, id)) if *id == turn && area.bottom() == y => area.height += 1,
                    _ => cards.push((Rect::new(left, y, text, 1), turn)),
                }
                let at = session.chat.place(turn);
                let shows = !searching && session.chat.edit.is_none() && hovered == Some(spot.0);
                if let Some(at) =
                    at.filter(|_| shows && row.header && row.line.width() + ACTS_WIDTH < usize::from(text))
                {
                    let ends = (at == 0, at + 1 == session.chat.turns.len(), session.chat.itemizes(at));
                    let x = left + text - ACTS_WIDTH as u16;
                    let (drawn, lit) = draw_acts(buffer, (x, y), session.chat.turns[at].hidden, ends, pointer);
                    acts.extend(drawn.into_iter().map(|(cell, act)| (cell, act, turn)));
                    tip = tip.or(lit);
                }
            }
            buffer.set_line(left, y, &row.line, text + u16::from(row.field.is_some()));
            if let Some(field_row) = row.field {
                if editing.area.height == 0 {
                    (editing.area, editing.row) = (Rect::new(left, y, text + 1, 0), field_row);
                }
                editing.area.height += 1;
            }
            if let Some(message) = row.thought {
                let area = Rect::new(left, y, (row.line.width() as u16).min(text), 1);
                if pointer.is_some_and(|at| area.contains(at)) {
                    buffer.set_style(area, fg(P.text));
                }
                thoughts.push((area, message));
            }
            for (columns, here) in lit {
                let style = if *here {
                    highlight().add_modifier(Modifier::BOLD)
                } else {
                    Style::new().bg(P.search).fg(P.search_text)
                };
                let clip = |column: usize| column.min(usize::from(text)) as u16;
                let (from, to) = (clip(columns.start), clip(columns.end));
                buffer.set_style(Rect::new(left + from, y, to - from, 1), style);
            }
            if let (Some((start, end)), Some(source)) = (bounds, &row.source)
                && ((start.0, start.1)..=(end.0, end.1)).contains(spot)
            {
                let row_width = width(&row.line.to_string());
                let from = if *spot == (start.0, start.1) { start.2 } else { 0 }.max(source.indent);
                let to = if *spot == (end.0, end.1) { end.2 + 1 } else { row_width };
                let to = to.min(row_width).min(usize::from(text));
                if from < to {
                    let cells = Rect::new(left + from as u16, y, (to - from) as u16, 1);
                    buffer.set_style(cells, Style::new().bg(P.selection));
                }
            }
        }
        if let Some(tip) = tip {
            draw_tip(buffer, tip, (left, text, visible as u16));
        }
        let anchor = at_asked(&shown, &session.transcript.blocks);
        (self.thoughts, self.editing, self.acts, self.cards) = (thoughts, editing, acts, cards);
        let asked = self.shown.as_mut().and_then(|session| session.confirmation.as_mut());
        if let (Some(asked), Some(y)) = (asked, anchor) {
            asked.popup.draw(buffer, Rect::new(0, 0, self.size.0, self.layout.visible()), (left, y as u16), P.shadow);
        }
    }

    fn render_prompt(&self, buffer: &mut Buffer) {
        if self.layout.prompt > 0 {
            let line = Line::styled(truncate(&self.quit_question(), self.transcript_width()), fg(P.warning));
            buffer.set_line(self.transcript_left(), self.layout.prompt_top(), &line, self.transcript_width() as u16);
        }
    }

    fn render_composer(&mut self, buffer: &mut Buffer) {
        let top = self.layout.text_top();
        let body = usize::from(self.layout.body);
        let (left, text) = (self.transcript_left(), self.transcript_width() as u16);
        let (aside, focused) = (self.aside(), !self.editing() && self.search.is_none());
        let Some(Session { composer, composer_offset, .. }) = &mut self.shown else {
            return;
        };
        if let Some(line) = aside {
            buffer.set_line(left, self.layout.refusal_top(), &line, text);
        }
        let band = Rect::new(left - 1, top - 1, text + 2, self.layout.body + 2);
        buffer.set_style(band, Style::new().bg(P.shadow));
        let (editor, width) = (&composer.editor, usize::from(text));
        let (total, cursor) = (editor.rows(width), editor.cursor_row(width));
        let offset = follow_row(*composer_offset, cursor, body, total);
        *composer_offset = offset;
        let hint = (self.dock.is_none() && editor.cursor() == editor.text().len())
            .then(|| argument_hint(COMMANDS, editor.text()))
            .flatten();
        for (i, range) in editor.rows_from(width, offset, body).into_iter().enumerate() {
            let y = top + i as u16;
            let mut line = editor.row(range, focused);
            if let Some(hint) = &hint
                && offset + i == cursor
            {
                line.spans.push(Span::styled(hint.clone(), fg(P.muted)));
            }
            buffer.set_line(left, y, &line, text + 1);
        }
    }

    fn render_dock(&self, buffer: &mut Buffer) {
        let Some(dock) = &self.dock else {
            return;
        };
        let (top, text) = (self.layout.dock_top(), self.transcript_width());
        let area = Rect::new(self.transcript_left() - PAD, top, text as u16 + LIST_CHROME, self.layout.dock);
        let gap = 2;
        cover(buffer, area, P.shadow);
        let names = dock.rows.iter().map(|row| width(&row.label));
        let name_width = (names.max().unwrap_or(0)).min(text);
        let description_width = text.saturating_sub(name_width + gap);
        let lines: Vec<Line> = (dock.rows.iter())
            .map(|row| {
                let name = truncate(&row.label, name_width);
                let pad = " ".repeat(name_width.saturating_sub(width(&name)));
                let mut spans = vec![Span::raw(format!("{name}{pad}"))];
                if !row.description.is_empty() && description_width >= 12 {
                    let description = truncate(&row.description, description_width);
                    spans.push(Span::raw(" ".repeat(gap)));
                    spans.push(Span::styled(description, fg(P.muted)));
                }
                Line::from(spans)
            })
            .collect();
        draw_list(buffer, area, &lines, dock.offset, Some((dock.cursor, highlight())));
    }

    fn footer(&self) -> Option<Footer> {
        let surface = self.boxes.last()?;
        let resting = surface.board().and_then(|board| board.notice).map(|notice| (notice.to_owned(), P.muted));
        let notice = self.reported().filter(|_| !self.paged_notice()).or(resting);
        let notice = notice.map(|(text, color)| Line::styled(text, fg(color)));
        Some(Footer { notice, question: self.quit_prompt.then(|| self.quit_question()), ..surface.footer() })
    }

    pub fn box_content(&self) -> Rect {
        let window = self.box_areas().2;
        let footer = self.footer().map_or(0, |footer| footer_lines(&footer, window).len() as u16);
        Rect { height: window.height - footer, ..window }
    }

    fn render_box(&mut self, buffer: &mut Buffer) {
        let (area, title, window) = self.box_areas();
        let (Some(footer), content) = (self.footer(), self.box_content()) else {
            return;
        };
        let Some(surface) = self.boxes.last_mut() else {
            return;
        };
        cover(buffer, area, P.shadow);
        surface.render(buffer, content);
        draw_footer(buffer, &footer, window);
        let name = truncate(&surface.name(), title.width.into());
        let style = bold(P.text).add_modifier(Modifier::BOLD);
        buffer.set_line(title.x, title.y, &Line::styled(name, style), title.width);
    }
}
