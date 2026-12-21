use std::collections::{HashMap, VecDeque};
use std::ops::Range;

use ashyo::config::{ColorScheme, Ui};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use uuid::Uuid;

use super::app::{Action, App, End, Selection};
use super::chat::{Blocks, Chat, Content, Key, Look, Match, Matches, Row, Rows};
use super::format::{self, width};
use super::popup::{self, Outcome};
use super::scroll::follow_row;
use super::search::Search;
use super::session::Session;

fn fold(text: &str) -> (String, Vec<usize>) {
    let mut folded = String::with_capacity(text.len());
    let mut origins = Vec::with_capacity(text.len() + 1);
    for (at, c) in text.char_indices() {
        for lower in c.to_lowercase() {
            folded.push(lower);
            origins.extend(std::iter::repeat_n(at, lower.len_utf8()));
        }
    }
    origins.push(text.len());
    (folded, origins)
}

pub fn fold_into(out: &mut String, text: &str) {
    if text.contains('Σ') {
        out.extend(text.chars().flat_map(char::to_lowercase));
    } else {
        out.push_str(&text.to_lowercase());
    }
}

pub fn folded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    fold_into(&mut out, text);
    out
}

pub fn matches(text: &str, query: &str) -> Vec<Range<usize>> {
    let (needle, _) = fold(query);
    if needle.is_empty() {
        return Vec::new();
    }
    let (folded, origins) = fold(text);
    let mut found = Vec::new();
    let mut at = 0;
    while let Some(i) = folded[at..].find(&needle) {
        let start = at + i;
        let end = start + needle.len();
        found.push(origins[start]..origins[end]);
        at = end;
    }
    found
}

fn plain(key: &KeyEvent) -> bool {
    (key.modifiers - KeyModifiers::SHIFT).is_empty()
}

fn anchored(old: &Blocks, new: &Blocks, anchor: Option<&(Key, usize)>, hint: usize) -> (usize, usize) {
    let Some((key, row)) = anchor else {
        return (0, 0);
    };
    if let Some(at) = new.place(key, hint) {
        return (at, (*row).min(new.height(at).saturating_sub(1)));
    }
    let Some(was) = old.position(key) else {
        return (0, 0);
    };
    let places: HashMap<&Key, usize> = new.list().iter().enumerate().map(|(at, block)| (&block.key, at)).collect();
    let old = old.list();
    (old.range(was + 1..).chain(old.range(..was).rev()))
        .find_map(|block| places.get(&block.key))
        .map_or((0, 0), |&at| (at, 0))
}

pub type Spot = (usize, usize);

pub type Point = (usize, usize, usize);

type Editing = (u64, usize, Option<Range<usize>>, bool);

#[derive(PartialEq)]
pub struct Shown {
    revised: u64,
    edit: Option<Editing>,
    blocks: u64,
    visible: usize,
    place: (Option<(Key, usize)>, usize, bool),
    width: usize,
    ui: Ui,
    scheme: ColorScheme,
    zone: jiff::tz::TimeZone,
    query: String,
    current: Option<Match>,
}

pub type Lit = (Range<usize>, bool);

pub type Drawn = (Spot, Row, Vec<Lit>);

pub type Kept = (Shown, Vec<Drawn>);

fn lit(content: &Content, said: &str, found: &[Range<usize>], here: Option<usize>) -> Vec<Lit> {
    let range = &content.range;
    let column = |at: usize, end: bool| {
        let shown = content.lead + said.get(range.start..at).map_or(0, width);
        match content.cut {
            Some(cut) if shown > cut => (cut + usize::from(end), true),
            _ => (shown, false),
        }
    };
    let mut lit = Vec::new();
    for (n, found) in found.iter().enumerate() {
        let (start, end) = (found.start.max(range.start), found.end.min(range.end));
        if start >= end {
            continue;
        }
        let ((from, _), (to, cut)) = (column(start, false), column(end, true));
        lit.push((from..to, Some(n) == here));
        if cut {
            if here.is_some_and(|current| current > n) {
                lit.push((to - 1..to, true));
            }
            break;
        }
    }
    lit
}

