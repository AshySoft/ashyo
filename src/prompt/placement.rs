use std::borrow::Borrow;

use serde::{Deserialize, Serialize};

use super::{Candidate, CandidateKind};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Placement {
    #[default]
    Top,
    FromTop(usize),
    FromBottom(usize),
}

impl Placement {
    pub fn is_top(&self) -> bool {
        *self == Placement::Top
    }
}

pub(super) fn arrange_items<C: Borrow<Candidate>>(items: &[C]) -> Vec<usize> {
    let item = |index: usize| items[index].borrow();
    let (placed, kept): (Vec<usize>, Vec<usize>) = (0..items.len()).partition(|&index| !item(index).placement.is_top());
    if placed.is_empty() {
        return kept;
    }
    let messages: Vec<usize> =
        (0..kept.len()).filter(|&at| item(kept[at]).kind == CandidateKind::ChatMessage).collect();
    let end = messages.last().map_or(kept.len(), |&last| last + 1);
    let gap = |placement: Placement| match placement {
        Placement::FromTop(distance) => messages.get(distance).copied().unwrap_or(end),
        Placement::FromBottom(distance) => {
            messages.get(messages.len().saturating_sub(distance)).copied().unwrap_or(end)
        }
        Placement::Top => end,
    };
    let mut placed: Vec<(usize, usize)> = placed.into_iter().map(|index| (gap(item(index).placement), index)).collect();
    placed.sort_by_key(|&(gap, index)| (gap, matches!(item(index).placement, Placement::FromBottom(_))));
    let mut placed = placed.into_iter().peekable();
    let mut arranged = Vec::with_capacity(items.len());
    for at in 0..=kept.len() {
        while let Some((_, index)) = placed.next_if(|&(gap, _)| gap == at) {
            arranged.push(index);
        }
        arranged.extend(kept.get(at));
    }
    arranged
}
