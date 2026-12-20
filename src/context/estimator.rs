use crate::prompt::{Candidate, Inputs};

use super::{
    CHAT_MESSAGE_OVERHEAD_TOKENS, Category, Estimate, Method, Snapshot, collect_context_item_groups,
    estimate_token_weight, measure_token_weight, sum_context_estimates,
};

pub trait ProviderCounts {
    fn max_context_size(&self) -> Option<i64> {
        None
    }

    fn count_item(&self, _inputs: &Inputs, _item: &Candidate) -> Option<i64> {
        None
    }

    fn count_envelope(&self, _inputs: &Inputs, _item: &Candidate) -> Option<i64> {
        None
    }

    fn store_count(&self, _item: &Candidate, _count: i64) {}

    fn count_prompt(&self, _snapshot: &Snapshot) -> Option<i64> {
        None
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PromptEstimate {
    pub total: i64,
    pub overhead: Vec<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OverviewKey {
    TemplateScaffolding,
    Category(Category),
}

impl OverviewKey {
    pub fn label(self) -> &'static str {
        match self {
            OverviewKey::TemplateScaffolding => "Envelope overhead",
            OverviewKey::Category(category) => category.label(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Overview {
    pub total: i64,
    pub categories: Vec<OverviewCategory>,
}

impl Overview {
    pub const LABEL: &'static str = "Total tokens in prompt";
}

#[derive(Debug, Clone, PartialEq)]
pub struct OverviewCategory {
    pub key: OverviewKey,
    pub total: i64,
    pub count: Option<usize>,
    pub children: Vec<OverviewChild>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OverviewChild {
    pub kind: crate::prompt::CandidateKind,
    pub total: i64,
}

pub struct Estimator<'a> {
    pub provider: &'a dyn ProviderCounts,
}

impl Estimator<'_> {
    fn store_content_count(&self, inputs: &Inputs, item: &Candidate, count: i64) {
        if inputs.instruct.is_none() && item.source_message.is_some() {
            self.provider.store_count(item, count);
        }
    }

    pub fn estimate_item(&self, inputs: &Inputs, item: &Candidate) -> Estimate {
        if let Some(count) = self.provider.count_item(inputs, item) {
            self.store_content_count(inputs, item, count);
            return Estimate::measured(count, Method::TokenCount);
        }
        let content = match &inputs.instruct {
            Some(instruct) if !item.is_system_prompt() => measure_token_weight(&instruct.render_message(inputs, item)),
            _ => measure_token_weight(&item.content),
        };
        let counted = item.source_message.as_ref().is_some_and(|message| {
            let tokens = message.current_tokens();
            tokens.content.is_some() || tokens.completion.is_some_and(|completion| completion > 0)
        });
        if !counted {
            self.store_content_count(inputs, item, estimate_token_weight(content).value.unwrap_or(0));
        }
        estimate_token_weight(
            content + inputs.render_speaker_label(item).map_or(0, |label| measure_token_weight(&label)),
        )
    }

    pub fn measure_prompt_snapshot(&self, snapshot: &mut Snapshot) {
        snapshot.measured_count =
            self.provider.count_prompt(snapshot).map(|tokens| Estimate::measured(tokens, Method::TokenCount));
    }
}

fn estimate_overhead(snapshot: &Snapshot) -> Vec<i64> {
    let inputs = &snapshot.inputs;
    let selected = snapshot.plan.selected_items();
    let Some(instruct) = &inputs.instruct else {
        let messages = inputs.build_chat_completions_messages(&selected);
        return vec![messages.len() as i64 * CHAT_MESSAGE_OVERHEAD_TOKENS];
    };
    let items: Vec<&Candidate> = selected.iter().filter(|item| !item.is_system_prompt()).collect();
    let story_string = instruct.render_story_string(&selected);
    let messages = instruct.render_messages(inputs, &items);
    let item_weight: i64 = items.iter().map(|item| measure_token_weight(&instruct.render_message(inputs, item))).sum();
    let prompt_weight: i64 =
        selected.iter().filter(|item| item.is_system_prompt()).map(|item| measure_token_weight(&item.content)).sum();
    let prefix = instruct.render_generation_prefix(inputs);
    let tokens = |weight: i64| estimate_token_weight(weight).value.unwrap_or(0);
    vec![
        tokens(measure_token_weight(&story_string) - prompt_weight),
        tokens(measure_token_weight(&messages) - item_weight),
        tokens(measure_token_weight(&prefix)),
    ]
}

pub fn build_prompt_estimate(snapshot: &Snapshot) -> PromptEstimate {
    let overhead = estimate_overhead(snapshot);
    let plan = &snapshot.plan;
    let items = sum_context_estimates(plan.selected.iter().map(|&index| plan.candidates[index].estimate));
    PromptEstimate { total: items + overhead.iter().sum::<i64>(), overhead }
}

fn share_out(items: &mut [Candidate], rest: i64, shared: impl Fn(&Candidate) -> bool) {
    let value = |item: &Candidate| i128::from(item.estimate.value.unwrap_or(0));
    let whole: i128 = items.iter().filter(|item| shared(item)).map(value).sum();
    if whole <= 0 {
        return;
    }
    let (mut seen, mut given) = (0_i128, 0_i64);
    for item in items.iter_mut().filter(|item| shared(item)) {
        seen += value(item);
        let due = i64::try_from((2 * seen * i128::from(rest) + whole) / (2 * whole))
            .expect("a share lies between zero and the rest");
        item.estimate.value = Some(due - given);
        given = due;
    }
}

pub fn share_prompt_total(snapshot: &Snapshot, estimate: &PromptEstimate) -> (Vec<Candidate>, i64) {
    let mut items = snapshot.plan.selected_items();
    let Some(measured) = &snapshot.measured_count else {
        return (items, estimate.total);
    };
    let count = measured.value.unwrap_or(0);
    let rest = (count - estimate.overhead.iter().sum::<i64>()).max(0);
    let estimated = |item: &Candidate| item.estimate.method == Method::ByteClasses;
    let exact: i64 = (items.iter().filter(|item| !estimated(item))).map(|item| item.estimate.value.unwrap_or(0)).sum();
    if exact > rest {
        share_out(&mut items, rest, |_| true);
    } else {
        share_out(&mut items, rest - exact, estimated);
    }
    (items, count)
}

pub fn build_prompt_overview(items: &[Candidate], total: i64) -> Overview {
    let mut categories = vec![OverviewCategory {
        key: OverviewKey::TemplateScaffolding,
        total: total - sum_context_estimates(items.iter().map(|item| item.estimate)),
        count: None,
        children: Vec::new(),
    }];
    for group in collect_context_item_groups(items) {
        categories.push(OverviewCategory {
            key: OverviewKey::Category(group.category),
            total: sum_context_estimates(group.items.iter().map(|item| item.estimate)),
            count: group.count,
            children: group
                .children
                .iter()
                .map(|child| OverviewChild {
                    kind: child.kind,
                    total: sum_context_estimates(child.items.iter().map(|item| item.estimate)),
                })
                .collect(),
        });
    }
    Overview { total, categories }
}
