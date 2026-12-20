+++
title = "Settings and presets"
description = "Settings is where you decide how a chat talks to its model and what it says: the connection, the samplers, the pieces of the prompt, who is talking and which lore books are in play. Every chat carries its own copy of these choices, and the [Library](@/library.md) holds the presets they start from. This page explains how the two fit together, then walks every tab."
weight = 8

[extra]
group = "Participants and prompts"
+++

## How settings work {#how-settings-work}

Type `/settings` or press <kbd>Ctrl+S</kbd> to open the screen, from the chat screen or the [chat picker](@/chats.md#picker). Its title reads **Settings** followed by the version, and the pane on the left lists the tabs: **General**, **Appearance**, **Connection**, **Samplers**, **Prompt**, **Participants** and **Lore**. The Samplers tab appears once a provider is chosen, because the samplers on offer depend on the protocol that provider speaks.

What you are editing depends on where you opened it from:

- **With a chat open**, Settings edits that chat and nothing else. Two chats can use different models, system prompts and lore books at the same time.
- **With no chat open**, Settings edits the defaults that every new chat starts from. This is what you see on first run, when Ashyo opens the Connection tab with the notice "Set up a connection to start chatting." above the keys in its footer.

General and Appearance are different: they are about the app, not about a chat, so they are global and take effect the moment you change them.

The Connection, Samplers and Prompt tabs show a status line reading "No unsaved changes." or "N unsaved changes." That count is the number of values you have changed away from the selected preset. The chat remembers them, so nothing is lost when you leave; "unsaved" means they have not been written back into the preset yet. See [Presets](#presets).

Changing a chat's settings refreshes its connection details in the background.

## Overrides {#overrides}

Every value on the Connection, Samplers and Prompt tabs comes from a preset. When you change one of those values in Settings, you are not editing the preset. You are giving this chat, or the defaults, an *override* that wins over the preset's value.

- **Overrides are marked.** An overridden row gets a **∗** before its label and a note under it showing what it is overriding: "Inherits: X" on connection rows, "Default: X" on sampler rows, and "Preset: X" on the system prompt row.
- **Reset puts it back.** Press <kbd>Tab</kbd> on an overridden row and choose **Reset** to return to the preset's value. A row that is not overridden has no Reset.
- **Matching values are not overrides.** If you set a value equal to what the preset already says, the mark disappears.
- **Switching clears.** Choosing a different connection preset or a different provider drops every connection override.
- **Empty connection fields** fall back to the provider's own defaults, such as KoboldCPP's address and port.
- **Samplers need a provider.** Changing a sampler before a provider is chosen is refused, since Ashyo cannot know which samplers apply.

<div class="callout">
<span class="label">Tip</span>

Overrides are how you experiment. Try a higher temperature or a different system prompt in one chat without touching the preset every other chat uses. When you like the result, save it into the preset or save it as a new one.

</div>

## Presets {#presets}

Each of these sections starts with a **Preset** row showing which Library item it uses. Connection presets list as "name · provider · protocol". Where it makes sense the list offers **None**; when there is nothing to choose, the row notes "No saved presets." Press <kbd>Enter</kbd> on the row to pick, or <kbd>Tab</kbd> to see its actions:

- **Save.** Writes your overrides into the selected preset and clears them, so every chat using that preset picks up the change. Offered only when a preset is selected and you have changes. Context and instruct templates never offer it, because their fields edit the template directly (see [Prompt](#prompt)). Saving a connection with no provider is refused.
- **Save as.** Asks for a name, suggesting "Untitled", then makes a new preset from the current selection plus your overrides and selects it. This is the usual way to turn a good experiment into something reusable.
- **Rename.** Renames the selected preset. Every open chat that uses it follows the new name; a chat that is not open falls back to that kind's default the next time it opens.
- **Delete.** Asks "Delete preset?" The default answer is Keep.
- **Reset all** and **Neutralize**, on the sampler Preset row only. Reset all drops every sampler override and returns to the preset. Neutralize sets every sampler to its built-in default value, which is a quick way to start from a known place. See [Samplers](@/samplers.md#presets).

After Save or Save as, "saved preset" shows on the status bar for a few seconds.

If you pick a different preset while you still have unsaved changes, Ashyo asks what to do with them: **Discard and switch**, **Save then switch**, or **Cancel**. Save then switch is offered only when there is a preset selected to save into.

Open chats stay in step with the Library. Renaming a preset or a lore book updates every open chat that selects it. A chat that is not open is left as it is until it next opens: then a preset it names that has since been renamed or deleted falls back to that kind's default, lore books no longer in the Library are dropped from its list, an account its provider no longer has becomes none, and a provider that no longer exists is cleared.

## General {#general}

Two rows, both global and applied at once.

- **Close idle chats after.** Whole hours, 4 by default. A chat you have left open in the background is closed quietly once it has been idle this long, which frees its memory. 0 keeps every chat open. See [Open chats](@/chats.md#open-chats).
- **Log level.** One of off, error, warn, info (the default), debug and trace. The help text says it all: "Choose how much Ashyo records in ashyo.log and the log viewer. Off records nothing." See [Log level](@/files.md#log-level).

## Appearance {#appearance}

Everything about how chats look and sort. Each change applies on the spot, to every open chat.

| Row | Default | What it does |
|---|---|---|
| **Theme colors** | Ashyo Dark | One of ten schemes: Ashyo Dark, Ashyo Light, Graphite, Mist, and Blue, Rose or Violet variants of Graphite (dark) and Mist (light). The list previews each scheme live as you move through it, with the hint "↑↓: preview, enter: choose, esc: cancel". See [Themes](@/screen.md#themes). |
| **Chat sort criteria** | Modified | How the chat picker orders chats: Name, Created, Modified, Turns, Duration or Size. <kbd>Alt+S</kbd> in the picker changes this too and saves it here. See [Sorting](@/chats.md#sorting). |
| **Sort chats ascending** | off | The picker's direction. Off puts the newest or largest first. |
| **Lore entry sort criteria** | Book order | How a lore book's entries list in the Library: Book order, Comment or Insertion order. |
| **Sort lore entries ascending** | on | The entry list's direction. |
| **Show message timestamps** | on | The time in each message header. |
| **Show message indices** | on | The `#N` number in each header, the same number the [number commands](@/composer.md#message-numbers) use. |
| **Show message token count** | off | How many tokens a reply took, when known. |
| **Show message duration** | off | How long a reply took to generate, when known. |
| **Show context marker** | on | A row of hyphens in the warning color where the model's view of the history began on the last generation. See [Eviction](@/context.md#eviction). |
| **Verbose mode** | off | Shows each reply's reasoning in full. <kbd>Alt+V</kbd> flips it from the chat screen and saves it here. See [Reasoning](@/transcript.md#reasoning). |
| **Reply alert** | When unfocused | A desktop notification when a reply finishes or fails: Off, When unfocused or Always. See [Alerts](@/screen.md#alerts). |

## Connection {#connection}

This tab holds the route to your model: a **Preset** row, then **Provider** and **Protocol** under Route, the address or base URL under Endpoint, an **Account** with its API key under Authentication, the **Model**, any **Extra request fields**, OpenRouter's routing rows, and the **Context size** with **Auto-update on connect**. Only the fields your provider uses are shown. Under the Test heading, the **Connection** row runs a test when you press <kbd>Enter</kbd> and reads "Connecting", then "Connected" or "Disconnected" with the reason; it reads "Not tested" before that and again after a change on the Connection, Samplers, Prompt or Lore tab, and such a change made while a test runs cancels the test, unless it is to **Context size**. Every row is explained in [Connections](@/connections.md).

## Samplers {#samplers}

Until a provider is chosen this tab says "Select a provider to set its samplers." After that it shows a **Preset** row labeled with the protocol, such as "Preset (Text Completions)", then the samplers in groups. Each row's note shows the default as "Default: X" when you have overridden it and the allowed range as "min · max · step". Values display as they would be sent. A **Global bans** row sits with the text-completions bans and applies under every text preset. The samplers themselves, their defaults and which providers accept them are in [Samplers](@/samplers.md).

## Prompt {#prompt}

Three sections, one for each piece of the prompt you can swap.

- **System prompt.** A **Preset** row that allows None, and a **System prompt** row that previews the first six lines of the text, or "No system prompt." when it is empty. <kbd>Enter</kbd> opens the full editor. When you have edited the text away from the preset, the row is marked and notes "Preset: N characters" or "Preset: None".
- **Context template.** A selector with no None, then the template's fields. These fields edit the template itself, not an override, so a change here applies to every chat using that template. Fields that only matter for one protocol say so in their note. What each field does is in [Context template](@/prompt.md#context-template).
- **Instruct template.** Shown only when the connection uses text completions. A selector and the template's fields, again edited in place. See [Instruct template](@/prompt.md#instruct-template).

## Participants {#participants}

Who is in the chat: two names that the chat holds itself. The **Player** is you, or whoever you are playing. Your messages are labeled with this name in the transcript, and {{player}} expands to it in prompts and lore. The **Narrator** is the name the model writes under. It tells the story and speaks for everyone in it, while the story's characters live in the system prompt, the lore and the chat so far. Its replies are labeled with this name, and {{narrator}} expands to it. See [Macros](@/macros.md).

A chat takes both names from the defaults for new chats when the chat is made and keeps them from then on, so changing a default leaves every existing chat with the names it was written under. Out of the box the names are **Player** and **Narrator**.

To change them, open `/settings` with no chat open and go to this tab. The **Player** and **Narrator** rows note "New chats start with this name." and edit like any short field. A blank name is refused with "Name is required." In a chat's own settings the two rows show that chat's names with the note "Fixed when the chat was made." and cannot be edited. No preset holds the names, so this tab has no unsaved-changes line and no Save action.

The names also guard the reply. **Names as stop strings** and **End replies where the player speaks** stop the model when it starts a line as the Player, and **Strip the Narrator's name from replies** drops a leading Narrator label. See [How replies are cleaned up](@/prompt.md#reply-processing).

<div class="callout">
<span class="label">Tip</span>

Write the story's people and places, your own character included, into the [system prompt](@/prompt.md#system-prompt) or a [lore book](@/lore.md). The Narrator plays everyone but you.

</div>

## Lore {#lore}

The **Lore books** row holds the chat's own books as an ordered list: **Add lore book** adds one, and each book has **Move up**, **Move down** and **Remove**. These are the only books the chat reads lore from. The Activation rows below tune how entries fire; what each one means is explained in [Lore books](@/lore.md#settings).

| Row | Default | Range |
|---|---|---|
| **Lore scan depth** | 2 | 0–1000 |
| **Lore budget (%)** | 25 | 1–100 |
| **Lore budget cap** | 0 | 0–65536 |
| **Minimum activations** | 0 | 0–100 |
| **Minimum activations depth** | 0 | 0–100 |
| **Recursive scan** | on |  |
| **Maximum recursion steps** | 0 | 0–10 |
| **Scan with names** | on |  |
| **Case-sensitive keys** | off |  |
| **Match whole words** | on |  |
| **Group scoring** | off |  |

<div class="callout warn">
<span class="label">Heads up</span>

Minimum activations and Maximum recursion steps cannot both be on. Setting either one above zero sets the other back to zero.

</div>

These rows belong to the chat rather than to a preset, so the Lore tab has no unsaved-changes line and no Save action.

## Moving around and editing rows {#board}

Settings and the Library share one layout and one set of keys. The screen is split by a vertical rule: the pane on the left lists the tabs, the pane on the right lists that tab's rows. The pane that takes your keys fills its highlighted row with the accent color, and the other pane draws its chosen row's text in the accent color, so you can tell which pane is listening. Neither fill touches the rule: one blank column separates it from each pane.

<kbd>←</kbd> / <kbd>→</kbd>
: Switch between the two panes.

<kbd>↑</kbd> / <kbd>↓</kbd>
: Move between tabs or rows, skipping headings and tabs that do not apply right now (those show muted). If the tab you are on stops applying, the cursor moves up.

<kbd>PageUp</kbd> / <kbd>PageDown</kbd>
: Move a page at a time.

<kbd>Enter</kbd>
: Change the row. An on/off row flips. A choice opens a list. A long text opens the [full-screen editor](#text-editor). A short field edits in place. An action row runs.

<kbd>Tab</kbd>
: Open the row's actions, such as Save, Rename, Reset or Delete.

<kbd>Esc</kbd>
: Step back: close an open entry if one is open, otherwise clear a filter if one is typed, otherwise close the screen.

<kbd>Alt+S</kbd>, <kbd>Alt+&lt;</kbd>, <kbd>Alt+></kbd>
: Sort a tab's entries and set the direction, keeping the cursor on the same entry. Used by lore book entries in the Library.

Rows sit in sections with headings. Each row shows its label on the left and its value on the right, cut to fit one line, with **∗** marking an override. The footer shows the keys that apply right now, such as "← →: switch pane", "enter: change, tab: actions" and "esc: back", "esc: clear" or "esc: close", along with the row's help text. A refusal shows there in red instead. A failure or notice from something you did in Settings shows under the help text, right above the keys.

### Editing in place {#inline-editing}

Short fields open an editor beside the label, or below it when the window is narrow. <kbd>Enter</kbd> checks the value and saves it, <kbd>Esc</kbd> cancels. On a number, <kbd>↑</kbd> and <kbd>↓</kbd> step the value. Characters the field cannot take are ignored. A secret such as an API key is masked as you type and saved straight to the account. A paste is converted to fit the field.

- **Numbers** step to the next multiple of their step (1 for whole numbers, 0.01 for decimals unless the field says otherwise) and stay within their range, which the note shows as "min X · max Y · step Z". A blank clears an optional number. Pasting into a number is refused, and text that is not a number is refused with "*x*" is not a number.
- **JSON fields** such as extra request fields and logit bias take a JSON value; blank means unset, and bad input is refused with "Invalid JSON: …".
- **One-per-line lists** such as banned tokens, quantizations and model providers edit one entry per line.
- **Secrets** always open empty, never showing the saved value.

Values display in a compact form: a choice shows its label, a list shows "N entries", "N books" or "None", a checkbox list shows "N of M enabled", a three-way choice shows Default, Yes or No, an on/off row shows `[x]` or `[ ]`, newlines show as ↵, and anything longer than 80 characters is cut.

### Choice lists {#choice-lists}

A choice opens a list. <kbd>↑</kbd> and <kbd>↓</kbd> move, <kbd>PageUp</kbd> and <kbd>PageDown</kbd> page, <kbd>Enter</kbd> chooses and <kbd>Esc</kbd> backs out. Choosing the item that is already selected does nothing. The model list and the lore book list are long, so they filter as you type by name or description; <kbd>Esc</kbd> clears the filter before it closes the list. The model list starts on the current model, and for providers that accept any model id the list offers "Use *what you typed*". While a list is loading it says "Loading models…" for models and "Loading…" otherwise; other things you may see are "Nothing left to add.", "No matches for "x"." and "No models."

### Popups {#popups}

Small questions open over the board, near the cursor. There are four kinds: the actions menu, a titled choice with a line or two of detail, a Keep/Delete confirmation that defaults to Keep, and a one-line text field for names. Name prompts are titled "Save as", "Rename", "New *kind*" or "Account", and an empty name is refused.

<kbd>↓</kbd> or <kbd>Tab</kbd> / <kbd>↑</kbd>
: Next and previous item, wrapping around.

<kbd>Enter</kbd>
: Choose, or submit the name.

<kbd>Esc</kbd>
: Back out. Backing out of a Delete returns to the actions menu on the same item.

<kbd>Ctrl+Z</kbd> or <kbd>Ctrl+R</kbd>
: Undo and redo in a text field.

In a text field, <kbd>Tab</kbd> and newlines are ignored and pasted newlines become spaces. An error shows in red under the field.

### Lists of entries {#list-entries}

Some rows hold a list: a chat's lore books and a book's lore entries. A lore entry shows as a checkbox and its text, and <kbd>Enter</kbd> toggles the checkbox. Both lists end in an add row that appends a new entry, and a list of names adds from the names not yet used, saying "Nothing left to add." when there are none. <kbd>Tab</kbd> on an entry opens its actions: **Edit**, **Duplicate**, **Move up**, **Move down**, **Move to book**, **Copy to book**, **Delete** (which asks "Delete this entry?" and shows the text) or **Remove** (which does not ask), whichever apply to that list.

### The full-screen text editor {#text-editor}

Long texts such as system prompts and lore content open a full-screen editor titled by the field.

<kbd>Enter</kbd>
: Insert a newline.

<kbd>Ctrl+S</kbd>
: Save and close.

<kbd>Ctrl+Z</kbd> or <kbd>Ctrl+R</kbd>
: Undo and redo.

<kbd>Esc</kbd>
: Close at once if nothing changed. Otherwise a question offers **Discard and close**, **Save then close** or **Cancel**.

<kbd>Ctrl+Q</kbd>
: Quit Ashyo. With unsaved changes, the [quit question](@/screen.md#notice-line) says so, and quitting drops them.

<kbd>Home</kbd> / <kbd>End</kbd>
: Start and end of the row the cursor is on, as it wraps on screen. <kbd>Ctrl+Home</kbd> and <kbd>Ctrl+End</kbd> do nothing.

<kbd>Shift</kbd> with movement, <kbd>PageUp</kbd> / <kbd>PageDown</kbd>
: Select, and page (with <kbd>Shift</kbd>, select by pages).

A click places the cursor, a drag selects and the wheel scrolls. With text selected, the footer switches to "ctrl+c: copy, ctrl+x: cut, esc: clear".

### Filters {#filters}

Some lists filter as you type: lore entries in the Library, the model list, the lore book list. Any printable character starts the filter, which shows above the list as "🔍 *query*" only while it has text and scrolls sideways when long. Arrow keys and paging always go to the list, not the filter. <kbd>Esc</kbd> clears the filter. A filter has no undo, so <kbd>Ctrl+Z</kbd> does nothing there. Switching tabs or opening another box clears it too.

The mouse works everywhere on the board. The wheel scrolls the pane under the pointer, and while a popup is open it does nothing. A drag selects text in the full-screen editor.

A click on a category or a row highlights it and moves the keys to its pane, as <kbd>←</kbd> and <kbd>→</kbd> would. It never changes the row, so changing it still takes <kbd>Enter</kbd>. A click on a heading, or on a category that is unavailable such as **Samplers** without a protocol, does nothing. While a choice list is open, a click on one of its rows moves the list's highlight there, and while a value is being edited in place or a popup is open, a click does nothing.