fn built(chat: &Chat, blocks: &mut Blocks, at: usize, look: &Look) -> Rows {
    let rows = chat.block_rows(&blocks.list()[at], look);
    blocks.measure(at, rows.drawn.len());
    rows
}

fn measured(chat: &Chat, blocks: &mut Blocks, at: usize, look: &Look) -> usize {
    let total = chat.block_height(&blocks.list()[at], look);
    blocks.measure(at, total);
    total
}

impl Session {
    pub fn lay_out(&mut self, look: &Look, visible: usize) {
        let (chat, view, selection) = (&self.chat, &mut self.transcript, &mut self.selection);
        let blocks = &mut view.blocks;
        let hint = blocks.locate(view.top).map_or(0, |(at, _)| at);
        let was = (view.anchor.as_ref()).and_then(|(key, row)| Some((blocks.place(key, hint)?, *row)));
        let raised = blocks.raised();
        let next = chat.arrange(blocks, look);
        let raised = blocks.raised() - raised;
        let (hint, was) = (hint + raised, was.map(|(at, row)| (at + raised, row)));
        let (at, row) = match next {
            Some(next) => {
                let place = anchored(blocks, &next, view.anchor.as_ref(), hint);
                blocks.adopt(next);
                place
            }
            None => match (view.anchor.as_ref(), was, blocks.len().checked_sub(1)) {
                (Some((key, _)), Some((was, row)), Some(last)) if blocks.place(key, hint).is_none() => {
                    let at = was.min(last);
                    (at, row.min(blocks.height(at).saturating_sub(1)))
                }
                _ => anchored(blocks, blocks, view.anchor.as_ref(), hint),
            },
        };
        let mut kept = true;
        for end in [&mut selection.anchor, &mut selection.head].into_iter().flatten() {
            match blocks.place(&end.key, end.at + raised) {
                Some(at) => end.at = at,
                None => kept = false,
            }
        }
        if !kept {
            *selection = Selection::default();
        }
        view.anchor = blocks.list().get(at).map(|block| (block.key, row));
        view.top = match view.anchor {
            Some(_) if !view.pinned => blocks.start(at) + row,
            _ => blocks.total().saturating_sub(visible),
        };
    }

    pub fn follow(&mut self, look: &Look, visible: usize) {
        let (chat, view) = (&self.chat, &mut self.transcript);
        view.follow = false;
        let blocks = &mut view.blocks;
        let edited = chat.edit.as_ref().and_then(|edit| chat.place(edit.turn));
        let Some(at) = edited.and_then(|turn| chat.block_at(blocks, turn)) else {
            return;
        };
        let rows = built(chat, blocks, at, look);
        blocks.settle();
        if let Some(cursor) = rows.cursor {
            let top = follow_row(view.top, blocks.start(at) + cursor, visible, blocks.total());
            self.place_window(top, look, visible);
        }
    }

    fn shown(&self, look: &Look, visible: usize, scheme: ColorScheme) -> Option<Shown> {
        let Session { chat, transcript: view, .. } = self;
        if chat.live.is_some() {
            return None;
        }
        let edit = (chat.edit.as_ref()).map(|edit| (&edit.field.editor, edit.focused));
        let edit = edit.map(|(field, focused)| (field.changed(), field.cursor(), field.selection(), focused));
        Some(Shown {
            revised: chat.revised(),
            edit,
            blocks: view.blocks.version(),
            visible,
            place: (view.anchor, view.top, view.pinned),
            width: look.width,
            ui: look.ui.clone(),
            scheme,
            zone: format::zone(),
            query: view.query.clone(),
            current: view.matches.get(view.current),
        })
    }

