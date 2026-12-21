use std::borrow::Cow;

use ashyo::context::{self, EvictionStrategy, ItemizedPrompt, Overview, Pace, SkipReason};
use ashyo::runtime::{self, Answer, Preview, Runtime};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

use super::app::{Action, Command, Generate};
use super::board::LOADING;
use super::format::{self, grouped, wrap, wrap_ranges};
use super::reader::{Built, Reader, Rows, scrolled};
use super::scroll::{PAD, follow_row};
use super::status::percent_of;
use super::surface::{Answered, Pane};
use super::tabs;
use super::theme::{P, bold, fg, highlight};

const BAR_CELLS: usize = 24;

pub const VIEWS: [(View, &str); 3] =
    [(View::Overview, "Overview"), (View::Breakdown, "Breakdown"), (View::Prompt, "Prompt as sent")];

const MOVED_NOTE: &str =
    "Moved after it was generated. This is the context it was generated from, not its context now.";

pub struct Inspector {
    pub preview: Option<Box<Preview>>,
    pub generate: Generate,
    pub offset: usize,
    pub loading: Option<u64>,
    rows: Rows,
}

impl Inspector {
    pub fn loading(generate: Generate, request: u64) -> Inspector {
        Inspector { preview: None, generate, offset: 0, loading: Some(request), rows: Rows::default() }
    }

    pub fn new(preview: Preview, generate: Generate) -> Inspector {
        Inspector { preview: Some(Box::new(preview)), generate, offset: 0, loading: None, rows: Rows::default() }
    }
}

