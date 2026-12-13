+++
title = "Samplers"
description = "A model does not pick its next word with certainty; it weighs every candidate and chooses among the likely ones. Samplers are the knobs on that choice: how adventurous the pick is, how many candidates stay in the running, how hard repetition is punished, where the reply must stop. Ashyo keeps them in presets so a setup you like follows you from chat to chat."
weight = 13

[extra]
group = "Models"
+++

## Where samplers live {#presets}

Samplers are on the **Samplers** tab of Settings (`/settings`). The tab appears once your connection has a protocol; until a provider is chosen it only says "Select a provider to set its samplers." Because [Chat Completions and Text Completions](@/connections.md#protocols) accept different knobs, there are two kinds of sampler preset, each with its own tab in the [Library](@/library.md): **Sampler presets (chat)** and **Sampler presets (text)**. The chat's protocol decides which kind the tab shows, with the header reading "Preset (Text Completions)" or "Preset (Chat Completions)".

Ashyo ships no sampler presets. The defaults listed below are built in and never saved, so an empty preset means "use the defaults". When you change a row in a chat, it becomes an override marked "∗ " with a note reading "Default: X" or "Preset: X", and a **Reset** action puts it back. Press <kbd>Tab</kbd> on the preset row for the preset actions:

- **Save.** Write the chat's overrides into the selected preset and clear them. Offered only when a preset is selected and something changed.
- **Save as.** Make a new preset from the selection plus overrides, named "Untitled" until you rename it, and select it.
- **Rename** and **Delete.** Delete asks "Delete preset?" first.
- **Reset all.** Drop every override so the chat follows its preset again.
- **Neutralize.** Set every sampler back to the built-in default, which is the usual way to get a "clean" baseline before tuning.

The status bar confirms a save with "saved preset". Switching presets while you have unsaved changes asks whether to **Discard and switch**, **Save then switch**, or **Cancel**. Each row's note shows its default and its limits as "min 0 · max 1 · step 0.01", and the value you see is exactly what will be sent.

<div class="callout">
<span class="label">Tip</span>

You can also edit a preset itself on its Library tab, where every field shows its limits. Chats that select the preset and have no override of their own pick up the change at once.

</div>

## Text completions samplers {#text-completions}

The long list, used with KoboldCPP, llama.cpp and OpenAI-compatible servers in Text Completions mode. Rows are grouped as they appear on the tab. Ranges are the limits Ashyo enforces; a row without one accepts whatever number you type.

### Output {#text-output}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Max length** | 1024 | 1 and up | The most tokens a reply may contain. It also sets aside room in the context, see [below](#reserve). |
| **Seed** | −1 | −1 and up | Fixes the random choices so the same prompt gives the same reply. −1 means random, and is not sent. |

### Sampling {#text-sampling}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Temperature** | 1.0 |  | How daring the pick is. Lower is more predictable, higher is more varied. |
| **Min P** | 0.01 | 0–1 | Drops any candidate less likely than this fraction of the top candidate. |
| **Top P** | 0.95 | 0–1 | Keeps only the most likely candidates whose probabilities add up to this much. |
| **Top K** | 0 |  | Keeps only this many of the most likely candidates. 0 turns it off. |
| **Top A** | 0 | 0–1 | Keeps candidates above a threshold scaled by the top candidate's probability. 0 turns it off. |
| **Typical P** | 1.0 | 0–1 | Keeps candidates whose surprise is close to the expected surprise. 1 turns it off. |
| **TFS** | 1.0 | 0–1 | Tail free sampling, which trims the long tail of unlikely candidates. 1 turns it off. |
| **Top N sigma** | 0 |  | Keeps candidates within this many standard deviations of the best score. 0 turns it off. |

### XTC {#text-xtc}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **XTC threshold** | 0.1 | 0–1 | Exclude Top Choices: candidates above this probability can be removed to avoid the most obvious word. |
| **XTC probability** | 0 | 0–1 | How often that removal happens. 0 turns XTC off. |

### DRY {#text-dry}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **DRY multiplier** | 0 |  | Strength of the Don't Repeat Yourself penalty against repeating earlier sequences. 0 turns DRY off. |
| **DRY base** | 1.75 |  | How quickly the penalty grows as a repeated sequence gets longer. |
| **DRY allowed length** | 2 |  | How many tokens may repeat before the penalty starts. |
| **DRY penalty last N** | −1 |  | How far back to look for repeats. −1 means the whole context. |
| **DRY sequence breakers** | newline, colon, quote, asterisk |  | Characters that end a sequence, so dialogue punctuation does not count as repetition. Edited as a JSON list. |

### Filters / bans {#text-filters}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Banned tokens/strings** | none |  | Words or phrases the model may never produce, one per line. See [Bans](#bans). |
| **Logit bias** | none | ±100 | Nudges particular tokens up or down, as a JSON object of token to bias. |
| **Stop** | none |  | Strings that end the reply the moment they appear, as a JSON list. Ashyo adds its own, see [Stop strings](@/prompt.md#stop-strings). |

### Mirostat {#text-mirostat}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Mirostat mode** | 0 | 0–2 | An alternative sampler that steers toward a target surprise. 0 is off; 1 and 2 are its two versions. |
| **Mirostat tau** | 5.0 |  | The target surprise. Lower is tamer text. |
| **Mirostat eta** | 0.1 |  | How fast Mirostat corrects toward the target. |

### Repetition {#text-repetition}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Repetition penalty** | 1.1 |  | Makes tokens that already appeared less likely. 1 is no penalty. |
| **Repetition penalty range** | 0 |  | How many recent tokens the penalty looks at. 0 means all of them. |
| **Repetition penalty slope** | 1.0 |  | Makes the penalty fall off for tokens further back. |
| **Presence penalty** | 0 |  | A flat penalty on any token that has appeared at all. |

### Smoothing, Adaptive and Dynamic temperature {#text-smoothing}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Smoothing factor** | 0 |  | Quadratic sampling, which flattens the gap between top candidates. 0 turns it off. |
| **Smoothing curve** | 1.0 |  | The shape of that flattening. |
| **Adaptive target** | −0.01 | up to 1 | Adaptive sampling's target. A negative value turns it off and the adaptive fields are left out. |
| **Adaptive decay** | 0.9 | 0–1 | How quickly adaptive sampling forgets. |
| **Dynamic temperature range** | 0 | 0 and up | Lets the temperature swing this far either side of its setting depending on how sure the model is. 0 turns it off. |
| **Dynamic temperature exponent** | 1.0 |  | The curve of that swing. |

### EOS token and Grammar {#text-eos}

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Ban EOS token** | off |  | Forbids the end-of-text token, so the model keeps writing until Max length. |
| **Ignore EOS token** | off |  | Lets the model produce the end token but carries on generating anyway. |
| **Grammar** | empty |  | A grammar, in the format your server understands, that constrains the shape of the output. Empty is not sent. |
| **Grammar retain state** | off |  | Keeps the grammar's state between requests. |

Every KoboldCPP request also carries two fixed values that no row, preset or config file changes: render special off and trim stop on, which keep special tokens out of the reply and cut the stop string off its end.

## Chat completions samplers {#chat-completions}

The shorter list, used with OpenRouter and OpenAI-compatible servers in Chat Completions mode. Most rows here can be **Unset**, and an unset row is simply left out of the request so the service applies its own default.

| Setting | Default | Range | What it does |
|---|---|---|---|
| **Max tokens** | 1024 | 1 and up | The most tokens a reply may contain, and the room set aside for it in the context, see [below](#reserve). |
| **Seed** | −1 | −1 and up | Fixes random choices for repeatable replies. −1 means random, and is not sent. |
| **Min P** | unset | 0–1 | Drops candidates less likely than this fraction of the top candidate. |
| **Temperature** | 1.0 | 0–2 | How daring the pick is. |
| **Top A** | unset | 0–1 | Keeps candidates above a threshold scaled by the top candidate's probability. |
| **Top K** | unset | 0 and up | Keeps only this many of the most likely candidates. |
| **Top P** | 1.0 | 0–1 | Keeps the most likely candidates whose probabilities add up to this much. |
| **Frequency penalty** | 0 | −2 to 2 | Penalizes tokens in proportion to how often they have appeared. |
| **Presence penalty** | 0 | −2 to 2 | Penalizes any token that has appeared at all. |
| **Repetition penalty** | unset | 0–2 | Makes repeated tokens less likely, where the service supports it. |
| **Reasoning effort** | unset | none, minimal, low, medium, high, xhigh | How much a reasoning model may think before answering. "none" asks it not to reason at all. |
| **Verbosity** | unset | low, medium, high | How long-winded the reply should be, where the service supports it. |
| **Logit bias** | none |  | Nudges particular tokens up or down, as a JSON object. |
| **Stop** | none |  | Strings that end the reply the moment they appear, as a JSON list. |

## Max tokens and the context budget {#reserve}

Whatever you call it, **Max length** or **Max tokens** does double duty. Besides capping the reply, it is the generation reserve: the part of the context window Ashyo keeps free so the reply has room to land. A larger value leaves less room for chat history. The arithmetic is in [Context and budget](@/context.md#budget). This holds even for a provider that ignores the value itself.

## Bans {#bans}

**Banned tokens/strings** takes one entry per line and forbids each from appearing in a reply. Beneath it sits a second row, **Global bans**, "applied under every text-completions sampler preset": a list that goes out ahead of the preset's own bans on every Text Completions request, whichever preset the chat uses. It is the place for the handful of phrases you never want to see from any model. The global list is stored in the config file as `sampler_globals`, see [the config file](@/files.md#config-file).

**Stop** strings end a reply the moment they appear, and Ashyo combines yours with the ones its templates imply, such as the next speaker's name. The full recipe is under [Stop strings](@/prompt.md#stop-strings).

## What gets sent {#sent}

Ashyo sends only the samplers a provider supports for the protocol in use, under the names that provider expects, and always as the right kind of number. Anything unset, an empty stop or ban list, an empty grammar, an empty logit bias and a negative seed are left out rather than sent as blanks. What each provider does with the list:

- **KoboldCPP.** Takes the whole text-completions list, including Grammar, Mirostat and the EOS switches, along with the two [fixed values](#text-eos). No request carries a sampler order, so KoboldCPP applies its samplers in its own default sequence.
- **llama.cpp** and **OpenAI-compatible** in Text Completions. Take most of the list with a few translations. Banned tokens are sent as banned strings. Dynamic temperature range becomes a low and high temperature either side of your Temperature. DRY sequence breakers are dropped when the DRY multiplier is 0 or less, and the Adaptive fields when the Adaptive target is negative. Either EOS switch becomes a single "ignore end of text" flag. Grammar retain state and Repetition penalty slope are skipped, since these servers have no equivalent.
- **OpenRouter.** Takes the chat-completions list. Reasoning effort is passed along, and "none" turns reasoning off.

The value shown on the Samplers tab is the value that goes out, already converted to what the provider expects. The prompt that accompanied a reply, though not its samplers, can be inspected afterward through [Prompt itemization](@/context.md#itemization).