    fn highlighted(&self, shown: Vec<(Spot, Row)>) -> Vec<Drawn> {
        let Session { chat, transcript: view, .. } = self;
        let current = view.matches.get(view.current);
        let mut line: Option<(_, String, Vec<Range<usize>>)> = None;
        let mut drawn = Vec::with_capacity(shown.len());
        for (spot, row) in shown {
            let Some(content) = row.content.as_ref().filter(|_| !view.query.is_empty()) else {
                drawn.push((spot, row, Vec::new()));
                continue;
            };
            let at = (spot.0, content.line);
            let block = &view.blocks.list()[at.0];
            let (_, said, found) = match line.take() {
                Some(kept) if kept.0 == at => line.insert(kept),
                _ => {
                    let said = chat.rendered_line(block, at.1).unwrap_or_default();
                    let found = matches(&said, &view.query);
                    line.insert((at, said, found))
                }
            };
            let here = current
                .filter(|&(_, message, line, _)| line == at.1 && chat.message_id(block) == Some(message))
                .map(|(.., nth)| nth);
            let lit = lit(content, said, found, here);
            drawn.push((spot, row, lit));
        }
        drawn
    }

    pub fn window(&mut self, look: &Look, visible: usize, scheme: ColorScheme) -> Vec<Drawn> {
        if let Some((shown, rows)) = &self.kept
            && self.shown(look, visible, scheme).as_ref() == Some(shown)
        {
            return rows.clone();
        }
        let (chat, view) = (&self.chat, &mut self.transcript);
        let blocks = &mut view.blocks;
        let mut shown = VecDeque::new();
        let mut first = None;
        if blocks.len() > 0 && visible > 0 {
            let (pinned, count) = (view.pinned, blocks.len());
            let (mut at, row) =
                if pinned { (count - 1, usize::MAX) } else { blocks.locate(view.top).unwrap_or((0, 0)) };
            let total = measured(chat, blocks, at, look);
            let mut row = if pinned { total } else { row.min(total.saturating_sub(1)) };
            let from = row.saturating_sub(visible);
            let mut above = chat.block_rows_in(&blocks.list()[at], look, from..(row + visible).min(total));
            shown.extend(above.drain(row - from..).enumerate().map(|(n, each)| ((at, row + n), each)));
            let mut next = at;
            while shown.len() < visible && next + 1 < count {
                next += 1;
                let total = measured(chat, blocks, next, look);
                let rows = chat.block_rows_in(&blocks.list()[next], look, 0..(visible - shown.len()).min(total));
                shown.extend(rows.into_iter().enumerate().map(|(n, each)| ((next, n), each)));
            }
            while shown.len() < visible {
                if let Some(each) = above.pop() {
                    row -= 1;
                    shown.push_front(((at, row), each));
                } else if at > 0 {
                    at -= 1;
                    row = measured(chat, blocks, at, look);
                    let from = row.saturating_sub(visible - shown.len());
                    above = chat.block_rows_in(&blocks.list()[at], look, from..row);
                } else {
                    break;
                }
            }
            first = Some((at, row));
        }
        blocks.settle();
        view.anchor = first.map(|(at, row)| (blocks.list()[at].key, row));
        view.top = first.map_or(0, |(at, row)| blocks.start(at) + row);
        shown.truncate(visible);
        let drawn = self.highlighted(shown.into());
        self.kept = self.shown(look, visible, scheme).map(|key| (key, drawn.clone()));
        drawn
    }

    fn place_match(&mut self, look: &Look, visible: usize) {
        let (chat, view) = (&self.chat, &mut self.transcript);
        let Some((turn, _, line, nth)) = view.matches.get(view.current) else {
            return;
        };
        let Some(at) = chat.place(turn).and_then(|turn| chat.block_at(&view.blocks, turn)) else {
            return;
        };
        let rows = built(chat, &mut view.blocks, at, look).drawn;
        view.blocks.settle();
        let said = chat.rendered_line(&view.blocks.list()[at], line).unwrap_or_default();
        let start = matches(&said, &view.query).get(nth).map_or(0, |found| found.start);
        let on_line =
            |row: &Row| row.content.as_ref().filter(|shown| shown.line == line).map(|shown| shown.range.start);
        let Some(first) = rows.iter().position(|row| on_line(row).is_some()) else {
            return;
        };
        let before = rows[first..].iter().map_while(on_line).take_while(|&from| from <= start).count();
        let row = view.blocks.start(at) + first + before.saturating_sub(1);
        self.place_window(row.saturating_sub(1), look, visible);
    }