impl Pane for Inspector {
    fn name(&self) -> Cow<'_, str> {
        Cow::Borrowed("Prompt inspector")
    }

    fn render(&mut self, buffer: &mut Buffer, window: Rect) {
        if self.loading.is_some() {
            buffer.set_line(window.x, window.y, &Line::styled(LOADING, fg(P.muted)), window.width);
            return;
        }
        let artifact = self.preview.as_ref().map_or("", |preview| preview.prompt.artifact.as_str());
        if !self.rows.fits(window) {
            self.rows = Rows::fitted(window, |width| (Vec::new(), Vec::new(), wrap_ranges(artifact, width)));
        }
        self.offset = self.rows.draw(buffer, window, artifact, self.offset);
    }

    fn handle_key(&mut self, key: KeyEvent, window: Rect) -> Command {
        match key.code {
            KeyCode::Enter => match &self.preview {
                Some(preview) => Command::Do(Action::Previewed(self.generate.clone(), preview.clone())),
                None => Command::None,
            },
            KeyCode::Esc => Command::Back,
            _ => {
                if let Some(offset) = scrolled(self.offset, key, usize::from(window.height)) {
                    self.offset = offset;
                }
                Command::None
            }
        }
    }

    fn wheel(&mut self, _x: u16, _y: u16, rows: isize, _window: Rect) {
        self.offset = self.offset.saturating_add_signed(rows);
    }

    fn awaits(&self, request: u64) -> bool {
        self.loading == Some(request)
    }

    fn answer(&mut self, _runtime: &Runtime, answer: runtime::Result<Answer>) -> Answered {
        match answer {
            Ok(Answer::Inspection(inspection)) => {
                *self = Inspector::new(*inspection, self.generate.clone());
                Answered::Kept
            }
            Ok(_) => Answered::Kept,
            Err(e) => Answered::Closed(e),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Overview,
    Breakdown,
    Prompt,
}

pub struct Itemization {
    pub inspected: context::Itemization,
    pub view: View,
    pub reader: Reader,
    pub cursor: usize,
    pub expanded: Vec<bool>,
}

fn prompted(itemization: &context::Itemization) -> Option<&ItemizedPrompt> {
    itemization.prompt.as_ref().filter(|prompt| !prompt.items.is_empty())
}

fn artifact(itemization: &context::Itemization) -> &str {
    prompted(itemization).map_or("", |prompt| &prompt.artifact)
}

impl Itemization {
    pub fn new(itemization: context::Itemization) -> Itemization {
        let count = itemization.prompt.as_ref().map_or(0, |prompt| prompt.items.len());
        Itemization {
            inspected: itemization,
            view: View::Overview,
            reader: Reader::default(),
            cursor: 0,
            expanded: vec![false; count],
        }
    }

    fn prompt(&self) -> Option<&ItemizedPrompt> {
        prompted(&self.inspected)
    }

    fn items(&self) -> &[context::Item] {
        self.prompt().map_or(&[], |prompt| &prompt.items)
    }

    fn available(&self, view: View) -> bool {
        match view {
            View::Overview => true,
            View::Breakdown => self.prompt().is_some(),
            View::Prompt => !artifact(&self.inspected).is_empty(),
        }
    }

    fn tabs(&self) -> Vec<(&'static str, bool)> {
        VIEWS.iter().map(|&(view, label)| (label, self.available(view))).collect()
    }

    fn current(&self) -> usize {
        VIEWS.iter().position(|&(view, _)| view == self.view).unwrap_or(0)
    }

    fn show(&mut self, at: usize) {
        if at == self.current() {
            return;
        }
        self.view = VIEWS[at].0;
        self.reader = Reader::default();
    }

    fn lines(&self, width: usize) -> Built {
        let mut lines = vec![Line::default()];
        if self.inspected.moved && self.inspected.prompt.is_some() {
            lines.extend(wrap(MOVED_NOTE, width).into_iter().map(|line| Line::styled(line, fg(P.muted))));
            lines.push(Line::default());
        }
        let Some(prompt) = self.prompt() else {
            lines.push(Line::raw("Nothing to show for this message."));
            return (lines, Vec::new(), Vec::new());
        };
        let (mut headers, mut rows) = (Vec::new(), Vec::new());
        match self.view {
            View::Overview => lines.extend(overview(prompt, self.inspected.pace, width)),
            View::Breakdown => headers = self.breakdown(prompt, width, &mut lines),
            View::Prompt => rows = wrap_ranges(&prompt.artifact, width),
        }
        (lines, headers, rows)
    }

    pub fn select_all(&mut self) {
        self.reader.select_all(artifact(&self.inspected));
    }

    fn breakdown(&self, prompt: &ItemizedPrompt, width: usize, lines: &mut Vec<Line<'static>>) -> Vec<usize> {
        let (width, pad) = (width.saturating_sub(usize::from(2 * PAD)), " ".repeat(usize::from(PAD)));
        let open = |index| self.expanded.get(index).copied().unwrap_or(false);
        let rows: Vec<_> = (prompt.items.iter().enumerate())
            .map(|(index, item)| {
                let estimate =
                    item.candidate.estimate.value.map_or_else(|| "—".to_owned(), |value| tokens(value.max(0)));
                (format!("{} {}", if open(index) { "▼" } else { "▶" }, item.presentation.header), estimate)
            })
            .collect();
        let counts = rows.iter().map(|(_, estimate)| format::width(estimate)).max().unwrap_or(0);
        let labels = rows.iter().map(|(title, _)| format::width(title)).max().unwrap_or(0);
        let labels = labels.min(width / 2).min(width.saturating_sub(counts + 4));
        let room = width.saturating_sub(labels + 4 + counts);
        let mut headers = Vec::new();
        for (index, (item, (title, estimate))) in prompt.items.iter().zip(rows).enumerate() {
            let (open, content) = (open(index), &item.candidate.content);
            let title = format::truncate(&title, labels);
            let title = format!("{title}{}", " ".repeat(labels + 2 - format::width(&title)));
            let preview = if open { String::new() } else { format::truncate(&content.replace('\n', " "), room) };
            let used = format::width(&title) + format::width(&preview) + format::width(&estimate);
            let header = vec![
                Span::raw(pad.clone()),
                Span::styled(title, Style::new().add_modifier(Modifier::BOLD)),
                Span::styled(preview, fg(P.muted)),
                Span::raw(" ".repeat(width.saturating_sub(used))),
                Span::raw(format!("{estimate}{pad}")),
            ];
            headers.push(lines.len());
            lines.push(Line::from(header));
            if open {
                let eviction = item.presentation.eviction.label();
                let provenance =
                    format!("{} · {eviction} · {}", item.origin(), item.candidate.provenance.trigger_label());
                for line in wrap(&provenance, width.saturating_sub(2)) {
                    lines.push(Line::styled(format!("{pad}  {line}"), fg(P.muted)));
                }
                for line in wrap(content, width.saturating_sub(2)) {
                    lines.push(Line::raw(format!("{pad}  {line}")));
                }
            }
        }
        headers
    }
}

impl Pane for Itemization {
    fn name(&self) -> Cow<'_, str> {
        Cow::Borrowed("Prompt itemization")
    }

    fn render(&mut self, buffer: &mut Buffer, window: Rect) {
        let (bar, window) = tabs::split(window);
        tabs::draw(buffer, bar, &self.tabs(), self.current());
        if !self.reader.rows.fits(window) {
            self.reader.rows = Rows::fitted(window, |width| self.lines(width.max(1)));
        }
        let artifact = artifact(&self.inspected);
        self.reader.offset = self.reader.rows.draw(buffer, window, artifact, self.reader.offset);
        let header = self.reader.rows.headers.get(self.cursor).and_then(|row| row.checked_sub(self.reader.offset));
        if let Some(y) = header.filter(|&y| y < usize::from(window.height)) {
            buffer.set_style(Rect { y: window.y + y as u16, height: 1, ..window }, highlight());
        }
        self.reader.paint_selection(buffer, window, artifact);
    }

    fn handle_key(&mut self, key: KeyEvent, window: Rect) -> Command {
        let window = tabs::split(window).1;
        let visible = usize::from(window.height);
        match key.code {
            KeyCode::Esc => return Command::Back,
            _ if let Some(at) = tabs::step(&self.tabs(), self.current(), key) => self.show(at),
            KeyCode::Char('a') if key.modifiers == KeyModifiers::CONTROL && self.view == View::Prompt => {
                self.select_all();
            }
            KeyCode::Up | KeyCode::Down if self.view == View::Breakdown => {
                let last = self.items().len().saturating_sub(1);
                self.cursor =
                    if key.code == KeyCode::Up { self.cursor.saturating_sub(1) } else { (self.cursor + 1).min(last) };
                if let Some(&row) = self.reader.rows.headers.get(self.cursor) {
                    self.reader.offset = follow_row(self.reader.offset, row, visible, self.reader.rows.total());
                }
            }
            KeyCode::Enter if self.view == View::Breakdown => {
                if let Some(open) = self.expanded.get_mut(self.cursor) {
                    *open = !*open;
                    self.reader.rows.stale();
                }
            }
            _ => {
                if let Some(offset) = scrolled(self.reader.offset, key, visible) {
                    self.reader.offset = offset;
                }
            }
        }
        Command::None
    }

    fn text(&self) -> Option<&str> {
        self.reader.selected(artifact(&self.inspected))
    }

    fn clear_selection(&mut self) {
        self.reader.clear();
    }

    fn wheel(&mut self, _x: u16, _y: u16, rows: isize, _window: Rect) {
        self.reader.offset = self.reader.offset.saturating_add_signed(rows);
    }

    fn click(&mut self, x: u16, y: u16, window: Rect) -> (bool, Command) {
        let (bar, window) = tabs::split(window);
        self.reader.clear();
        let dragging = self.view == View::Prompt && self.reader.select_at(artifact(&self.inspected), x, y, window);
        if let Some(at) = tabs::hit(bar, &self.tabs(), self.current(), x, y) {
            self.show(at);
        }
        (dragging, Command::None)
    }

    fn drag_to(&mut self, x: u16, y: u16, window: Rect) {
        self.reader.extend_to(artifact(&self.inspected), x, y, tabs::split(window).1);
    }
}

