+++
title = "Context and budget"
description = "A model can only read so much at once. That limit is its context window, and in a long roleplay the chat outgrows it long before you are done. Ashyo treats the window as a budget: it works out what every part of the prompt costs, keeps what matters most, and drops the oldest history when something has to go. This page explains the arithmetic, what is never dropped, how costs are estimated, and the two tools that let you see the prompt itself."
weight = 14

[extra]
group = "Models"
+++

## The budget {#budget}

Three numbers decide how much of a prompt fits:

- **Context size.** The model's window in tokens, from the chat's connection. It is usually learned from the provider, or you set it by hand; see [Context size](@/connections.md#context-size).
- **Generation reserve.** Room kept free for the reply. It is the **Max length** or **Max tokens** sampler, see [Samplers](@/samplers.md#reserve).
- **Estimator margin.** A fixed 500 tokens of slack when the provider cannot count tokens exactly, so an estimate that runs slightly short does not overflow the model. With KoboldCPP and llama.cpp, which count exactly, the margin is 0.

The **effective budget** is the context size minus the reserve minus the margin, and the whole prompt must fit inside it. Lore has a budget of its own carved out of the same window, a percentage you set on the **Lore** tab, see [Lore books](@/lore.md#budget). All of this appears as the **Budget** block in a reply's [itemization](#itemization): a bar showing how much of its budget the prompt filled, with that share as a percentage rounded down, then rows for **Context size**, **Generation reserve**, **Estimator margin**, **Effective budget**, **Lore budget** as "used of allowed" and **Remaining**, with "Over budget" in red when the prompt did not fit. Where a provider reports the real count of the prompt it read, the bar shows that measured figure rather than the estimate.

A send needs a context size. If none is known, Ashyo asks the provider for one first, and when that fails too the send is refused: "The provider's context window is unknown and could not be retrieved. Test the connection or set a context size." The one place a prompt is planned without a size is the [inspector](#inspector) preview, and then nothing is evicted.

<div class="callout">
<span class="label">Tip</span>

Once the chat has a reply, the status bar's right end shows its usage as "used (pct%)": the tokens the last prompt used and their share of the budget it had to fit in, the same share its itemization's bar shows. It is the quickest way to notice a chat is about to start losing history. See [The screen](@/screen.md#status-bar).

</div>

## What gets dropped, and in what order {#eviction}

Some of the prompt is fixed and some is negotiable. Ashyo never evicts the system prompt or the instruct template's filler message. The message you just sent is pinned too. Everything else can go:

1. **Chat history, oldest first.** History is filled from the newest message backward. The first message that does not fit marks the cut: it and everything older is dropped, even if some small older message would have squeezed in. The model therefore always sees an unbroken run of the most recent turns.
2. **Lore last.** Lore entries outlive the history they sit in. They are dropped only when the fixed content and the pinned messages could not fit otherwise, in the reverse of the order lore is [checked in](@/lore.md#books), from the lowest insertion order up.

When the provider can count tokens, Ashyo measures the whole planned prompt after estimating it and evicts more if the measurement disagrees, in up to a few passes. If the server still answers that the prompt was too long, Ashyo trims again with one extra margin and resends once. A prompt that cannot be made to fit, because even the fixed parts and the pinned message exceed the budget, fails with "The prompt does not fit the context budget: X tokens against the Y that fit. The system prompt and the last player message are never evicted, so raise the context size, lower the generation reserve, or shorten them."

You can see where the model's view of history began in two places. The transcript draws a row of hyphens across the page in the warning color at that point when **Show context marker** is on, and the [itemization](#itemization) lists everything evicted as runs: the first and last message dropped, how many, and how many tokens they held, with lore entries one by one. Each run says how it was chosen: "Evicted oldest-first to fit the context budget." for history and "Evicted last-listed first to fit the context budget." for lore.

## Token estimation {#estimation}

Every item in the prompt gets a size from the best source available:

- **Backend token count.** The provider tokenized the text itself. KoboldCPP and llama.cpp count each item, the whole rendered prompt with its special tokens, and the reply. Hosted providers report counts for the prompt as a whole after the fact.
- **Byte classes.** Ashyo's own estimate from the kind of characters in the text: plain letters and spaces cost about a quarter of a token each, digits more, and multi-byte characters more still. It is close enough, and the estimator margin covers the difference.
- **Fixed template overhead.** The per-message wrapping a Chat Completions request carries, taken as 4 tokens per message after messages have been merged and post-processed. With Text Completions the overhead is the story string scaffolding, the instruct sequences and the generation prefix, counted as text; in single-user mode the "Name: " labels count too.
- **Unknown.** No source could size the item.

Counts are remembered per message while its text is unchanged, so a long chat is not recounted every turn. A count that fails, for example because a local server is down, silently falls back to the next source. Reply sizes come from the provider's usage figures, with the completion count excluding reasoning. When a reply records what the provider actually read, the itemization treats that as the measured total and shares it out across categories in proportion to their estimates.

## The prompt inspector {#inspector}

When you want to see exactly what is about to leave, turn on the inspector with `/inspect`. It is a per-chat switch, and the command's description in the completion list reads "Inspector: on" or "Inspector: off" so you always know its state. While it is on, sending and swiping each first open a **Prompt inspector** box showing the exact prompt after a short loading line: the rendered text for Text Completions, or the message list as JSON for Chat Completions. Scroll it with the usual keys, then press <kbd>Enter</kbd> to send it unchanged or <kbd>Esc</kbd> to cancel. What you previewed is what goes out, with one exception: a prompt planned while the context size was unknown is planned again at send time.

## Prompt itemization {#itemization}

After the fact, any reply can show you the prompt it came from. [Mark](@/transcript.md#mark) the reply in the transcript and press <kbd>i</kbd>. It works on one reply at a time, once the chat has finished loading, and even while a reply generates. A **Prompt itemization** box opens with three tabs you step through with <kbd>Tab</kbd> or <kbd>→</kbd> and back with <kbd>Shift+Tab</kbd> or <kbd>←</kbd>, or pick with a click: **Overview**, **Breakdown** and **Prompt as sent**. Tabs that have nothing to show are muted.

A reply moved after it was generated gets the note "Moved after it was generated. This is the context it was generated from, not its context now." at the top of each tab. A message with no recorded prompt shows "Nothing to show for this message." Turn numbers follow where each message sits now, and a message deleted since shows none.

### Overview {#overview}

The facts of the request: **Request** (send or swipe), **Provider**, **Protocol**, **Model**, **Instruct template**, **Served by** (the host that actually answered, where the provider reports one) and **Served model** when it differs from the one you asked for, **Player**, **Narrator** and **Generated**, followed by the reply's **Time to first token**, **Generation time** and **Token rate**. The generation time runs from the first token to the end of the reply and includes the time the model spent on its reasoning, and the token rate counts the reasoning tokens with the reply's own. A figure the reply never recorded, such as a token rate from a server that reported no token counts, is left out. Then the token breakdown by category, **Envelope overhead** (the template text around the messages), **System prompt**, **Injections** and **Chat history**, each with its count and share, and under **Injections** its lore. Once the reply has come back, these figures are fitted to the prompt total its server reported, so they add up to that total and none drops below zero. Then the **Budget** block described [above](#budget), followed by anything evicted and finally "Skipped lore entries (N)" with a reason per entry. Each of these three blocks lines up its values in one column to the right of its labels. A label longer than half the box is cut short with "…", and a value too long for its room wraps within its column. Counts are written with a comma every three digits, as in "Chat history (1,234)" or "12,345".

### Breakdown {#breakdown}

Every item in the prompt as one row: a ▶ or ▼ fold marker, a header such as "Turn 3 · Ada" or "Lore from bottom 4 (system) · Castle", a muted preview of the text and its token estimate on the right, or "—" when unknown. Estimates take commas the same way. The rows line up in columns, so every preview starts in the same place and every estimate ends in the same place. A header takes at most half the row and a longer one is cut with "…", as is a preview too long for its space. In a narrow box the previews disappear first, then every header is cut short, and the estimates always show in full. Move with <kbd>↑</kbd> and <kbd>↓</kbd> and press <kbd>Enter</kbd> to unfold a row. The mouse wheel scrolls the list without moving the highlight, which can scroll out of view until <kbd>↑</kbd> or <kbd>↓</kbd> brings it back. An unfolded item shows where it came from (**Context Template**, **Chat history** or **Lore book "name"**), its eviction policy (**Never** or **On overflow**), what triggered it if it is lore, and its full text. Turn numbers follow where each message sits now.

### Prompt as sent {#prompt-as-sent}

The prompt as one wrapped text, exactly as the provider received it. Drag with the mouse or press <kbd>Ctrl+A</kbd> to select, and <kbd>Ctrl+C</kbd> to copy. Text that is no longer available reads "\[content unavailable\]", or "\[content unavailable: message deleted\]" and "\[content unavailable: superseded by a later edit\]" when you have since deleted or edited the message it came from.

### Reading the lore labels {#lore-labels}

The itemization is the place to find out why a lore entry did or did not make it into the prompt. An entry that fired carries a trigger label: "Always included" for placed content that is not lore, "Constant" for a constant entry, "Decorator @@activate", "Matched "key"" with where the key was found (in a recursion pass, in a widened scan), "Matched "key" and "secondary"", "and every secondary key", "and no secondary key" or "without "secondary"" for the secondary-key rules, and "Sticky, N more messages". Group outcomes follow as "won group "G" by most keys", "as prioritized", "by weighted pick", "as kept by group "H"" or "as sticky", and finally "rolled X of Y%" for a probability roll.

An entry that did not fire is listed under "Skipped lore entries" with one of these reasons: "Over the lore budget (N tokens)", "Delayed until recursion" or "Delayed until recursion level N", "Failed its roll: X of Y%", "Lost group "G" to "W"", "On cooldown, N more messages" and "Delayed until the chat holds N messages". Each skipped entry is named like "Lore · Castle". What each of those mechanisms is, and the settings behind them, is explained under [Lore books](@/lore.md#debugging).

## Prompt records {#records}

Every reply can keep a record of the prompt that produced it: the request type, the provider, protocol and model, the settings in force, the measured and provider-reported counts, the budget, the lore report, every evicted run and every item with its estimate and provenance. The record is stored in the chat file beside the reply, which is what lets a reply's itemization survive a restart. The record of a reply also fixes where the model's view of history began for the **Show context marker** divider.

Records are compact because unchanged message text is read back from the chat itself rather than stored twice; only rewritten text and non-message items keep their own copy. Records written by a future version of Ashyo in a different format are ignored rather than converted. Timed lore effects such as sticky and cooldown are carried forward from the nearest earlier reply that still has a prompt in memory or a record, so they keep working after you delete or move messages. A chat made with [`/fork`](@/chats.md#forking) takes the records of the replies it copies, so their itemizations and timed lore carry on in it.
