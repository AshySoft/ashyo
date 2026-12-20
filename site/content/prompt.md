+++
title = "Prompt building"
description = "Every reply starts with a prompt Ashyo builds for the model: the system prompt, whatever lore fired, and the chat so far. Three presets shape it. The **system prompt** is the instructions, the **context template** decides how the pieces are joined and cleaned up, and the **instruct template** turns it all into the exact text a text-completions model expects. This page explains each piece and what happens between pressing <kbd>Enter</kbd> and seeing a reply."
weight = 11

[extra]
group = "Participants and prompts"
+++

## What goes into a prompt {#overview}

A prompt is assembled from items. Empty items are simply left out, so the empty built-in system prompt does not produce an empty section.

- **System prompt.** The chat's system prompt preset, or your edit of it for this chat. See [The system prompt](#system-prompt).
- **Lore.** Entries that fired, each inside the chat history at its position and distance. See [Lore books](@/lore.md#positions).
- **Chat history.** The showing message of every turn, oldest first. Hidden messages are skipped. See [Swiping](@/swipes.md).
- **Player filler message.** Text completions only; see [Text completions](#text-completions).

The system prompt sits at the top of the prompt, the only text above the history. The history follows, with the lore slotted into it. How that list becomes a request depends on the connection's [protocol](@/connections.md#protocols). With **chat completions** the model receives a list of messages, each with a role. With **text completions** it receives one string, and the instruct template writes it. The presets are chosen on the [Prompt tab of Settings](@/settings.md#prompt) and edited in the [Library](@/library.md).

<div class="callout">
<span class="label">Tip</span>

Turn on `/inspect` and every send pauses to show you the finished prompt before it leaves. Once a reply has arrived, marking it in the transcript and pressing <kbd>i</kbd> opens its itemization, which breaks the prompt it came from into items with token counts. See [Context and budget](@/context.md#inspector).

</div>

## What happens when you press Enter {#generation}

There are two kinds of generation. **Send** is what <kbd>Enter</kbd> does with text in the composer. **Swipe** generates a new message for the last turn. For a send, the steps are:

1. [Macros](@/macros.md) in your text expand, then the [context formatting](#formatting) switches apply. What you see in the transcript is this finished text.
2. It is added to the chat as a new turn of yours, spoken by the Player. An empty send skips this step and just asks for a reply.
3. Ashyo checks the connection has what it needs: credentials and a reachable address. If the context size is not known yet it is fetched now, and a send fails with "The provider's context window is unknown and could not be retrieved. Test the connection or set a context size." if the server cannot say.
4. The prompt is planned against the [budget](@/context.md#budget): lore is activated, items are gathered, and older history is evicted until it fits. If the inspector is on, this is where you see the prompt and press <kbd>Enter</kbd> to approve it; what you approved is sent unchanged.
5. The reply streams into the transcript. When it is done the chat's context usage on the status bar updates, and the reply remembers which provider and model answered.

**Swiping** adds a new message to the last turn. It is refused when the turn already holds as many messages as it can, and only the last turn can be swiped.

### How replies are cleaned up {#reply-processing}

Text streams in raw, and a few things happen to it on the way:

- **Reasoning is split off.** A chat-completions server sends reasoning separately. For text completions, the instruct template's **Reasoning prefix** and **Reasoning suffix** mark where reasoning ends and the reply begins, and Ashyo separates the two even when a marker arrives in pieces.
- **Strip the Narrator's name from replies** (on by default). A reply that begins with the Narrator's name and a colon loses that label. Ashyo holds the first few characters back until it can tell.
- **End replies where the player speaks** (on). If the model starts a line with the Player's name and a colon, the reply ends right there and the server is told to stop.
- **Output cleanup.** The context template's **Normalize whitespace**, **Trim spaces** and **Trim incomplete sentences** apply to the finished reply. See [Context formatting](#formatting).

The reply also records when its first token arrived, how long it took to generate with its reasoning included, and how many tokens the server counted. The [message card](@/transcript.md#message-cards) can show all of that.

### Stopping a reply {#stopping}

Press <kbd>Ctrl+Q</kbd> while a reply is streaming to stop it. If any text had arrived it is kept as the reply. If nothing had arrived yet, there is nothing to keep and the reply is discarded, as is a reply the model finished without saying anything. Deleting a chat stops its stream first. Closing a chat is refused while it is streaming.

One retry happens without you: if the server reports that the prompt was too long, Ashyo plans it again with a little more room and sends once more. See [Eviction](@/context.md#eviction).

### Settings are frozen at send time {#frozen}

The moment a generation starts, it takes a copy of everything it needs: provider, model, protocol, samplers, routing, base URL, extra request fields, the instruct template, chat start, squash and post-processing choices, and the chat's Player and Narrator names. Changing a setting while a reply streams affects the next generation, not the one in flight.

## The system prompt {#system-prompt}

The system prompt is the standing instruction at the top of the prompt. Each chat selects a **System prompt** preset from the Library, and you can edit the text for this chat alone on the Prompt tab, which shows "Preset: N characters" once you have. The built-in preset named **Default** is empty, so a fresh install sends no system prompt until you write one. See [System prompts in the Library](@/library.md#system-prompts).

## The context template {#context-template}

The context template decides how the prompt is joined and tidied. Nothing in it adds text above the chat history: the system prompt is the only text there, and only editing the system prompt changes it. The built-in template is named **Default**. Templates are edited in place, so a change to one applies to every chat that uses it.

### The template's fields {#template-fields}

- **Squash system messages** (on). Chat completions only. Consecutive system messages are joined into one with a blank line between them.
- **Prompt post-processing** (None). Chat completions only; see [Post-processing](#post-processing).
- **Chat start**. Text completions only. It goes before the first message of the history.
- **Chat start as a stop string** (off) and **Names as stop strings** (on). Text completions only; see [Stop strings](#stop-strings).
- **Strip the Narrator's name from replies** (on) and **End replies where the player speaks** (on). See [How replies are cleaned up](#reply-processing).
- **Normalize whitespace** (off), **Trim spaces** (on) and **Trim incomplete sentences** (off). See [Context formatting](#formatting).

## Chat completions {#chat-completions}

With a chat-completions connection the prompt is a list of messages, each tagged **system**, **user** or **assistant**. The system prompt becomes a system message at the top. The history follows with its own roles, the Player's messages tagged user and the Narrator's assistant, and lore is slotted in between the messages with the role you gave it. Here is the shape of one, before squashing:

```
system     You are a storyteller. Write {{narrator}}'s next reply…  system prompt
system     The Vale is a cold northern valley…                      lore from top 0
user       Hello? Is anyone there?                                  history
assistant  "Welcome, traveler."                                     history
system     A storm is rolling in from the north.                    lore from bottom 1
user       Is there shelter nearby?                                 newest message
```

With **Squash system messages** on, the two system messages at the top travel as one.

### Post-processing {#post-processing}

Some servers are strict about which roles may follow which. **Prompt post-processing** reshapes the finished list to suit them:

| Mode | What it does |
|---|---|
| **None** (default) | The list is sent as built. |
| **Merge consecutive** | Neighboring messages with the same role are joined into one. |
| **Semi-strict** | Merge, then every system message after the first becomes a user message, then merge again. |
| **Strict** | Semi-strict, and if the leading system message is not followed by a user message, a user message reading "\[Start a new chat\]" is inserted. |
| **Single user message** | Everything is folded into one user message, each part labeled "Name: " with its speaker. |

## Text completions {#text-completions}

A text-completions model receives one block of text and continues it, so the prompt has to spell out who is speaking with the markers that model was trained on. That is the instruct template's job. The pieces go in this order:

1. The **story string**: the **Story string prefix**, then the system prompt, then the **Story string suffix**. If there is nothing to put in it, the whole story string is omitted.
2. The **Chat start** text, then the history with the lore placed inside it. Each message is wrapped in its role's prefix and suffix sequences.
3. The **generation prefix**, which opens the model's turn and leaves it unfinished for the model to complete.

With the built-in **ChatML** template, which wraps its sequences in line breaks, a short chat renders like this:

```
<|im_start|>system
You are a storyteller. Write Seraphina's next reply…
Ada is a wandering cartographer…
Seraphina is a guardian of the forest…<|im_end|>
<|im_start|>system
The two meet at the edge of the Vale.<|im_end|>
<|im_start|>user
Hello? Is anyone there?<|im_end|>
<|im_start|>assistant
"Welcome, traveler."<|im_end|>
<|im_start|>user
Is there shelter nearby?<|im_end|>
<|im_start|>assistant
```

The line about the Vale is a lore entry at **From top** distance 0, so it opens the history as a system turn of its own and never joins the story string.

A few rules fill in the details. Reply content is trimmed of surrounding whitespace. Speaker names are the name recorded on each message, or failing that the chat's Player, the Narrator, or "System". The **Player filler message**, when the template has one, is a Player turn inserted where the history would otherwise open with something other than your own turn, such as the Narrator speaking or a system lore entry: at the start of the history, or at the very end when there are no messages. Some models refuse to begin with their own turn, and the filler gives them a Player turn to answer.

The generation prefix is the **Narrator prefix for turn end** if the template has one, otherwise the **Narrator prefix**. With **Emit empty reasoning at turn end** on, an empty reasoning block (the reasoning prefix followed at once by the suffix) is appended so the model skips its thinking. With **Include names** on, the Narrator's name and a colon follow.

## The instruct template {#instruct-template}

Instruct templates apply to text completions only; a chat-completions server does its own formatting. Ashyo ships templates for the common model families, listed under [Built-ins](@/library.md#built-ins), and **Raw role labels** is the default, writing plain "Player:", "Narrator:" and "System:" labels. The fields:

| Field | Default | What it does |
|---|---|---|
| **Sequences as stop strings** | on | Send the Player, Narrator and system prefixes as stop strings, so the model stops when it starts someone else's turn. |
| **Wrap sequences in newlines** | off | Put a line break after every prefix, and use a line break where a suffix is empty. |
| **Include names** | off | Put "Name: " before each of your messages and each reply. |
| **System uses the same format as the player** | off | Wrap system messages in the Player prefix and suffix instead of the system ones. |
| **Player prefix**, **Player suffix** | empty | The text around each of your messages. |
| **Player filler message** | empty | A stand-in Player turn for a history that would otherwise begin with the Narrator. See above. |
| **Narrator prefix**, **Narrator suffix** | empty | The text around each reply. |
| **Narrator prefix for turn end** | empty | A different prefix for the generation prefix only, when the model wants its last turn opened differently. |
| **System prefix**, **System suffix** | empty | The text around system messages inside the history, such as lore entries. |
| **Story string prefix**, **Story string suffix** | empty | The text around the story string at the top. |
| **Stop sequence** | empty | One or more strings that end the reply, on top of those derived from the sequences. |
| **Reasoning prefix**, **Reasoning suffix** | empty | The markers a thinking model puts around its reasoning, so Ashyo can split it from the reply. |
| **Emit empty reasoning at turn end** | off | Append an empty reasoning block to the generation prefix to skip the model's thinking. |

## Where things land in the history {#placement}

Only the system prompt sits above the history. Lore entries go inside the history, counted from one of its ends as their [Position](@/lore.md#positions) says. **From top** counts from the oldest message kept in the prompt: distance 0 goes just before it and distance N just after the Nth message. **From bottom** counts back from the newest message: distance 0 goes after it and distance N just above the Nth newest. A distance longer than the history lands at its far end.

When several entries land in the same spot, the **From top** ones go first, then the rest in insertion order, whatever their roles. In text completions, neighboring entries in one spot with the same role merge into one turn, one entry per line, however they got there. In chat completions each entry stays its own message unless squashing or post-processing joins it to a neighbor.

## Context formatting {#formatting}

Three switches on the context template tidy text wherever Ashyo formats it: your sends, the model's replies, the system prompt and lore content.

- **Normalize whitespace** (off). Runs of blank lines are capped at one blank line, and leading and trailing whitespace is removed.
- **Trim spaces** (on). Whitespace at the start and end is removed.
- **Trim incomplete sentences** (off). Text is cut after its last sentence end: a period, exclamation mark, question mark or ellipsis, along with any closing quote, bracket or asterisk that follows it. A model that stops mid-sentence at its token limit loses the dangling fragment.

## Stop strings {#stop-strings}

A stop string tells the server to end the reply the moment it produces that text. With chat completions, only the **Stop** list from your [samplers](@/samplers.md) is sent. With text completions, Ashyo combines several sources and removes duplicates:

- The samplers' **Stop** list.
- The instruct template's **Stop sequence**.
- With **Sequences as stop strings** on: each line of the **Player prefix**, **Narrator prefix**, **Narrator prefix for turn end** and **System prefix**.
- With **Names as stop strings** on: a line break followed by the Player's name and a colon, so the model cannot start speaking for you.
- With **Chat start as a stop string** on: a line break followed by the **Chat start** text, when it is not empty.

Banned tokens work alongside them: the global bans from the samplers' **Global bans** row go out ahead of the chat's own on every text-completions request. See [Samplers](@/samplers.md#bans).