enum Entry {
    Row(String, String, Style),
    Lines(Vec<Line<'static>>),
}

fn row(label: impl Into<String>, value: String) -> Entry {
    Entry::Row(label.into(), value, Style::new())
}

fn bold_row(label: impl Into<String>, value: String) -> Entry {
    Entry::Row(label.into(), value, Style::new().add_modifier(Modifier::BOLD))
}

fn table(entries: Vec<Entry>, width: usize) -> Vec<Line<'static>> {
    let labels = entries.iter().map(|entry| match entry {
        Entry::Row(label, ..) => format::width(label),
        Entry::Lines(_) => 0,
    });
    let labels = labels.max().unwrap_or(0).min(width / 2);
    let mut lines = Vec::new();
    for entry in entries {
        match entry {
            Entry::Lines(more) => lines.extend(more),
            Entry::Row(label, value, style) => {
                let label = format::truncate(&label, labels);
                let mut head = format!("{label}{}", " ".repeat(labels + 2 - format::width(&label)));
                for value in wrap(&value, width.saturating_sub(labels + 2)) {
                    let head = std::mem::replace(&mut head, " ".repeat(labels + 2));
                    lines.push(Line::from(vec![Span::styled(head, fg(P.muted)), Span::raw(value)]).style(style));
                }
            }
        }
    }
    lines
}

