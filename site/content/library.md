+++
title = "Library"
description = "The Library is where your reusable pieces live: connection and sampler presets, system prompts, context and instruct templates and lore books. [Settings](@/settings.md) picks from the Library for each chat; the Library is where you make, edit, import and export the items themselves."
weight = 9

[extra]
group = "Participants and prompts"
+++

## Tabs {#tabs}

Type `/library` or press <kbd>Ctrl+L</kbd> to open it, from the chat screen or the [chat picker](@/chats.md#picker). The pane on the left lists seven tabs, one per kind of item:

- **Connection presets**, the route to a model. See [below](#connection-presets) and [Connections](@/connections.md#presets).
- **Sampler presets (chat)** and **Sampler presets (text)**, one set per protocol. See [below](#sampler-presets) and [Samplers](@/samplers.md#presets).
- **System prompts**, the instructions that open the prompt. See [below](#system-prompts).
- **Context templates**, how the prompt is joined and how replies are cleaned up. See [below](#context-templates).
- **Instruct templates**, the tokens a text-completions model expects around each turn. See [below](#instruct-templates).
- **Lore books**, facts that join the prompt when the chat touches them. See [below](#lore-books) and [Lore books](@/lore.md).

Each tab opens with an item picker row labeled by the kind, such as **System prompt**, showing the item you are looking at. <kbd>Enter</kbd> on it lists every item of that kind. Below it come the item's fields. The item you chose stays chosen while you work, even as the screen refreshes. A tab with nothing in it says "No lore books" (or whichever kind) and offers a **New item** row.

Connection preset items show their Route (the Provider, which may be None, and the Protocol) followed by the provider's field groups, with unset fields showing the provider's defaults. Sampler preset items show their groups with each sampler's limits.

If one item fails to load, Ashyo reports it and the other tabs still load. Moving around and editing rows works exactly as in Settings; see [Moving around and editing rows](@/settings.md#board).

<div class="callout warn">
<span class="label">Heads up</span>

Templates are edited in place. A change to a context or instruct template applies to every chat that uses it, the moment you make it. There are no overrides for templates and no Save step. To try something without touching a template other chats rely on, duplicate it first with Save as in Settings, or make a New one here.

</div>

## Actions {#actions}

Press <kbd>Tab</kbd> on the item picker row to see what you can do with the kind and the item:

- **New.** Asks for a name in a prompt titled "New system prompt", "New lore book" and so on, then creates an item with default values and shows it.
- **Import.** Opens the file dialog to bring in an Ashyo item file. The imported item is revealed in the Library. See [Import and export](@/import-export.md).
- **Export.** Writes the item as a JSON file through the file dialog and confirms with "Exported to *path*." A connection preset exports without its account and without fields its provider does not use. See [Ashyo item files](@/import-export.md#ashyo-items).
- **Rename.** Asks for the new name. The Library, the defaults and your open chats follow; see [Names](#naming) for what a chat that is not open does.
- **Delete.** Asks "Delete this item?" The default answer is Keep.

An empty tab offers only New and Import. Individual entries inside an item, such as a lore entry, have their own actions on their own rows; see [Lists of entries](@/settings.md#list-entries).

## What comes built in {#built-ins}

Three kinds ship with a default you cannot delete:

| Kind | Default | What it holds |
|---|---|---|
| System prompt | **Default** | Empty. Chats start with no system prompt unless you write one. |
| Context template | **Default** | Every field at its default, as listed [below](#context-templates). |
| Instruct template | **Raw role labels** | Plain "Player:", "Narrator:" and "System:" labels around each turn. |

The instruct templates tab also ships a set of ready-made templates for common model families: Raw role labels, Alpaca, ChatML, Gemma 2, Gemma 4, Gemma 4 (Thinking), Llama 2 Chat, Llama 3 Instruct, Llama 4 Instruct, Mistral V1, Mistral V2/V3, Mistral V3 Tekken, Mistral V7, Mistral V7 Tekken and Phi. Llama 2 Chat and the Mistral templates share a filler message that opens the chat when it would otherwise start with the model's turn.

Built-in items cannot be renamed, but they can be edited: your changes are kept as a difference from the shipped version. You can delete a built-in template other than the defaults, but it comes back the next time Ashyo starts. Nothing ships for the other kinds: there are no sampler presets, connection presets or lore books until you make or import them. Providers are built into Ashyo and are not Library items.

## Names {#naming}

Every item has a name. Names are trimmed, required and must be unique within their kind; an empty name is refused with "Name is required." and a taken one with "Name already exists." Lists sort by name without regard to case. A new item starts from defaults, or as a copy when you use Save as in Settings.

Renaming and deleting reach what points at the item in the Library, the defaults and your open chats:

- Renaming a lore book updates the lists of books in the defaults and in open chats, and deleting one removes it from them. A chat that is not open drops a book that has since been renamed or deleted when it next opens.
- Renaming or deleting a preset repoints or clears every reference to it in the defaults new chats start from and in open chats. A chat that is not open is left as it is; when it next opens, a preset it names that has since been renamed or deleted falls back to that kind's default. See [Presets](@/settings.md#presets).

## Connection presets {#connection-presets}

A connection preset is a named route to a model: the provider and protocol, then only the fields that provider uses, such as address and port, base URL, account, model, extra request fields, OpenRouter's model providers, quantizations and fallback flag, and the context size with its auto-update flag. New presets start as KoboldCPP over text completions. Changing the provider clears the account unless you choose one. Every field is explained in [Connections](@/connections.md#presets).

## Sampler presets {#sampler-presets}

Two tabs, because chat completions and text completions take different samplers. Each preset holds a full set of values for its protocol, shown in groups with their limits. Nothing ships here; Ashyo's built-in defaults apply until you save a preset from Settings or make one. See [Samplers](@/samplers.md#presets).

## System prompts {#system-prompts}

A system prompt has a name and its text, edited in the full-screen editor. It opens the prompt and can use [macros](@/macros.md) such as {{narrator}} and {{player}}. A chat picks one on the Prompt tab of Settings and can override its text per chat. See [System prompt](@/prompt.md#system-prompt).

## Context templates {#context-templates}

A context template decides how the prompt is joined and tidied, and how replies are cleaned up afterward. What each field does is in [Context template](@/prompt.md#context-template); this is the list.

| Field | Default |
|---|---|
| **Squash system messages** | on |
| **Prompt post-processing** | None |
| **Chat start** | empty |
| **Chat start as a stop string** | off |
| **Names as stop strings** | on |
| **Strip the Narrator's name from replies** | on |
| **End replies where the player speaks** | on |
| **Normalize whitespace** | off |
| **Trim spaces** | on |
| **Trim incomplete sentences** | off |

## Instruct templates {#instruct-templates}

An instruct template wraps each turn in the tokens a text-completions model was trained on. Pick the one matching your model's family, or make your own. Meanings are in [Instruct template](@/prompt.md#instruct-template).

| Field | Default |
|---|---|
| **Sequences as stop strings** | on |
| **Wrap sequences in newlines** | off |
| **Include names** | off |
| **System uses the same format as the player** | off |
| **Player prefix**, **Player suffix**, **Player filler message** | empty |
| **Narrator prefix**, **Narrator suffix**, **Narrator prefix for turn end** | empty |
| **System prefix**, **System suffix** | empty |
| **Story string prefix**, **Story string suffix** | empty |
| **Stop sequence** | empty; a text, or a list |
| **Reasoning prefix**, **Reasoning suffix** | empty |
| **Emit empty reasoning at turn end** | off |

## Lore books {#lore-books}

A lore book has a name and a list of entries. On the Lore books tab the entries list as checkbox rows, each labeled by its comment (or by its keys when it has no comment), with the checkbox showing whether the entry is enabled, followed by a **New entry** row. While entries are showing, the title changes to "Library — *sort* ↑" or "↓" to show how they are sorted.

<kbd>Enter</kbd>
: Toggle the entry on or off.

<kbd>Tab</kbd>
: The entry's actions: **Edit**, **Duplicate** (a copy right below it), **Move up** and **Move down** (only while sorted in ascending book order), **Move to book** and **Copy to book** (when you have other books; copying confirms with a notice), and **Delete**.

<kbd>Alt+S</kbd>
: Cycle the sort: Book order, Comment, Insertion order. <kbd>Alt+&lt;</kbd> and <kbd>Alt+></kbd> set the direction. The same choice lives on the Appearance tab of Settings.

Typing
: Filter the entries by comment, keys, secondary keys and content. Move up and Move down are hidden while a filter is active. Switching to another book clears the filter.

Opening an entry shows its fields under the heading "Entry N"; <kbd>Esc</kbd> returns to the list with the cursor on that entry. What every field means, from keys and secondary keys to position, sticky and group weight, is in [Lore books](@/lore.md#entries).
