use serde::{Deserialize, Serialize};
use serde_json::Value;
use strum::IntoStaticStr;
use uuid::Uuid;

use super::Budget;
use super::lore::{LoreReport, LoreRolls, Scene, activate_lore, collect_lore_candidates};
use crate::chat::{self, Chat, Message, Result, Turn};
use crate::config::{Config, ContextSection, ContextTemplate, GenerationType, Kind, LoreBook};
use crate::prompt::{Candidate, CandidateKind, Inputs, Macros, Role, apply_context_formatting, trim_whitespace};

crate::labels!(ScanSource);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, IntoStaticStr)]
#[serde(rename_all = "snake_case")]
pub enum ScanSource {
    #[strum(serialize = "the persona description")]
    PersonaDescription,
    #[strum(serialize = "the character description")]
    CharacterDescription,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FoundIn {
    Field(ScanSource),
    Entry { entry: String },
    Widened { depth: usize },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trigger {
    #[default]
    Always,
    Constant,
    Decorator,
    Matched {
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        found_in: Option<FoundIn>,
    },
    MatchedWith {
        key: String,
        secondary: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        found_in: Option<FoundIn>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        secondary_found_in: Option<FoundIn>,
    },
    MatchedEvery {
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        found_in: Option<FoundIn>,
    },
    MatchedNone {
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        found_in: Option<FoundIn>,
    },
    MatchedWithout {
        key: String,
        secondary: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        found_in: Option<FoundIn>,
    },
    Sticky {
        remaining: i64,
    },
}

fn found(key: &str, found_in: Option<&FoundIn>) -> String {
    match found_in {
        Some(FoundIn::Field(source)) => format!("“{key}” in {}", source.label()),
        Some(FoundIn::Entry { entry }) => format!("“{key}” in “{entry}”"),
        Some(FoundIn::Widened { depth }) => format!("“{key}” at depth {depth} (minimum activations)"),
        None => format!("“{key}”"),
    }
}

impl Trigger {
    pub fn label(&self) -> String {
        match self {
            Trigger::Always => "Always included".to_owned(),
            Trigger::Constant => "Constant".to_owned(),
            Trigger::Decorator => "Decorator @@activate".to_owned(),
            Trigger::Matched { key, found_in } => format!("Matched {}", found(key, found_in.as_ref())),
            Trigger::MatchedWith { key, secondary, found_in, secondary_found_in } => {
                format!(
                    "Matched {} and {}",
                    found(key, found_in.as_ref()),
                    found(secondary, secondary_found_in.as_ref())
                )
            }
            Trigger::MatchedEvery { key, found_in } => {
                format!("Matched {} and every secondary key", found(key, found_in.as_ref()))
            }
            Trigger::MatchedNone { key, found_in } => {
                format!("Matched {} and no secondary key", found(key, found_in.as_ref()))
            }
            Trigger::MatchedWithout { key, secondary, found_in } => {
                format!("Matched {} without “{secondary}”", found(key, found_in.as_ref()))
            }
            Trigger::Sticky { remaining: 1 } => "Sticky, 1 more message".to_owned(),
            Trigger::Sticky { remaining } => format!("Sticky, {} more messages", crate::text::grouped(remaining)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Roll {
    pub roll: i64,
    pub probability: i64,
}

impl Roll {
    pub fn label(self) -> String {
        format!("{} of {}%", self.roll, self.probability)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupWin {
    MostKeys(String),
    Prioritized(String),
    WeightedPick(String),
    Kept { group: String, by: String },
    Sticky(String),
}

impl GroupWin {
    pub fn label(&self) -> String {
        match self {
            GroupWin::MostKeys(group) => format!("won group “{group}” by most keys"),
            GroupWin::Prioritized(group) => format!("won group “{group}” as prioritized"),
            GroupWin::WeightedPick(group) => format!("won group “{group}” by weighted pick"),
            GroupWin::Kept { group, by } => format!("won group “{group}” as kept by group “{by}”"),
            GroupWin::Sticky(group) => format!("won group “{group}” as sticky"),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Provenance {
    pub trigger: Trigger,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<GroupWin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roll: Option<Roll>,
}

impl Provenance {
    pub fn trigger_label(&self) -> String {
        let clauses =
            self.groups.iter().map(GroupWin::label).chain(self.roll.map(|roll| format!("rolled {}", roll.label())));
        clauses.fold(self.trigger.label(), |label, clause| format!("{label}, {clause}"))
    }
}

fn text_setting(chat: &Chat, config: &Config, kind: Kind, key: &str) -> Result<String> {
    let value = chat.state.setting(config, kind, key)?.value;
    Ok(value.as_str().unwrap_or_default().to_owned())
}

fn push_system_candidate(candidates: &mut Vec<Candidate>, kind: CandidateKind, source_id: &str, content: String) {
    if !content.is_empty() {
        let candidate = Candidate::new(kind, Role::System, content);
        candidates.push(Candidate { source_id: Some(source_id.to_owned()), ..candidate });
    }
}

fn parse_example_message_block(block: &str, persona: &str, character: &str) -> Vec<(Role, String)> {
    let user_marker = format!("{persona}:");
    let assistant_marker = format!("{character}:");
    let lines: Vec<&str> = block.split('\n').collect();
    let mut messages = Vec::new();
    let mut role = None;
    let mut buffer: Vec<&str> = Vec::new();
    let mut flush = |role: Option<Role>, buffer: &mut Vec<&str>| {
        if let Some(role) = role {
            let content = trim_whitespace(&buffer.join("\n")).to_owned();
            if !content.is_empty() {
                messages.push((role, content));
            }
        }
        buffer.clear();
    };
    for line in lines {
        if let Some(rest) = line.strip_prefix(&user_marker) {
            flush(role, &mut buffer);
            role = Some(Role::User);
            buffer.push(rest);
        } else if let Some(rest) = line.strip_prefix(&assistant_marker) {
            flush(role, &mut buffer);
            role = Some(Role::Assistant);
            buffer.push(rest);
        } else if role.is_some() {
            buffer.push(line);
        }
    }
    flush(role, &mut buffer);
    messages
}

fn collect_example_message_candidates(
    candidates: &mut Vec<Candidate>,
    (template, macros): (&ContextTemplate, &Macros),
    blocks: &Value,
    persona: &str,
    character: &str,
) {
    let blocks = blocks.as_array().into_iter().flatten().filter_map(Value::as_str);
    for (index, block) in blocks.enumerate() {
        let expanded = apply_context_formatting(template, &macros.expand(block), false);
        let messages = parse_example_message_block(&expanded, persona, character);
        let narration =
            (messages.is_empty() && !trim_whitespace(&expanded).is_empty()).then_some((Role::System, expanded));
        for (role, content) in messages.into_iter().chain(narration) {
            let participant = match role {
                Role::User => Some(persona),
                Role::Assistant => Some(character),
                Role::System => None,
            };
            candidates.push(Candidate {
                source_id: Some(character.to_owned()),
                participant: participant.map(str::to_owned),
                parent_id: Some(format!("example-block-{index}")),
                ..Candidate::new(CandidateKind::CharacterExampleMessages, role, content)
            });
        }
    }
}

fn collect_context_row_candidates(
    candidates: &mut Vec<Candidate>,
    (chat, config): (&Chat, &Config),
    inputs: &Inputs,
    formats: (&ContextTemplate, &Macros),
    fields: &[(ScanSource, String)],
) -> Result<()> {
    let field = |source: ScanSource| {
        fields.iter().find(|(scanned, _)| *scanned == source).map_or("", |(_, text)| text.as_str())
    };
    let mut seen = Vec::new();
    for row in inputs.rows.iter().filter(|row| row.enabled) {
        if seen.contains(&row.section) {
            continue;
        }
        seen.push(row.section);
        let collect = |candidates: &mut Vec<Candidate>, kind, source| {
            let source_id = match source {
                ScanSource::PersonaDescription => &inputs.persona,
                ScanSource::CharacterDescription => &inputs.character,
            };
            push_system_candidate(candidates, kind, source_id, field(source).to_owned());
        };
        match row.section {
            ContextSection::Persona => {
                collect(candidates, CandidateKind::Persona, ScanSource::PersonaDescription);
            }
            ContextSection::Character => {
                collect(candidates, CandidateKind::CharacterDescription, ScanSource::CharacterDescription);
                let blocks = chat.state.setting(config, Kind::Character, "example_messages")?.value;
                collect_example_message_candidates(candidates, formats, &blocks, &inputs.persona, &inputs.character);
            }
            ContextSection::SystemPrompt => {}
        }
    }
    Ok(())
}

pub struct Transcript<'a> {
    entries: Vec<(&'a Turn, &'a Message)>,
}

impl<'a> Transcript<'a> {
    pub fn new(chat: &'a Chat, skipped_turn: Option<Uuid>, draft: Option<&'a Turn>) -> Transcript<'a> {
        let entries = (chat.turns.iter().map(|turn| &**turn).chain(draft))
            .filter(|turn| !turn.hidden && skipped_turn != Some(turn.id))
            .map(|turn| (turn, turn.active()))
            .collect();
        Transcript { entries }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn message(&self, index: usize) -> &'a Message {
        self.entries[index].1
    }

    pub fn last_with_role(&self, role: chat::Role) -> Option<usize> {
        self.entries.iter().rposition(|(_, message)| message.role == role)
    }

    pub fn candidate(&self, index: usize) -> Candidate {
        let (turn, message) = self.entries[index];
        Candidate {
            source_id: Some(message.id.to_string()),
            source_message: Some(message.clone()),
            participant: Some(message.participant.to_string()),
            parent_id: Some(turn.id.to_string()),
            ..Candidate::new(CandidateKind::ChatMessage, message.role, message.content.as_str().to_owned())
        }
    }
}

pub(crate) fn collect_system_prompt_candidate(
    candidates: &mut Vec<Candidate>,
    chat: &Chat,
    config: &Config,
    macros: &Macros,
) -> Result<()> {
    let raw = macros.expand(&text_setting(chat, config, Kind::SystemPrompt, "content")?);
    let content = apply_context_formatting(chat.state.context_template(config)?, &raw, false);
    push_system_candidate(candidates, CandidateKind::SystemPrompt, &chat.id, content);
    Ok(())
}

pub(crate) struct Collected {
    pub(crate) candidates: Vec<Candidate>,
    pub(crate) lore: LoreReport,
}

pub(crate) fn collect_fixed_candidates(
    (chat, config): (&Chat, &Config),
    inputs: &mut Inputs,
    (transcript, generation): (&Transcript, GenerationType),
    (macros, budget): (&Macros, Option<Budget>),
    rolls: LoreRolls,
) -> Result<Collected> {
    let template = chat.state.context_template(config)?;
    let scanned =
        [(ScanSource::PersonaDescription, Kind::Persona), (ScanSource::CharacterDescription, Kind::Character)];
    let fields: Vec<(ScanSource, String)> = (scanned.into_iter())
        .map(|(source, kind)| {
            let text = text_setting(chat, config, kind, "description")?;
            Ok((source, apply_context_formatting(template, &macros.expand(&text), false)))
        })
        .collect::<Result<_>>()?;
    let mut books: Vec<&LoreBook> = Vec::new();
    for book in chat.state.lore.books.iter().filter_map(|name| config.lore_book(name)) {
        if !books.iter().any(|seen| seen.name == book.name) {
            books.push(book);
        }
    }
    let scene = Scene {
        transcript,
        template,
        macros,
        settings: &chat.state.lore,
        budget,
        character: &chat.state.character(config)?.name,
        generation,
        sources: &fields,
    };
    let activated = activate_lore(&books, &scene, rolls);
    let mut candidates = Vec::new();
    collect_system_prompt_candidate(&mut candidates, chat, config, macros)?;
    collect_context_row_candidates(&mut candidates, (chat, config), inputs, (template, macros), &fields)?;
    collect_lore_candidates(&mut candidates, &activated);
    inputs.expand_row_prefixes(macros);
    Ok(Collected { candidates, lore: activated.report })
}
