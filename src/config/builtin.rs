use super::ProviderKey;
use super::schema::{ContextTemplate, InstructTemplate, Provider, StopSequence, SystemPrompt, s};

pub const DEFAULT_CONTEXT_TEMPLATE: &str = "Default";
pub const DEFAULT_INSTRUCT_TEMPLATE: &str = "Raw role labels";
pub const DEFAULT_SYSTEM_PROMPT: &str = "Default";
pub const DEFAULT_PLAYER: &str = "Player";
pub const DEFAULT_NARRATOR: &str = "Narrator";

const FILLER: &str = "Let's get started. Please respond based on the information and instructions provided above.";

pub fn providers() -> Vec<Provider> {
    ProviderKey::all().map(|key| key.adapter().shipped()).collect()
}

pub fn provider(key: ProviderKey) -> Provider {
    key.adapter().shipped()
}

pub fn context_templates() -> Vec<ContextTemplate> {
    vec![ContextTemplate { name: s(DEFAULT_CONTEXT_TEMPLATE), ..Default::default() }]
}

fn instruct(name: &str) -> InstructTemplate {
    InstructTemplate { name: s(name), ..Default::default() }
}

fn stop(text: &str) -> StopSequence {
    StopSequence::Text(s(text))
}

pub fn instruct_templates() -> Vec<InstructTemplate> {
    vec![
        InstructTemplate {
            player_prefix: s("Player:\n"),
            player_suffix: s("\n\n"),
            narrator_prefix: s("Narrator:\n"),
            narrator_suffix: s("\n\n"),
            system_prefix: s("System:\n"),
            system_suffix: s("\n\n"),
            ..instruct(DEFAULT_INSTRUCT_TEMPLATE)
        },
        InstructTemplate {
            wrap_sequences_with_newlines: true,
            player_prefix: s("### Instruction:"),
            narrator_prefix: s("### Response:"),
            system_prefix: s("### Input:"),
            story_string_suffix: s("\n\n"),
            ..instruct("Alpaca")
        },
        InstructTemplate {
            stop_sequence: Some(stop("<|im_end|>")),
            wrap_sequences_with_newlines: true,
            player_prefix: s("<|im_start|>user"),
            player_suffix: s("<|im_end|>\n"),
            narrator_prefix: s("<|im_start|>assistant"),
            narrator_suffix: s("<|im_end|>\n"),
            system_prefix: s("<|im_start|>system"),
            system_suffix: s("<|im_end|>\n"),
            story_string_prefix: s("<|im_start|>system"),
            story_string_suffix: s("<|im_end|>\n"),
            ..instruct("ChatML")
        },
        InstructTemplate {
            stop_sequence: Some(stop("<end_of_turn>")),
            wrap_sequences_with_newlines: true,
            system_uses_player_format: true,
            player_prefix: s("<start_of_turn>user"),
            player_suffix: s("<end_of_turn>\n"),
            narrator_prefix: s("<start_of_turn>model"),
            narrator_suffix: s("<end_of_turn>\n"),
            story_string_prefix: s("<start_of_turn>user"),
            story_string_suffix: s("<end_of_turn>\n"),
            ..instruct("Gemma 2")
        },
        InstructTemplate {
            stop_sequence: Some(stop("<turn|>")),
            player_prefix: s("<|turn>user\n"),
            player_suffix: s("<turn|>\n"),
            narrator_prefix: s("<|turn>model\n"),
            narrator_suffix: s("<turn|>\n"),
            system_prefix: s("<|turn>system\n"),
            system_suffix: s("<turn|>\n"),
            story_string_prefix: s("<|turn>system\n"),
            story_string_suffix: s("<turn|>\n"),
            reasoning_prefix: s("<|channel>thought\n"),
            reasoning_suffix: s("<channel|>"),
            generation_emits_empty_reasoning: true,
            ..instruct("Gemma 4")
        },
        InstructTemplate {
            stop_sequence: Some(stop("<turn|>")),
            player_prefix: s("<|turn>user\n"),
            player_suffix: s("<turn|>\n"),
            narrator_prefix: s("<|turn>model\n"),
            narrator_suffix: s("<turn|>\n"),
            system_prefix: s("<|turn>system\n"),
            system_suffix: s("<turn|>\n"),
            story_string_prefix: s("<|turn>system\n<|think|>\n"),
            story_string_suffix: s("<turn|>\n"),
            reasoning_prefix: s("<|channel>thought\n"),
            reasoning_suffix: s("<channel|>"),
            ..instruct("Gemma 4 (Thinking)")
        },
        InstructTemplate {
            system_uses_player_format: true,
            player_prefix: s("[INST] "),
            player_suffix: s(" [/INST]\n"),
            player_filler_message: s(FILLER),
            narrator_suffix: s("\n"),
            story_string_prefix: s("[INST] <<SYS>>\n"),
            story_string_suffix: s("\n<</SYS>> Understood. [/INST]"),
            ..instruct("Llama 2 Chat")
        },
        InstructTemplate {
            stop_sequence: Some(stop("<|eot_id|>")),
            player_prefix: s("<|start_header_id|>user<|end_header_id|>\n\n"),
            player_suffix: s("<|eot_id|>"),
            narrator_prefix: s("<|start_header_id|>assistant<|end_header_id|>\n\n"),
            narrator_suffix: s("<|eot_id|>"),
            system_prefix: s("<|start_header_id|>system<|end_header_id|>\n\n"),
            system_suffix: s("<|eot_id|>"),
            story_string_prefix: s("<|start_header_id|>system<|end_header_id|>\n\n"),
            story_string_suffix: s("<|eot_id|>"),
            ..instruct("Llama 3 Instruct")
        },
        InstructTemplate {
            stop_sequence: Some(stop("<|eot|>")),
            system_uses_player_format: true,
            player_prefix: s("<|header_start|>user<|header_end|>\n\n"),
            player_suffix: s("<|eot|>"),
            narrator_prefix: s("<|header_start|>assistant<|header_end|>\n\n"),
            narrator_suffix: s("<|eot|>"),
            story_string_prefix: s("<|begin_of_text|><|header_start|>system<|header_end|>\n\n"),
            story_string_suffix: s("<|eot|>"),
            ..instruct("Llama 4 Instruct")
        },
        InstructTemplate {
            player_prefix: s(" [INST] "),
            player_filler_message: s(FILLER),
            narrator_prefix: s(" [/INST] "),
            narrator_suffix: s("</s>"),
            turn_end_narrator_prefix: s(" [/INST]"),
            story_string_prefix: s(" [INST] "),
            story_string_suffix: s(" [/INST] Understood.</s>"),
            ..instruct("Mistral V1")
        },
        InstructTemplate {
            system_uses_player_format: true,
            player_prefix: s("[INST] "),
            player_filler_message: s(FILLER),
            narrator_prefix: s("[/INST] "),
            narrator_suffix: s("</s>"),
            turn_end_narrator_prefix: s("[/INST]"),
            story_string_prefix: s("[INST] "),
            story_string_suffix: s("[/INST] Understood.</s>"),
            ..instruct("Mistral V2/V3")
        },
        InstructTemplate {
            system_uses_player_format: true,
            player_prefix: s("[INST]"),
            player_filler_message: s(FILLER),
            narrator_prefix: s("[/INST]"),
            narrator_suffix: s("</s>"),
            story_string_prefix: s("[INST]"),
            story_string_suffix: s("[/INST]Understood.</s>"),
            ..instruct("Mistral V3 Tekken")
        },
        InstructTemplate {
            stop_sequence: Some(stop("</s>")),
            player_prefix: s("[INST] "),
            player_suffix: s("[/INST]"),
            narrator_prefix: s(" "),
            narrator_suffix: s("</s>"),
            system_prefix: s("[SYSTEM_PROMPT] "),
            system_suffix: s("[/SYSTEM_PROMPT]"),
            story_string_prefix: s("[SYSTEM_PROMPT] "),
            story_string_suffix: s("[/SYSTEM_PROMPT]"),
            ..instruct("Mistral V7")
        },
        InstructTemplate {
            stop_sequence: Some(stop("</s>")),
            player_prefix: s("[INST]"),
            player_suffix: s("[/INST]"),
            narrator_suffix: s("</s>"),
            system_prefix: s("[SYSTEM_PROMPT]"),
            system_suffix: s("[/SYSTEM_PROMPT]"),
            story_string_prefix: s("[SYSTEM_PROMPT]"),
            story_string_suffix: s("[/SYSTEM_PROMPT]"),
            ..instruct("Mistral V7 Tekken")
        },
        InstructTemplate {
            stop_sequence: Some(stop("<|end|>")),
            player_prefix: s("<|user|>\n"),
            player_suffix: s("<|end|>\n"),
            narrator_prefix: s("<|assistant|>\n"),
            narrator_suffix: s("<|end|>\n"),
            system_prefix: s("<|system|>\n"),
            system_suffix: s("<|end|>\n"),
            story_string_prefix: s("<|system|>\n"),
            story_string_suffix: s("<|end|>\n"),
            ..instruct("Phi")
        },
    ]
}

pub fn system_prompts() -> Vec<SystemPrompt> {
    vec![SystemPrompt { name: s(DEFAULT_SYSTEM_PROMPT), content: String::new() }]
}
