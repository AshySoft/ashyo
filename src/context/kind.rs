use std::collections::HashMap;

use strum::{EnumIter, EnumProperty, IntoEnumIterator, IntoStaticStr};
use uuid::Uuid;

use crate::prompt::{Candidate, CandidateKind, Placement};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, IntoStaticStr, EnumIter)]
pub enum Category {
    #[strum(serialize = "System prompt")]
    SystemPrompt,
    Injections,
    #[strum(serialize = "Chat history")]
    ChatHistory,
}

crate::labels!(Category, Origin, Eviction, CandidateKind);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, IntoStaticStr)]
pub enum Origin {
    #[strum(serialize = "Context Template")]
    ContextTemplate,
    #[strum(serialize = "Chat history")]
    ChatHistory,
    #[strum(serialize = "Lore book")]
    LoreBook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, IntoStaticStr)]
pub enum Eviction {
    #[strum(serialize = "Eviction: Never")]
    Never,
    #[strum(serialize = "Eviction: On overflow")]
    Overflow,
}

#[derive(Clone, Copy)]
enum Fact {
    Label,
    Placement,
    Ordinal,
    Participant,
    Entry,
}

impl Fact {
    fn separator(self) -> &'static str {
        match self {
            Fact::Label => "",
            Fact::Placement | Fact::Ordinal => " ",
            Fact::Participant | Fact::Entry => " · ",
        }
    }

    fn resolve(self, item: &Candidate, numbers: Option<&HashMap<Uuid, usize>>) -> Option<String> {
        match self {
            Fact::Label => Some(item.kind.label().to_owned()),
            Fact::Placement => {
                let (end, distance) = match item.placement {
                    Placement::FromTop(distance) => ("top", distance),
                    Placement::FromBottom(distance) => ("bottom", distance),
                    Placement::Top => return None,
                };
                Some(format!("from {end} {distance} ({})", item.role.label().to_lowercase()))
            }
            Fact::Ordinal => {
                let parent = Uuid::try_parse(item.parent_id.as_deref()?).ok()?;
                Some(numbers?.get(&parent)?.to_string())
            }
            Fact::Participant => item.participant.clone(),
            Fact::Entry => item.lore.as_ref().map(|lore| lore.label.clone()).filter(|label| !label.is_empty()),
        }
    }
}

struct Entry {
    category: Category,
    order: u8,
    evictable: bool,
    header: &'static [Fact],
    origin: Origin,
}

const LABEL_HEADER: &[Fact] = &[Fact::Label];

impl CandidateKind {
    fn entry(self) -> Entry {
        use CandidateKind::{CharacterDescription, CharacterExampleMessages, ChatMessage, Lore, Persona, SystemPrompt};
        use Category::Injections;
        use Origin::{ContextTemplate, LoreBook};
        let (category, order, evictable, header, origin): (Category, u8, bool, &'static [Fact], Origin) = match self {
            SystemPrompt => (Category::SystemPrompt, 0, false, LABEL_HEADER, ContextTemplate),
            CharacterDescription => (Injections, 0, false, LABEL_HEADER, ContextTemplate),
            CharacterExampleMessages => (Injections, 1, true, &[Fact::Label, Fact::Participant], ContextTemplate),
            Persona => (Injections, 2, false, LABEL_HEADER, ContextTemplate),
            Lore => (Injections, 3, true, &[Fact::Label, Fact::Placement, Fact::Entry], LoreBook),
            ChatMessage => {
                (Category::ChatHistory, 0, true, &[Fact::Label, Fact::Ordinal, Fact::Participant], Origin::ChatHistory)
            }
        };
        Entry { category, order, evictable, header, origin }
    }

    pub fn overview_label(self) -> &'static str {
        self.get_str("overview").expect("every kind carries an overview label")
    }

    pub fn is_evictable(self) -> bool {
        self.entry().evictable
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Presentation {
    pub origin: Origin,
    pub eviction: Eviction,
    pub header: String,
}

impl Candidate {
    pub fn header(&self, numbers: Option<&HashMap<Uuid, usize>>) -> String {
        let mut out = String::new();
        for fact in self.kind.entry().header {
            if let Some(value) = fact.resolve(self, numbers) {
                out.push_str(fact.separator());
                out.push_str(&value);
            }
        }
        out
    }

    pub fn presentation(&self, numbers: Option<&HashMap<Uuid, usize>>) -> Presentation {
        let entry = self.kind.entry();
        Presentation {
            origin: entry.origin,
            eviction: if entry.evictable { Eviction::Overflow } else { Eviction::Never },
            header: self.header(numbers),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group<'a> {
    pub category: Category,
    pub items: Vec<&'a Candidate>,
    pub count: Option<usize>,
    pub children: Vec<GroupChild<'a>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GroupChild<'a> {
    pub kind: CandidateKind,
    pub items: Vec<&'a Candidate>,
}

fn collect_group_children<'a>(items: &[&'a Candidate]) -> Vec<GroupChild<'a>> {
    let mut kinds: Vec<CandidateKind> = Vec::new();
    for item in items {
        if !kinds.contains(&item.kind) {
            kinds.push(item.kind);
        }
    }
    kinds.sort_by_key(|kind| kind.entry().order);
    (kinds.into_iter())
        .map(|kind| GroupChild { kind, items: items.iter().copied().filter(|item| item.kind == kind).collect() })
        .collect()
}

pub fn collect_context_item_groups<'a>(items: impl IntoIterator<Item = &'a Candidate>) -> Vec<Group<'a>> {
    let items: Vec<&Candidate> = items.into_iter().collect();
    Category::iter()
        .map(|category| {
            let members: Vec<&Candidate> =
                items.iter().copied().filter(|item| item.kind.entry().category == category).collect();
            Group {
                category,
                count: (category != Category::SystemPrompt).then_some(members.len()),
                children: if category == Category::Injections { collect_group_children(&members) } else { Vec::new() },
                items: members,
            }
        })
        .collect()
}