    pub fn scroll(&mut self, rows: isize, look: &Look, visible: usize) {
        let (chat, blocks) = (&self.chat, &mut self.transcript.blocks);
        let Some((mut at, row)) = blocks.locate(self.transcript.top) else {
            return;
        };
        let height = |blocks: &mut Blocks, at: usize| built(chat, blocks, at, look).drawn.len() as isize;
        let mut row = row as isize + rows;
        while row < 0 && at > 0 {
            at -= 1;
            row += height(blocks, at);
        }
        while at + 1 < blocks.len() && row >= height(blocks, at) {
            row -= blocks.height(at) as isize;
            at += 1;
        }
        blocks.settle();
        let top = blocks.start(at) + row.max(0) as usize;
        self.place_window(top, look, visible);
    }

    pub fn place_window(&mut self, offset: usize, look: &Look, visible: usize) {
        let (chat, view) = (&self.chat, &mut self.transcript);
        let blocks = &mut view.blocks;
        if let Some((mut at, row)) = blocks.locate(offset) {
            let mut covered = built(chat, blocks, at, look).drawn.len().saturating_sub(row);
            while covered < visible && at + 1 < blocks.len() {
                at += 1;
                covered += built(chat, blocks, at, look).drawn.len();
            }
            blocks.settle();
        }
        let last = blocks.total().saturating_sub(visible);
        view.top = offset.min(last);
        view.pinned = view.top >= last;
        view.anchor = blocks.locate(view.top).map(|(at, row)| (blocks.list()[at].key, row));
    }

    pub fn show_turn(&mut self, turn: Uuid, look: &Look, visible: usize) {
        let Some(turn) = self.chat.place(turn) else {
            return;
        };
        let blocks = &self.transcript.blocks;
        if let Some(at) = self.chat.block_at(blocks, turn) {
            let start = blocks.start(at);
            self.place_window(start, look, visible);
        }
    }

    pub fn selection_bounds(&self) -> Option<(Point, Point)> {
        let spot = |end: &Option<End>| end.as_ref().map(|end| (end.at, end.row, end.column));
        let (a, b) = (spot(&self.selection.anchor)?, spot(&self.selection.head)?);
        Some(if b < a { (b, a) } else { (a, b) })
    }
}

