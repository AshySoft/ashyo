+++
title = "Composer and commands"
description = "The composer is the line (or lines) you type into, a shaded band sitting right on the status bar near the bottom of the screen. It is a small text editor with undo, selection and word movement, it remembers what you have sent in each chat, and it is where you type slash commands such as `/new` or `/rename`. This page covers typing, sending, history and every command."
weight = 3

[extra]
group = "Chatting"
+++

## Typing and editing {#editing}

The composer is a band of the scheme's [shadow color](@/screen.md#themes) with a blank row above it. The band reaches one column past the transcript's text on each side, so your text starts in the same column as the transcript's and wraps at the same width, and the cursor at the end of a full row sits in the band's right-hand column. On a wide window it lines up with the centered [page](@/screen.md#reading-format), and on a narrow one it sits two columns in from each edge of the window. The band has a shaded row above your text and another below it.

Typing inserts at the cursor, and replaces the selection if there is one. While the composer has focus, the cursor is a steady underline in the text's color under the character after it, or under the blank column past the end of a row. Every text field in Ashyo draws its cursor the same way. The composer grows a row at a time as you write, up to 12 rows of text or a quarter of the window's rows, whichever is fewer, then scrolls to keep the cursor row in view.

| Key | Does |
|---|---|
| <kbd>Shift+Enter</kbd>, <kbd>Alt+Enter</kbd> or <kbd>Ctrl+J</kbd> | Insert a newline. Plain <kbd>Enter</kbd> sends. <kbd>Alt+Enter</kbd> is what a terminal set up by Claude Code sends for <kbd>Shift+Enter</kbd>, an Escape before the Return, and it passes through tmux. <kbd>Ctrl+J</kbd> is for a terminal that cannot report <kbd>Shift+Enter</kbd> at all. |
| <kbd>Backspace</kbd> | Delete the character before the cursor. |
| <kbd>Alt+Backspace</kbd> | Delete the word before the cursor, back to the space before it, so a path such as `/lore/books` goes whole. |
| <kbd>Delete</kbd> | Delete the character after the cursor. |
| <kbd>Ctrl+Delete</kbd> or <kbd>Alt+Delete</kbd> | Delete the word after the cursor. |
| <kbd>←</kbd> / <kbd>→</kbd> | Move by one character. |
| <kbd>Ctrl+←</kbd> / <kbd>Ctrl+→</kbd> or <kbd>Alt+←</kbd> / <kbd>Alt+→</kbd> | Move by one word. |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move by one wrapped row, keeping the column. On the first or last row they go to the start or end of the text. On an empty composer they recall [history](#history) instead. |
| <kbd>Home</kbd> / <kbd>End</kbd> | Go to the start or end of the row the cursor is on, as it wraps on screen. On a row broken inside a word too long for it, such as a long web address, <kbd>End</kbd> puts the cursor after the row's last character, in the band's right-hand column, and the cursor stays on that row. |
| <kbd>Shift</kbd> with any movement key | Extend the selection, which is drawn as a tinted background. |
| <kbd>Ctrl+A</kbd> | Select everything. |
| <kbd>Ctrl+C</kbd> | Copy the selection. |
| <kbd>Ctrl+X</kbd> | Cut the selection. |
| <kbd>Ctrl+V</kbd> | Paste from the system clipboard. See [Copy and paste](@/screen.md#clipboard) for what this needs. |
| <kbd>Ctrl+Z</kbd> | Undo. |
| <kbd>Ctrl+R</kbd> | Redo. |

Edits of the same kind merge into one step, so typing a word undoes as a word, and the space after a word joins that word's step; moving the cursor or selecting ends the merge, so typing over a selection is a step of its own. Each open chat has its own composer and undo history, which stay with the chat when you switch away. Sending or running a command empties the composer and its undo history. With no chat shown there is no composer.

A click places the cursor and a drag selects. The mouse wheel scrolls the composer and drags the cursor along. After you type a slash command and a space, a muted hint shows the argument the command expects, right after the cursor. A field that holds a secret, such as an API key, draws every character as a `•`.

What you have typed is saved with the chat after a second's pause, so a half-written message survives leaving the chat or quitting; see [Drafts](@/chats.md#drafts).

## Sending {#sending}

Press <kbd>Enter</kbd> to send. The composer empties, the completion dock closes, and your message appears in the transcript with the reply streaming in under it. While a reply is generating, <kbd>Enter</kbd> does nothing and your text stays put. While a long chat is still loading, sending is refused with "The chat is still loading."

- <kbd>Enter</kbd> on an **empty** composer asks for a reply without adding a message of your own. This is how you get the model to speak again, or to go first.
- <kbd>←</kbd> and <kbd>→</kbd> on an empty composer, while nothing is generating, swipe the last reply; <kbd>→</kbd> past the turn's last message generates a new message for the turn. See [Swiping](@/swipes.md#swipes).
- While a [fork](@/chats.md#forking) of the chat is opening, <kbd>Enter</kbd> is refused with "the fork is still opening" and your text stays in the composer.
- <kbd>Ctrl+Q</kbd> while a reply is generating stops it. The text that arrived so far is kept; see [Streaming](@/transcript.md#streaming).

Refusals, such as a mistyped command, an unknown command or a message number out of range, show in red on the [notice line](@/screen.md#notice-line) just above the composer, where every failure and notice lands while no [box](@/screen.md#boxes) is open. The report stays until you press any key or paste, until a newer report replaces it, or until another chat is shown, and the key that clears it still does its own job. A message or command that is refused or fails keeps its text in the composer, so you can correct it and press <kbd>Enter</kbd> again.

<div class="callout">
<span class="label">Tip</span>

Sending plain text is one of two ways to generate. The other is swiping. What each one sends to the model is described in [Prompt building](@/prompt.md#generation).

</div>

## Input history {#history}

Each chat remembers what you send while it is shown: every message that goes out to the model and every command that runs. It keeps them in its chat file across sessions (see [Files and logs](@/files.md#history)). A message or command that is refused or fails is not remembered, and neither is a message typed while a reply is generating or one you cancel in the [prompt inspector](@/context.md#inspector). `/close` and `/quit` are never remembered, since they close the chat. Switching chats switches histories. Blank input is skipped, a repeat moves to the front, and each chat holds its most recent 1,000 entries.

With an empty composer, <kbd>↑</kbd> brings back the chat's previous entry and <kbd>↓</kbd> the next; <kbd>↓</kbd> past the newest empties the composer again. While a recalled entry is shown you can keep stepping, and the moment you edit it the arrows go back to moving the cursor.

To put a message aside without sending it, press <kbd>Esc</kbd> twice within 300 ms while the composer has focus. The text goes into the chat's input history as if you had sent it and the composer empties, as one undo step, so <kbd>Ctrl+Z</kbd> brings it straight back and <kbd>↑</kbd> recalls it later. A single <kbd>Esc</kbd> does nothing here, any other key or a paste between the two presses cancels the pair, and while the completion dock is open <kbd>Esc</kbd> closes the dock and does not count as a press.

## Command completion {#completion}

Type `/` as the first character and the **completion dock** opens right above the composer, in the composer's shadow color, with every command in alphabetical order, each with a one-line description and, where the dock is wide enough, a muted hint on the right. Command names line up with your text. Keep typing and the list narrows to the commands that match. The first match is the top row and starts highlighted, so <kbd>↓</kbd> moves toward the composer. The highlighted row is filled with the accent color from one edge of the shadow to the other.

<kbd>↑</kbd> / <kbd>↓</kbd>
: Move the highlight.

<kbd>PageUp</kbd> / <kbd>PageDown</kbd>
: Scroll the list.

<kbd>Tab</kbd>
: Accept the highlighted command, adding a space after it when it takes an argument.

<kbd>Enter</kbd>
: Accept and run it at once.

<kbd>Esc</kbd>
: Close the dock and keep what you typed.

The dock is rebuilt after every edit and closes when your text runs to more than one line or a space follows the command name. It opens over the bottom of the transcript and leaves the composer where it is, so none of the transcript's text moves; see [Layout](@/screen.md#layout).

## Model dialog {#model-dock}

Press <kbd>Alt+M</kbd> in the composer, run `/model`, or click the model's name on the [status bar](@/screen.md#status-bar) to switch models without leaving the chat. A [box](@/screen.md#boxes) titled **Models** opens, the same size as the [chat picker](@/chats.md#picker), and reads "Loading models…" while it asks the chat's connection for its list. Then it shows one row per model, opening with the model the chat uses now highlighted and marked with a `•`. Each row holds the model's name on the left and its context size as "N context" at the right edge.

With [OpenRouter](@/connections.md#openrouter), a price sits left of the context: the cost in dollars per million input tokens and per million output tokens, such as "$3/$15 per M", or "free" for a model that costs nothing. A router, which picks a model for each request, shows no price. When the box is too narrow for both, the context gives way and the price takes the right edge.

Type to search, even while the list is still loading. A search line appears at the top of the box and the list narrows to the models whose name or id holds your text, in any case. "No matches for "x"." or "No models." tell you when nothing fits. The dialog lists every model the server sends and only those. To use a model an OpenAI-compatible server does not list, type its id on the **Model** row in Settings, as [Choosing a model](@/connections.md#model) describes.

<kbd>↑</kbd> / <kbd>↓</kbd>
: Move the highlight. A click on a model moves it there too.

<kbd>PageUp</kbd> / <kbd>PageDown</kbd>
: Scroll the list. The mouse wheel scrolls it too.

<kbd>Enter</kbd>
: Set the highlighted model for this chat and close the dialog.

<kbd>Esc</kbd>
: Clear the search, or close the dialog when the search is empty, leaving the model as it was.

If the list cannot be fetched, the dialog closes and the failure is reported on the [notice line](@/screen.md#notice-line).

## Slash commands {#commands}

A command is a line starting with `/`. Commands that act on a chat need one open. A command that is waiting for the chat to become free, such as `/delete` during a generation, keeps its text in the composer until it can run. Angle brackets mark an argument; square brackets mark an optional one.

| Command | What it does |
|---|---|
| `/model` | Opens the [model dialog](#model-dock), the same as <kbd>Alt+M</kbd> in the composer. |
| `/rename <title>` | Renames the chat. See [Naming chats](@/chats.md#naming). |
| `/new` | Starts a new chat with your default settings and shows it, leaving the current one open in the background, the same as <kbd>Alt+N</kbd> in the composer. A current chat that is itself new, with nothing sent in it yet, is discarded instead. See [Open chats](@/chats.md#open-chats). |
| `/fork [<n>]` | Copies this chat into a new one and shows it, or with a number copies it only through that message. An argument other than the number of one of the chat's messages is refused with "usage: /fork \[&lt;n>\]", and a new chat with no messages yet cannot be forked. See [Forking a chat](@/chats.md#forking). Waits while busy. |
| `/chat` | Opens the chat picker, the same as <kbd>Alt+C</kbd>. |
| `/close` | Closes this chat and shows the next open one, or the picker, the same as <kbd>Alt+W</kbd>. Refused while a reply is streaming. |
| `/copy [<n,n-m>]` | Copies the last message, or messages by [number](#message-numbers). See [Copying from the transcript](@/transcript.md#copying). Waits while the chat is loading. |
| `/delete <n,n-m>` | Deletes messages by [number](#message-numbers). Waits while the chat is busy. |
| `/move <n,n-m> <position>` | Moves messages by number so the first lands at the position and the rest follow it in their order. A position that would carry the last of them past the end of the chat is refused with "usage: /move &lt;n,n-m> &lt;position>". See [Moving messages](@/transcript.md#moving). Waits while busy. |
| `/hide <n,n-m>` | Hides messages by number. A hidden message stays in the transcript, labeled "hidden" and keeping its number, but is left out of the prompt. Waits while busy. |
| `/unhide <n,n-m>` | Unhides messages by number, putting them back in the prompt. Waits while busy. |
| `/send [from=player\|narrator\|system] <text>` | Adds a message without asking for a reply: from you as the Player by default or with `from=player`, from the Narrator with `from=narrator`, or a system message with `from=system`. `from=` counts only as the first word after `/send`, and a space or a new line may follow it. The value must be one of the three exactly, in lowercase; anything else, a bare `from=` included, is refused with "usage: /send \[from=player\|narrator\|system\] &lt;text>" and adds nothing. To send text that itself starts with `from=`, write `/send from=player from=…`. A message added with `from=narrator` cannot be [swiped](@/swipes.md#swipes). Waits while busy. |
| `/inspect` | Turns the [prompt inspector](@/context.md#inspector) on or off for this chat. In the completion dock its description reads "Inspector: on" or "Inspector: off" to show the current state. |
| `/settings` | Opens [Settings](@/settings.md), the same as <kbd>Ctrl+S</kbd>. |
| `/library` | Opens the [Library](@/library.md), the same as <kbd>Alt+L</kbd>. |
| `/log` | Opens the [log viewer](@/files.md#log-viewer), the same as <kbd>Ctrl+L</kbd>. |
| `/quit` | Asks first, then saves every chat and exits, the same as <kbd>Ctrl+Q</kbd> when the shown chat has no reply generating. See [the quit question](@/screen.md#notice-line). |

A command that takes no argument refuses one, a command that takes text refuses an empty one, and anything else starting with `/` is refused as unknown.

## Message numbers {#message-numbers}

With **Show message indices** on (the default), every message header shows its number after the speaker's name, counting the chat's messages from 1. `/copy`, `/delete`, `/hide`, `/unhide` and `/move` take these numbers, and `/fork` takes a single one. A list may hold single numbers and ranges separated by commas, and a range may run backwards, so `3,7-9,12-10` means messages 3, 7, 8, 9, 10, 11 and 12. Duplicates are merged. A number in a list past the end is refused with "no message #N; the chat has K messages". While a long chat is still loading, the numbers already account for the messages not loaded yet.

## Focus and global keys {#focus}

Your keys go to the composer, apart from three times. While you [edit a message](@/transcript.md#inline-editing) in place, they go to the edit, until <kbd>Enter</kbd> or <kbd>Esc</kbd> ends it, or a click outside the message or a switch to another chat cancels it. While you [search the transcript](@/transcript.md#search), they go to the search until <kbd>Esc</kbd> ends it. While a [delete question](@/transcript.md#deleting) is open, they go to it until you answer it. A click in the transcript, or a drag that copies from it, leaves your keys where they were, apart from ending an edit. Opening an edit, a delete question or a search closes the completion dock. A few keys work the same wherever your keys go:

<kbd>Ctrl+Q</kbd>
: Stops the shown chat's reply while one is generating. When the shown chat has no reply generating, it quits as `/quit` does, so pressing it twice during a reply stops the reply and then asks whether to quit. It works anywhere in Ashyo: the composer, a message you are editing, the transcript search and every box and popup. Only the quit question itself ignores it. With a box open, the question shows on the last row of the box's footer.

<kbd>Alt+V</kbd>
: Flips **Verbose mode**, which unfolds or folds every reply's [reasoning](@/transcript.md#reasoning), and saves it. It works from the composer, a message you are editing, the transcript search and a delete question, and does nothing while a box or the quit question is open.

<kbd>Esc</kbd>
: Pressed twice within 300 ms in the composer, it puts the text aside in the [input history](#history). It leaves a selection in the composer alone, which clears when you move the cursor or type. In a message you are editing it cancels the edit, and in the transcript search it ends the search.

<kbd>Ctrl+F</kbd>
: Opens the [transcript search](@/transcript.md#search) from the composer, so <kbd>n</kbd> and <kbd>N</kbd> step through the matches once it runs, until <kbd>Esc</kbd> ends it. It does nothing while you edit a message in place.

<kbd>Alt+C</kbd>
: Opens the [chat picker](@/chats.md#picker).

<kbd>Ctrl+S</kbd>
: Opens [Settings](@/settings.md), as `/settings` does.

<kbd>Alt+L</kbd>
: Opens the [Library](@/library.md), as `/library` does.

<kbd>Ctrl+L</kbd>
: Opens the [log viewer](@/files.md#log-viewer), as `/log` does.

<kbd>Alt+M</kbd>
: Opens the [model dialog](#model-dock) from the composer, leaving what you have typed in place.

<kbd>Alt+N</kbd>
: Starts a [new chat](@/chats.md#open-chats) from the composer, as `/new` does. What you have typed stays with the chat you were in, unless that chat is new with nothing sent in it yet, in which case the chat and your text are discarded.

<kbd>Alt+W</kbd>
: Closes the shown chat, as `/close` does, and shows the next open one or the [chat picker](@/chats.md#picker).

<kbd>PageUp</kbd> / <kbd>PageDown</kbd>
: Scroll the transcript by a screen. They never scroll the composer, which scrolls only to keep the cursor's row in view.

<kbd>Ctrl+Home</kbd> / <kbd>Ctrl+End</kbd>
: From the composer, jump the transcript to its top or bottom.

While Ashyo saves chats on the way out, or the window is too small, every key is ignored. Keybindings cannot be changed, and the [Keyboard reference](@/keys.md) lists them all.
