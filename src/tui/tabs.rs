use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::Line;

use super::format::width;
use super::theme::{P, fg, highlight};

pub fn split(window: Rect) -> (Rect, Rect) {
    let bar = Rect { height: window.height.min(1), ..window };
    (bar, Rect { y: window.y + bar.height, height: window.height - bar.height, ..window })
}

fn layout(tabs: &[(&str, bool)]) -> Vec<(usize, usize, String)> {
    let mut x = 0;
    (tabs.iter().enumerate())
        .map(|(index, (label, _))| {
            let at = x;
            x += width(label) + 3;
            (index, at, format!(" {label} "))
        })
        .collect()
}

pub fn draw(buffer: &mut Buffer, row: Rect, tabs: &[(&str, bool)], current: usize) {
    if row.height == 0 {
        return;
    }
    for (index, x, text) in layout(tabs) {
        let style = match tabs[index] {
            _ if index == current => highlight().add_modifier(Modifier::BOLD),
            (_, true) => fg(P.dim),
            (_, false) => fg(P.muted),
        };
        let cells = width(&text) as u16;
        buffer.set_line(row.x + x as u16, row.y, &Line::styled(text, style), cells);
    }
}

pub fn step(tabs: &[(&str, bool)], current: usize, key: KeyEvent) -> Option<usize> {
    let mut others = (1..tabs.len()).map(|n| (current + n) % tabs.len()).filter(|&at| tabs[at].1);
    match key.code {
        KeyCode::Tab | KeyCode::Right if key.modifiers.is_empty() => others.next(),
        KeyCode::Left if key.modifiers.is_empty() => others.next_back(),
        KeyCode::BackTab if key.modifiers == KeyModifiers::SHIFT => others.next_back(),
        _ => None,
    }
}

pub fn hit(row: Rect, tabs: &[(&str, bool)], current: usize, x: u16, y: u16) -> Option<usize> {
    let column = usize::from(x.checked_sub(row.x).filter(|_| y == row.y && row.height > 0)?);
    let (index, _, _) =
        layout(tabs).into_iter().find(|(_, start, text)| (*start..start + width(text)).contains(&column))?;
    (index != current && tabs[index].1).then_some(index)
}
