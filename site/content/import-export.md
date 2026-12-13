+++
title = "Import and export"
description = "Ashyo moves two kinds of things through files: the items in your Library, as Ashyo item files, and your chats, as transcripts. Chats export as Markdown or ShareGPT, and ShareGPT transcripts import as new chats. This page covers every file that goes in or out, what survives the trip and what doesn't, and the file dialog you pick them with."
weight = 15

[extra]
group = "Reference"
+++

## Where to find it {#where-to-find-it}

- **Library items** come in and go out through the **Import** and **Export** actions on each tab of the [Library](@/library.md#actions). Import reads Ashyo item files and Export writes them.
- **Chats** export from the [chat picker](@/chats.md#picker): press <kbd>Tab</kbd> on a chat and choose **Export…**. Transcripts from other apps import with <kbd>Alt+I</kbd> in the same picker.

Both go through the same [file dialog](#file-dialog). A transcript import ends with a notice in the chat picker's [footer](@/screen.md#boxes) counting what came in, while an imported item simply appears in the Library. Imported names that are already taken get " (2)", " (3)" and so on.

## How Ashyo recognizes a file {#how-files-are-recognized}

You never tell the Library what kind of item you are importing; the file says so itself. A JSON file with a "kind" field is an Ashyo item file, and its kind decides the tab the item lands on. Any other file, a character card or another app's lore book or preset included, is refused with "Not a valid item file."

## Ashyo item files {#ashyo-items}

**Export** on a Library tab writes the chosen item as a JSON file: every field, the kind of item, and a version number. A connection preset exports without its account and without fields its provider does not use, so a file you share never carries a credential. The dialog proposes the item's name with a `.json` extension; when the file is written you see "Exported to &lt;path>.".

**Import** reads these files back on any Library tab. The item lands on its own tab, which is shown with the new item selected. An import needs a non-blank name and refuses an unknown kind or version. A connection preset needs its name, provider and protocol, may hold only its provider's fields, and never carries an account; you pick one after importing. A lore book's entries keep their ids, and an entry without one gets the next id past the book's highest.

There is one file kind per Library tab: connection preset, Chat Completions sampler preset, Text Completions sampler preset, system prompt, context template, instruct template and lore book. A persona or character file exported by an older Ashyo is refused as an unknown kind.

## Exporting a chat {#export-transcripts}

From the chat picker, press <kbd>Tab</kbd> on a chat and choose **Export…**. A box asks "Export as" with two formats, then the [file dialog](#file-dialog) asks where to put it; <kbd>Esc</kbd> steps back one stage. Each turn's showing message is exported, and hidden messages are left out. Export is not offered while a chat is still loading, and it is refused while a chat is generating. If the chat was just closed, the export waits for its pending save so it writes what you see.

| Format | File | What it carries |
|---|---|---|
| **Markdown** | `.md` | The chat's title as a heading, then each message as a "### Name" heading and its text. Text only. |
| **ShareGPT** | `.json` | A "conversations" list of human, gpt and system entries with the text. Only the message each turn shows, no names. |

<div class="callout">
<span class="label">Tip</span>

Markdown is for reading or sharing; ShareGPT is for datasets and tools that expect that shape, and Ashyo imports it back as a new chat. Neither carries reasoning or the other messages of a turn.

</div>

## Importing a chat {#import-transcripts}

Press <kbd>Alt+I</kbd> in the chat picker and pick a ShareGPT file. Ashyo works out its shape itself: one conversation object, an array of conversations, or a JSONL file with one conversation per line. One file can hold several conversations; each becomes its own chat, numbered "Name 1", "Name 2" and so on. Anything else is refused as "Not a transcript Ashyo can read."

The roles human and user become your messages, gpt, assistant and model become replies, and system stays system; unknown roles are skipped. The messages are named after the Player's and Narrator's names that new chats start with.

Imported chats use your default settings, have a turn for each message, and get the usual formatting applied. The new chats are queued for saving right away, and the first one is highlighted in the picker, with a notice like "Imported 240 messages." Import is refused while a chat is generating.

## The file dialog {#file-dialog}

Every import and export goes through the same box, titled **Import** or **Export**. It lists folders always and files only of the kinds that make sense: `.json` for a Library import or export, `.jsonl` and `.json` for a transcript import, and the chosen format's extension for a transcript export. Long paths are shortened from the left at a `/` to fit. The dialog remembers the folder you were last in and whether hidden files were shown, and falls back to your home folder when it can't read that memory.

<kbd>↑</kbd> / <kbd>↓</kbd>, <kbd>Home</kbd> / <kbd>End</kbd>, <kbd>PageUp</kbd> / <kbd>PageDown</kbd>
: Move through the list. The mouse wheel scrolls, and a click moves the cursor to the row under the pointer.

<kbd>Enter</kbd> or <kbd>→</kbd>
: Enter the folder under the cursor. <kbd>Enter</kbd> on "../" goes up.

<kbd>←</kbd> or <kbd>Backspace</kbd>
: Go to the parent folder, with the cursor left on the folder you just came out of.

<kbd>Alt+H</kbd>
: Show or hide hidden files. Remembered for next time.

<kbd>Enter</kbd> on a file
: Imports it. In an export, it asks for a name prefilled with that file's name, so you can overwrite or vary it.

<kbd>Ctrl+S</kbd>
: In an export, save into the current folder: asks for a name prefilled with the item's or chat's name plus the right extension. Any `/` in that name becomes `_`.

<kbd>Esc</kbd>
: Back.

The footer spells the keys out: "enter: open or pick, backspace: parent, alt+h: hidden files, esc: back" when importing, and "enter: open or name, ctrl+s: save here, backspace: parent, alt+h: hidden files, esc: back" when exporting.

A file name must not be blank, must not contain `/`, and cannot be "." or "..". Saving over an existing file asks "Replace &lt;name>?" with **Keep** and **Replace**. If something goes wrong you see "Cannot write &lt;path>: …" or "Cannot open &lt;dir>: …" in red inside the dialog, and an import that is refused shows its reason in red inside the dialog too. Listing, reading and writing happen in the background with a loading placeholder, and keys are ignored while a file is being written.