#[expect(clippy::cast_precision_loss)]
fn overview(prompt: &ItemizedPrompt, pace: Pace, width: usize) -> Vec<Line<'static>> {
    let snapshot = &prompt.snapshot;
    let inputs = &snapshot.inputs;
    let model = inputs.model.clone().unwrap_or_default();
    let served_model = snapshot.served_model.clone().unwrap_or_default();
    let meta = [
        ("Request", <&str>::from(snapshot.request_type).to_owned()),
        ("Provider", inputs.provider.label().to_owned()),
        ("Protocol", inputs.protocol.label().to_owned()),
        ("Model", model.clone()),
        ("Instruct template", inputs.instruct.as_ref().map(|template| template.name.clone()).unwrap_or_default()),
        ("Served by", snapshot.served_provider.clone().unwrap_or_default()),
        ("Served model", if served_model == model { String::new() } else { served_model }),
        ("Player", inputs.player.clone()),
        ("Narrator", inputs.narrator.clone()),
        ("Generated", format::time(snapshot.time_created)),
        ("Time to first token", pace.first_token.map(format::seconds).unwrap_or_default()),
        ("Generation time", pace.seconds.map(format::seconds).unwrap_or_default()),
        ("Token rate", pace.rate.map(|rate| format!("{rate:.1} t/s")).unwrap_or_default()),
    ];
    let facts =
        meta.into_iter().filter(|(_, value)| !value.is_empty()).map(|(label, value)| row(label, value)).collect();
    let overview = &prompt.overview;
    let mut categories = Vec::new();
    for category in &overview.categories {
        let label = match category.count {
            Some(count) if count > 0 => format!("{} ({})", category.key.label(), grouped(count)),
            _ => category.key.label().to_owned(),
        };
        let share = percent_of(category.total, overview.total);
        categories.push(row(label, format!("{} ({share:.0}%)", tokens(category.total))));
        for child in &category.children {
            categories.push(row(format!("  {}", child.kind.overview_label()), grouped(child.total)));
        }
    }
    let mut budgeted = vec![Entry::Lines(vec![Line::styled("Budget", bold(P.text))])];
    if let Some(budget) = &prompt.budget
        && budget.limit > 0
    {
        let percent = percent_of(budget.used, budget.limit);
        let label = format!(" {:.0}%", percent.floor());
        let cells = width.saturating_sub(format::width(&label)).min(BAR_CELLS);
        let fill = percent.clamp(0.0, 100.0) / 100.0 * cells as f64;
        let full = fill as usize;
        let color = if percent < 50.0 {
            P.success
        } else if percent < 80.0 {
            P.accent
        } else {
            P.error
        };
        let mut spans = vec![Span::styled("█".repeat(full), fg(color))];
        let mut rail = cells - full;
        if full < cells {
            let eighths = (((fill - full as f64) * 8.0) as usize).clamp(1, 7);
            let part = ["▏", "▎", "▍", "▌", "▋", "▊", "▉"][eighths - 1];
            spans.push(Span::styled(part, fg(color).bg(P.border)));
            rail -= 1;
        }
        spans.push(Span::styled("░".repeat(rail), fg(P.border).bg(P.border)));
        spans.push(Span::raw(label));
        budgeted.push(Entry::Lines(vec![Line::from(spans)]));
    }
    budgeted.push(bold_row(Overview::LABEL, grouped(overview.total)));
    if let Some(budget) = &prompt.budget {
        let rows = budget.rows();
        for (index, budget_row) in rows.iter().enumerate() {
            let value = match budget_row.of {
                Some(of) => format!("{} of {}", grouped(budget_row.value), grouped(of)),
                None => grouped(budget_row.value),
            };
            budgeted.push(if index + 1 == rows.len() { bold_row } else { row }(budget_row.label, value));
        }
        if budget.over {
            budgeted.push(Entry::Lines(vec![Line::styled("Over budget", bold(P.error))]));
        }
    }
    for run in &snapshot.plan.rejected {
        let heading = match run.strategy {
            EvictionStrategy::LastListedFirst => "Evicted lore entries",
            EvictionStrategy::OldestFirst => "Evicted messages",
        };
        budgeted.push(row(format!("{heading} ({})", grouped(run.count)), tokens(run.estimate_sum)));
        let label = run.strategy.label();
        let first = wrap_ranges(label, width.saturating_sub(2)).swap_remove(0);
        let rest =
            wrap(label[first.end..].trim_start(), width.saturating_sub(4)).into_iter().filter(|line| !line.is_empty());
        let explained = std::iter::once(format!("  {}", &label[first])).chain(rest.map(|line| format!("    {line}")));
        budgeted.push(Entry::Lines(explained.map(|line| Line::styled(line, fg(P.muted))).collect()));
        for entry in &run.entries {
            budgeted.push(row(format!("  {}", entry.header), tokens(entry.estimate)));
        }
    }
    let skipped = &snapshot.lore.skipped;
    if !skipped.is_empty() {
        let heading = format!("Skipped lore entries ({})", grouped(skipped.len()));
        budgeted.push(Entry::Lines(vec![Line::styled(heading, fg(P.muted))]));
        for entry in skipped {
            let reason = match &entry.reason {
                SkipReason::OverBudget { budget } => format!("Over the lore budget ({})", tokens(budget)),
                SkipReason::DelayedUntilRecursion { level: ..=1 } => "Delayed until recursion".to_owned(),
                SkipReason::DelayedUntilRecursion { level } => format!("Delayed until recursion level {level}"),
                SkipReason::FailedRoll(roll) => format!("Failed its roll: {}", roll.label()),
                SkipReason::LostGroup { group, winner } => format!("Lost group “{group}” to “{winner}”"),
                SkipReason::OnCooldown { remaining: 1 } => "On cooldown, 1 more message".to_owned(),
                SkipReason::OnCooldown { remaining } => format!("On cooldown, {} more messages", grouped(remaining)),
                SkipReason::Delayed { messages: 1 } => "Delayed until the chat holds 1 message".to_owned(),
                SkipReason::Delayed { messages } => {
                    format!("Delayed until the chat holds {} messages", grouped(messages))
                }
            };
            budgeted.push(row(format!("  {}", entry.header()), reason));
        }
    }
    let mut lines = table(facts, width);
    for block in [categories, budgeted] {
        lines.push(Line::default());
        lines.extend(table(block, width));
    }
    lines
}

fn tokens(count: impl std::fmt::Display) -> String {
    match grouped(count) {
        count if count == "1" => "1 token".to_owned(),
        count => format!("{count} tokens"),
    }
}