impl App {
    pub fn look(&self) -> Look<'_> {
        Look { width: self.transcript_width(), now: self.now(), ui: &self.ui }
    }

    pub fn session(&mut self) -> Option<(&mut Session, Look<'_>, usize)> {
        let Look { width, now, .. } = self.look();
        let visible = usize::from(self.layout.transcript);
        Some((self.shown.as_mut()?, Look { width, now, ui: &self.ui }, visible))
    }

    fn find(&mut self, query: &str) {
        let workers = self.search_workers;
        let Some((session, look, visible)) = self.session() else {
            return;
        };
        session.lay_out(&look, visible);
        let Session { chat, transcript: view, .. } = session;
        view.found = Some(chat.stamp());
        view.matches = chat.found(query, workers, look.ui.verbose);
    }

    pub fn fold(&mut self, message: Uuid) {
        let Some(Session { chat, transcript, .. }) = &mut self.shown else {
            return;
        };
        chat.fold(message);
        transcript.pinned = false;
        let query = transcript.query.clone();
        if !query.is_empty() {
            let before = std::mem::take(&mut transcript.matches);
            self.find(&query);
            if let Some(Session { transcript: view, .. }) = &mut self.shown {
                view.current = view.matches.moved(&before, message, view.current);
            }
        }
    }

    pub fn scroll_end(&mut self, top: bool) {
        if top {
            if let Some((session, look, visible)) = self.session() {
                session.place_window(0, &look, visible);
            }
        } else if let Some(view) = self.transcript_mut() {
            view.pinned = true;
        }
    }

    pub fn open_search(&mut self) {
        if self.chat().is_none_or(|chat| chat.loading.is_some() || chat.edit.is_some()) {
            return;
        }
        (self.dock, self.search) = (None, Some(Search::default()));
    }

    pub fn search_ran(&self) -> bool {
        self.transcript().is_some_and(|view| !view.query.is_empty())
    }

    pub fn search_key(&mut self, key: KeyEvent) {
        let ran = self.search_ran();
        let Some(search) = &mut self.search else {
            return;
        };
        let bare = key.modifiers.is_empty();
        match key.code {
            KeyCode::Esc if bare => self.end_search(),
            KeyCode::Char('n') if ran && plain(&key) => self.jump_match(1),
            KeyCode::Char('N') if ran && plain(&key) => self.jump_match(-1),
            _ if ran => {}
            KeyCode::Enter if bare && !search.is_empty() => {
                let query = search.text().to_owned();
                self.search(query);
            }
            _ => {
                search.edit(key);
            }
        }
    }

    pub fn end_search(&mut self) {
        self.search = None;
        if let Some(view) = self.transcript_mut() {
            (view.query, view.matches, view.found, view.current) = (String::new(), Matches::default(), None, 0);
        }
    }

    pub fn search(&mut self, query: String) {
        self.lay_out();
        self.find(&query);
        let Some((session, look, visible)) = self.session() else {
            return;
        };
        (session.transcript.query, session.transcript.current) = (query, 0);
        session.place_match(&look, visible);
    }

    fn jump_match(&mut self, delta: isize) {
        self.lay_out();
        let Some(view) = self.transcript() else {
            return;
        };
        if self.chat().map(Chat::stamp).is_none_or(|stamp| Some(stamp) != view.found) {
            let query = view.query.clone();
            self.find(&query);
        }
        let Some((session, look, visible)) =
            self.session().filter(|(session, ..)| !session.transcript.matches.is_empty())
        else {
            return;
        };
        let view = &mut session.transcript;
        let current = view.current as isize + delta;
        view.current = current.rem_euclid(view.matches.len() as isize) as usize;
        session.place_match(&look, visible);
    }

    pub fn recheck_confirmation(&mut self) {
        if let Some(Session { chat, confirmation, .. }) = &mut self.shown
            && confirmation.as_ref().is_some_and(|asked| !chat.actionable(asked.turn))
        {
            *confirmation = None;
        }
    }

    pub fn confirmation_key(&mut self, key: KeyEvent) {
        let Some(Session { confirmation: open, .. }) = &mut self.shown else {
            return;
        };
        let Some(asked) = open else {
            return;
        };
        match asked.popup.handle_key(key) {
            Outcome::None | Outcome::Gave(_) => {}
            Outcome::Chose(popup::DELETE) => {
                if let Some(asked) = open.take() {
                    self.perform(Action::DeleteTurns(vec![asked.turn]));
                }
            }
            Outcome::Back | Outcome::Chose(_) => *open = None,
        }
    }

    pub fn edit_key(&mut self, key: &KeyEvent) -> bool {
        let width = self.transcript_width();
        let Some(Session { chat, transcript, .. }) = &mut self.shown else {
            return false;
        };
        let Some(edit) = &mut chat.edit else {
            return false;
        };
        edit.field.editor.set_width(width.max(1));
        match chat.edit_key(*key) {
            Some(command) => {
                transcript.follow = true;
                self.run(command);
                true
            }
            None => false,
        }
    }
}
