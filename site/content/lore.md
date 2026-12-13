+++
title = "Lore books"
description = "A lore book is a collection of facts about your world that the model only sees when they matter. Each entry has a few keywords and a piece of text; when a keyword turns up in the recent conversation, the text slips into the prompt. The castle's history, how magic works, who the rival faction is: all of it can be ready without filling the prompt every turn."
weight = 10

[extra]
group = "Participants and prompts"
+++

## What a lore book does {#what-lore-is}

Every time Ashyo builds a prompt, it scans the last few messages of the chat for the keys of every entry in every book on the chat's list. An entry whose key appears fires, and its content is placed into the prompt at the position you chose for it. Entries that do not fire cost nothing. A few switches change the basic picture: an entry can be **Constant** and fire every time, it can stay active for a few messages after firing, it can require a second keyword, and it can be held back by a dice roll. All of that is below.

Books are made and edited on the **Lore books** tab of the [Library](@/library.md#lore-books). There you can also sort the entry list, filter it by typing, and move or copy entries between books.

## Which books are in play {#books}

A chat reads lore from its own list of books: the **Lore books** list on the [Lore tab of Settings](@/settings.md#lore), with **Add lore book**, **Move up**, **Move down** and **Remove**. With no chat open, this list is the default for new chats, so a book you want in every chat goes there, and a chat that already exists gets it by adding it to its own list. A book listed twice is used once.

The entries of every listed book are checked together, from the highest **Insertion order** down (the default is 100), and entries with the same order keep the order of their books in the list. Being checked earlier matters when the [lore budget](#budget) runs out, because earlier entries get their share first. An entry can be unchecked in its book's list to disable it without deleting it.

## Anatomy of an entry {#entries}

An entry is labeled by its **Comment**, or by its keys when the comment is empty. The parts you will touch most often:

- **Keys.** The words that make it fire, separated by commas.
- **Content.** The text that goes into the prompt. Macros work here, so `{{narrator}}` and `{{player}}` expand. See [Macros](@/macros.md).
- **Position.** Where in the chat history the content lands. See [Positions](#positions).
- **Insertion order.** Sorts entries against each other, both for checking and for placement.

Everything else is optional and explained in the sections that follow. The [full field reference](#entry-fields) at the end of this page lists every field with its default.

## Keys and matching {#keys}

Keys are trimmed, blank ones are ignored, and macros in them are expanded before matching, so a key of `{{player}}` matches the Player's name. Every key matches as plain text, and a comma always separates two keys: `dragon, wyrm` is two keys, and the entry fires when either appears.

Two chat-wide settings decide how keys match, and every entry can override them with its own **Case-sensitive** and **Match whole words** fields set to **Yes** or **No** instead of **Default**:

- **Case-sensitive keys.** Off by default, so `Dragon` and `dragon` both match.
- **Match whole words.** On by default, so `cat` does not fire on "category". It applies to every key without a space, punctuation and all, and such a key fires only where no letter, digit or underscore touches either end of it. Only the unaccented letters A to Z count as letters here, so `caf` still fires on "café". A key with a space matches wherever it appears.

### How far back Ashyo looks {#scan-depth}

**Lore scan depth** on the Lore tab sets how many of the newest messages are scanned, two by default. An entry's own **Scan depth** overrides it (0 to 1000). A depth of 0 turns key matching off for that entry, which is useful for an entry that should fire only through [recursion](#recursion), a [decorator](#decorators) or **Constant**. Messages are scanned newest first.

With **Scan with names** on (the default), each scanned message is prefixed with its speaker's name, so a key that is the Narrator's or the Player's name fires whenever that speaker speaks.

### Secondary keys {#secondary-keys}

Turn on **Selective** and the entry needs more than a primary key. **Secondary keys** hold the second list, and **Secondary logic** says how they combine with a primary match:

| Secondary logic | Fires when a primary key matches and… |
|---|---|
| **Any secondary key** (default) | at least one secondary key also matches. |
| **All secondary keys** | every secondary key matches. |
| **No secondary key** | none of the secondary keys match. |
| **Not all secondary keys** | at least one secondary key is missing. |

So an entry about the royal court that should not fire during a tavern scene has `king, queen, court` as its keys, `tavern, inn` as its secondary keys and **No secondary key** as its logic.

### Constant entries {#constant}

A **Constant** entry fires every time without looking at keys. It still respects the generation-type filter, the [budget](#budget), and the [Trigger %](#probability) roll, so it is not quite unconditional. Use it for the facts the model should never be without.

### Decorators {#decorators}

Lines at the very top of an entry's content that start with `@@` are decorators, and they are stripped before the content is sent. Two are understood: `@@activate` forces the entry to fire, and `@@dont_activate` keeps it from firing. A decorator Ashyo does not know is dropped, and a line starting with `@@@` right after one is read as the fallback to use in its place. Decorators are checked before **Constant** and before keys, so `@@dont_activate` wins over both.

### Generation types and the order of checks {#activation}

Tick **Send** or **Swipe** under **Generation types** to limit the entry to that kind of generation. With none ticked, shown as "All", it can fire on every kind.

Putting it all together, the checks run in this order: the entry is enabled, the generation type passes, then decorators, then **Constant**, then an active [sticky](#timed), and only then the keys.

## Recursion {#recursion}

With **Recursive scan** on (the default), the content of every entry that fired is itself scanned for keys in a further pass, so an entry about the castle can wake an entry about the castle's ghost even if the chat never mentioned the ghost. Passes repeat until nothing new fires. Two entry fields shape this:

- **Prevent further recursion.** This entry's content is not scanned, so it cannot wake others.
- **Non-recursable.** This entry cannot be woken by another entry; only the chat itself can fire it.

**Maximum recursion steps** on the Lore tab caps the number of passes, counting the first one; 0 means no limit and the range is 0 to 10. An entry with **Delay until recursion** set to N waits until recursion reaches level N before it can fire. Once ordinary recursion has run out of new matches, the delayed levels run one after another in ascending order. An entry whose level is never reached is reported as skipped in the [itemization](#debugging).

## Minimum activations {#minimum-activations}

If fewer entries fire than **Minimum activations** asks for, Ashyo widens the scan one older message at a time, rechecking the keys, until enough entries fire or it reaches **Minimum activations depth** messages back. A depth of 0 lets it go up to 1,000 messages. Entries that already fired, failed their roll, lost their group or are on cooldown or delay are not reconsidered during the widening. Both rows default to 0, which turns the feature off.

<div class="callout warn">
<span class="label">Heads up</span>

**Minimum activations** and **Maximum recursion steps** exclude each other. Setting one above zero resets the other to zero.

</div>

## Inclusion groups {#groups}

Give several entries the same **Inclusion group** name and only one of them fires per pass, which is how you make variants: three descriptions of the weather, one chosen each turn. An entry can belong to several groups by separating the names with commas. The winner is picked like this:

1. A member that is [sticky](#timed) wins outright.
2. With **Group scoring** on, only the members that matched the most keys stay in the running. It can be turned on for the whole chat on the Lore tab or per entry with the entry's own **Group scoring** set to **Yes** or **No**; the default is off.
3. If any remaining member has **Prioritize** on, the one with the highest insertion order among those wins.
4. Otherwise one is drawn at random, weighted by **Group weight** (1 to 10000, default 100).

A winner of one group also wins every other group it belongs to, and a group that was already won in an earlier pass makes later members lose. The losers are listed with their winner in the [itemization](#debugging).

## Trigger % {#probability}

**Trigger %** gives an entry a chance to fire instead of a certainty. Every time it would otherwise fire, Ashyo rolls 1 to 100 and the entry needs the roll to land within its percentage; the default of 100 always passes. Sticky entries skip the roll, and nothing rolls once the [budget](#budget) has closed. When a prompt has to be re-planned during one generation, for example because the server reported it was too long, the same rolls and group picks are reused, so the lore does not reshuffle under you.

## Sticky, cooldown and delay {#timed}

Three fields give an entry a sense of time, counted in messages of the chat as it is sent:

- **Sticky** N keeps an entry active for N more messages after it fires, even if its keys are gone.
- **Cooldown** N blocks an entry for N messages after it fires, or after its sticky period ends.
- **Delay** N keeps an entry from firing until the chat has at least N messages.

Say an entry called "Thunderstorm" has the key `storm`, **Sticky** 3 and **Cooldown** 5. The word appears in message 10, so the entry fires. It stays in the prompt for messages 11, 12 and 13 whether or not anyone mentions the weather. Then its cooldown runs for messages 14 through 18, and even a chat full of storms will not bring it back. From message 19 it can fire again. Give it **Delay** 20 as well and none of this starts before the chat is twenty messages long.

An active sticky wins over a cooldown. Setting a length to 0 ends an effect that is running, and a deleted entry's effect simply runs out. If you rewind the chat to a point at or before an effect began by deleting messages, the effect is dropped, except for a cooldown that followed a sticky, which stays. A cooldown or delay only shows up in the itemization when the entry would otherwise have fired, so you are never told about blocked entries that would not have fired anyway.

## The lore budget {#budget}

Lore shares the context with the chat, so it gets an allowance. **Lore budget (%)**, 25 by default, is a share of the context size minus the generation reserve (your max tokens), never less than one token. **Lore budget cap** puts a hard ceiling on it in tokens; 0 means no cap. Entries are charged their estimated size in the order they are checked. The first entry that would reach the budget closes it, and once the current pass finishes no more entries fire. An entry with **Ignore budget** on fires regardless, though its size still counts against the budget for everyone after it.

There is no lore budget when the chat has no books, or when the context size is unknown, in which case everything that fires goes in. The budget decides what fires; whether the prompt as a whole fits is a separate question answered in [Context and budget](@/context.md#budget).

## Positions {#positions}

Every fired entry goes into the chat history as a message of its own. **Position** picks the end of the history it counts from, and **Distance** says how many messages in from that end it lands. **Role** picks who the message speaks as: **System** (default), **Player** or **Narrator**.

| Position | Where the content goes |
|---|---|
| **From top** (default) | Counted from the oldest message kept in the prompt. Distance 0 goes just before that message and distance 2 just after the second one. When older messages are evicted, the entry keeps its distance from the oldest message left. |
| **From bottom** | Counted back from the newest message. Distance 0 goes after the newest message and distance 4 just above the fourth newest. |

A new entry sits **From top** at distance 0 as a **System** message. Distance runs from 0 to 9999. A distance longer than the history lands at its far end, so **From top** goes after the newest message and **From bottom** goes before the oldest.

When several entries land in the same spot, the **From top** ones come first, then the rest by **Insertion order** from the lowest up, whatever their roles. Content is macro-expanded and run through the [context formatting](@/prompt.md#formatting) switches. An entry with empty content still fires, which matters for recursion and groups, but adds nothing to the prompt.

With chat completions each entry is its own message. A system entry at **From top** distance 0 merges into the system prompt's message only when **Squash system messages** or **Prompt post-processing** joins them. With text completions, neighboring entries with the same role in one spot share one turn, one entry per line. See [Where things land in the history](@/prompt.md#placement).

Lore that has to be evicted to fit an over-budget prompt leaves in the reverse of the order it is checked in, from the lowest **Insertion order** up. See [Eviction](@/context.md#eviction).

## Lore settings for the chat {#settings}

The **Lore** tab of [Settings](@/settings.md#lore) holds the chat's books and these activation settings. Like every per-chat setting they can be saved into the defaults new chats start from.

| Setting | Default | What it does |
|---|---|---|
| **Lore scan depth** | 2 | How many of the newest messages are scanned for keys, 0 to 1000. See [How far back Ashyo looks](#scan-depth). |
| **Lore budget (%)** | 25 | The share of the context, after the generation reserve, that lore may use, 1 to 100. |
| **Lore budget cap** | 0 | A ceiling on the budget in tokens, 0 to 65536; 0 is no cap. |
| **Minimum activations** | 0 | Widen the scan until this many entries fire, 0 to 100; 0 is off. |
| **Minimum activations depth** | 0 | How far the widening may go, 0 to 100 messages; 0 allows up to 1,000. |
| **Recursive scan** | on | Scan fired entries' content for more keys. |
| **Maximum recursion steps** | 0 | Cap on scanning passes including the first, 0 to 10; 0 is unlimited. |
| **Scan with names** | on | Prefix each scanned message with its speaker's name. |
| **Case-sensitive keys** | off | Keys match case exactly, unless an entry overrides it. |
| **Match whole words** | on | Single-word keys match whole words only, unless an entry overrides it. |
| **Group scoring** | off | In an inclusion group, keep only the members matching the most keys. |

## Entry field reference {#entry-fields}

Every field of a lore entry, in the groups the editor shows them.

### Basics {#fields-basics}

| Field | Default | What it does |
|---|---|---|
| **Comment** | empty | The entry's label in lists. Not sent to the model. |
| **Keys** | empty | Comma-separated words or phrases that fire the entry. |
| **Secondary keys** | empty | A second list, used when **Selective** is on. |
| **Selective** | off | Require the secondary keys as well. |
| **Secondary logic** | Any secondary key | How the secondary keys combine; shown only when **Selective** is on. |
| **Constant** | off | Fire without a key match. |
| **Enabled** | on | A disabled entry is never checked. |
| **Insertion order** | 100 | Sorts entries for checking (highest first) and placement (lowest first). |
| **Trigger %** | 100 | The chance the entry fires when it otherwise would, 0 to 100. |

### Recursion and groups {#fields-recursion}

| Field | Default | What it does |
|---|---|---|
| **Non-recursable** | off | Cannot be fired by another entry's content. |
| **Prevent further recursion** | off | Its own content is not scanned for keys. |
| **Delay until recursion** | 0 | Hold the entry until recursion reaches this level. |
| **Inclusion group** | empty | Group names, comma-separated; one winner per group. |
| **Prioritize** | off | Win the group by insertion order instead of by weight. |
| **Group weight** | 100 | Weight in the random pick, 1 to 10000. |
| **Group scoring** | Default | **Yes** or **No** overrides the chat's setting. |

### Timing and budget {#fields-timing}

| Field | Default | What it does |
|---|---|---|
| **Sticky** | 0 | Stay active this many messages after firing. |
| **Cooldown** | 0 | Stay blocked this many messages after firing or after sticky ends. |
| **Delay** | 0 | Do not fire before the chat has this many messages. |
| **Ignore budget** | off | Fire even after the lore budget has closed. |

### Placement {#fields-placement}

| Field | Default | What it does |
|---|---|---|
| **Position** | From top | The end of the history the entry counts from. See [Positions](#positions). |
| **Distance** | 0 | Messages in from that end, 0 to 9999. |
| **Role** | System | The role of the inserted message. |

### Matching {#fields-matching}

| Field | Default | What it does |
|---|---|---|
| **Scan depth** | Default | Messages to scan for this entry, 0 to 1000; unset uses the chat's. |
| **Case-sensitive** | Default | **Yes** or **No** overrides the chat's setting. |
| **Match whole words** | Default | **Yes** or **No** overrides the chat's setting. |

### Filters and content {#fields-filters}

| Field | Default | What it does |
|---|---|---|
| **Generation types** | All | Fire only on the ticked kinds: **Send**, **Swipe**. |
| **Content** | empty | The text that enters the prompt. Opens in the full text editor. |

## Seeing why an entry did or did not fire {#debugging}

Lore is the part of a prompt most likely to surprise you, so every reply keeps a record of what its lore did. Mark the reply in the transcript and press <kbd>i</kbd>. The [itemization](@/context.md#itemization) shows each lore entry that made it into the prompt with the reason it fired, and lists the entries that were skipped with the reason they were not.

A fired entry is labeled with its trigger: **Always included**, **Constant**, **Decorator @@activate**, or **Matched "key"** followed by where the match was found when that was another entry's content during recursion or a message reached by a widened scan, and by the secondary clause that applied. A sticky entry reads **Sticky, N more messages**. An entry that won its group says how: most keys, prioritized, weighted pick, kept by group, or sticky. One that passed its roll shows "rolled X of Y%".

A skipped entry gives one of these reasons: over budget, delayed until recursion, failed roll, lost group (naming the winner), on cooldown, or delayed. If you are debugging a book, the [prompt inspector](@/context.md#inspector) is the other tool worth knowing: turn it on with `/inspect` and every send shows you the finished prompt before it leaves.
