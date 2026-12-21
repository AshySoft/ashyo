+++
title = "Keyboard reference"
description = "Every key Ashyo understands, grouped by where you are when you press it. Keybindings are fixed, so this is the page to keep open while you learn. The mouse wheel scrolls whatever is under the pointer, so while a box is open it scrolls the box only with the pointer over it."
weight = 7

[extra]
group = "Chatting"
+++

## Anywhere in the chat screen {#global}

These work whether the composer or the transcript has focus, as long as no box is open. Explained in [Focus and global keys](@/composer.md#focus).

| Key | Does |
|---|---|
| <kbd>Ctrl+↑</kbd> / <kbd>Ctrl+↓</kbd> | Move focus to the transcript or the composer. |
| <kbd>Ctrl+Q</kbd> | Stop the shown chat's reply, or quit as `/quit` does when it has none generating. Unlike the other keys here, it also works from the transcript search and inside any box or popup. |
| <kbd>Alt+V</kbd> | Flip [Verbose mode](@/transcript.md#reasoning) and save it, also from the transcript search or a delete question. |
| <kbd>Alt+C</kbd> | Open the chat picker. |
| <kbd>Ctrl+S</kbd> | Open [Settings](@/settings.md). |
| <kbd>Alt+L</kbd> | Open the [Library](@/library.md). |
| <kbd>Ctrl+L</kbd> | Open the [log viewer](@/files.md#log-viewer). |
| <kbd>Alt+M</kbd> | Open the model dialog, from the composer only. |
| <kbd>Alt+N</kbd> | Start a new chat, from the composer only. |
| <kbd>Alt+W</kbd> | Close the shown chat, as `/close` does. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Scroll the transcript by a screen, or extend a transcript range by a screen. They never scroll the composer. |
| <kbd>Ctrl+Home</kbd> / <kbd>Ctrl+End</kbd> | From the composer, jump the transcript to its top or bottom. |
| <kbd>Ctrl+V</kbd> | Paste from the system clipboard into the composer. |
| <kbd>y</kbd>, <kbd>n</kbd>, <kbd>Esc</kbd> | Answer the quit question: quit, or keep working. |

## Composer {#composer}

Explained in [Composer and commands](@/composer.md).

| Key | Does |
|---|---|
| <kbd>Enter</kbd> | Send; on an empty composer, ask for a reply without a message. |
| <kbd>Shift+Enter</kbd>, <kbd>Alt+Enter</kbd>, <kbd>Ctrl+J</kbd> | Insert a newline. |
| <kbd>←</kbd> / <kbd>→</kbd> | Move by a character; on an empty, idle chat, swipe the last reply. |
| <kbd>Ctrl+←</kbd> / <kbd>Ctrl+→</kbd>, <kbd>Alt+←</kbd> / <kbd>Alt+→</kbd> | Move by a word. |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move by a wrapped row; on an empty composer, recall older or newer input. |
| <kbd>Home</kbd> / <kbd>End</kbd> | Start or end of the wrapped row. |
| <kbd>Shift</kbd> + movement | Extend the selection. |
| <kbd>Ctrl+A</kbd> | Select all. |
| <kbd>Backspace</kbd> | Delete the previous character. |
| <kbd>Alt+Backspace</kbd> | Delete the previous word, back to the space before it. |
| <kbd>Delete</kbd> | Delete the next character. |
| <kbd>Ctrl+Delete</kbd>, <kbd>Alt+Delete</kbd> | Delete the next word. |
| <kbd>Ctrl+C</kbd> | Copy the selection. |
| <kbd>Ctrl+X</kbd> | Cut the selection. |
| <kbd>Ctrl+Z</kbd> | Undo. |
| <kbd>Ctrl+R</kbd> | Redo. |
| <kbd>Esc</kbd> twice | Within 300 ms, put the text aside in the input history and empty the composer. |

### Completion dock {#docks}

| Key | Does |
|---|---|
| <kbd>/</kbd> as the first character | Open the completion dock. |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move the highlight. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Scroll the list. |
| <kbd>Tab</kbd> | Accept the highlighted command, adding a space when it takes an argument. |
| <kbd>Enter</kbd> | Accept and run the highlighted command. |
| <kbd>Esc</kbd> | Close the dock. |

### Model dialog {#model-dialog}

Opened with <kbd>Alt+M</kbd>, `/model` or a click on the model's name in the status bar. Explained in [Model dialog](@/composer.md#model-dock).

| Key | Does |
|---|---|
| printable characters | Search the models by name or id. |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move the highlight. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Scroll the list. |
| <kbd>Enter</kbd> | Set the highlighted model and close the dialog. |
| <kbd>Esc</kbd> | Clear the search first, then close the dialog. |

## Transcript {#transcript}

With the transcript focused. Explained in [Marking messages](@/transcript.md#mark).

| Key | Does |
|---|---|
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move the mark from message to message, or extend a range. |
| <kbd>Shift+↑</kbd> / <kbd>Shift+↓</kbd> | Select a range from the mark. |
| <kbd>Home</kbd> / <kbd>End</kbd> | Scroll to either end, or extend a range to it. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Scroll by a screen, or extend a range by a screen. |
| <kbd>t</kbd> | Show or hide the marked reply's timing lines. |
| <kbd>e</kbd> | Edit the marked message in place. |
| <kbd>i</kbd> | Open the marked reply's prompt itemization. |
| <kbd>Ctrl+C</kbd>, <kbd>Ctrl+Shift+C</kbd> | Copy the marked message or range. |
| <kbd>Delete</kbd> | Ask to delete the marked message or range. |
| <kbd>-</kbd> / <kbd>+</kbd> | Move the marked message or range up or down one place. |
| <kbd>h</kbd> | Hide or unhide the marked message or range. |
| <kbd>←</kbd> / <kbd>→</kbd> | Swipe the last reply while idle, when it alone is marked. |
| <kbd>/</kbd> | Open the search. |
| <kbd>n</kbd> / <kbd>N</kbd> | Next or previous search match. |
| <kbd>c</kbd> | Jump to the context marker, where the last prompt's history began. |
| <kbd>Esc</kbd> | Clear the range; the mark stays. |
| mouse drag, release | Select text and copy it on release. |

### Popups {#popups}

| Key | Does |
|---|---|
| <kbd>Tab</kbd>, <kbd>↓</kbd> | Next item, wrapping. |
| <kbd>↑</kbd> | Previous item, wrapping. |
| <kbd>Enter</kbd> | Choose the item, or submit a one-line field. |
| <kbd>Esc</kbd> | Back out; from a confirmation chosen in a menu, back to the menu on the same item. |
| <kbd>Ctrl+Z</kbd> or <kbd>Ctrl+R</kbd> | Undo and redo in a one-line field. |

### Editing a message in place {#inline-editing}

| Key | Does |
|---|---|
| <kbd>Enter</kbd> | Save the edit. |
| <kbd>Esc</kbd> | Cancel the edit. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Scroll the transcript around the edit. |
| everything else | As in the composer, undo and the clipboard included: <kbd>Ctrl+C</kbd> and <kbd>Ctrl+X</kbd> copy and cut the selection, and a paste goes into the edit. |

## Search and filter fields {#search}

The transcript search and the filter line that appears over a list when you type. Explained in [Searching the transcript](@/transcript.md#search).

| Key | Does |
|---|---|
| printable characters | Type into the field; in a list, start filtering. |
| <kbd>Enter</kbd> | Run the search. |
| <kbd>Esc</kbd> | Cancel the search, or clear the filter. |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>PageUp</kbd> <kbd>PageDown</kbd> | Always go to the list behind a filter, not the field. |

Filter fields have no undo, so <kbd>Ctrl+Z</kbd> and <kbd>Ctrl+R</kbd> do nothing in them. Your terminal's own paste works in all of them.

## Boxes in general {#boxes}

Explained in [Boxes](@/screen.md#boxes). Each box adds its own keys below.

| Key | Does |
|---|---|
| <kbd>Esc</kbd> | Step back: close an open entry, clear a filter or search, then close the box. |
| <kbd>Tab</kbd> / <kbd>Shift+Tab</kbd>, <kbd>→</kbd> / <kbd>←</kbd> | Next or previous tab in a box with a tab strip (itemization, log viewer), wrapping and skipping unavailable tabs. |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>PageUp</kbd> <kbd>PageDown</kbd> <kbd>Home</kbd> <kbd>End</kbd> | Scroll a read-only pane or move in a list. |
| <kbd>Ctrl+A</kbd> | Select all in a read-only text pane. |
| <kbd>Ctrl+C</kbd>, <kbd>Ctrl+Shift+C</kbd> | Copy the selection in a text pane and clear it. |
| mouse wheel | Over the box, scrolls it. Outside it, does nothing. |
| mouse click | On a list's row, highlight it without acting on it. In a field or search line you can type in, place the cursor, and a drag from there selects. On a heading, or elsewhere while an inline field or a popup is open, does nothing. Outside the box, closes it, unless the box cannot close or holds unsaved text or a file being written; see [Boxes](@/screen.md#boxes). |
| mouse drag | Select text in a read-only pane. |

## Lists and choice lists {#lists}

Choice lists open from a Settings or Library row; the color scheme list previews as you move. Explained in [Using the board](@/settings.md#board).

| Key | Does |
|---|---|
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move the cursor, skipping rows that cannot be chosen. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Page the list. |
| mouse click | Move the cursor to the row clicked. |
| <kbd>Enter</kbd> | Choose, toggle a checkbox row, or add from an "add" row. |
| printable characters | Filter a model or lore book list by label or description. |
| <kbd>Esc</kbd> | Clear the filter first, then cancel. |

## Chat picker {#picker}

Explained in [The chat picker](@/chats.md#picker).

| Key | Does |
|---|---|
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move the cursor, skipping the rule between open and saved chats. |
| <kbd>Enter</kbd> | Open the highlighted chat. |
| <kbd>Tab</kbd> | Actions for a saved chat: Details, Rename, Export…, Delete. |
| <kbd>Alt+N</kbd> | Start a new chat and close the picker. |
| <kbd>Alt+I</kbd> | Import a transcript. |
| <kbd>Ctrl+S</kbd> | Open Settings over the picker; <kbd>Esc</kbd> there comes back to it. |
| <kbd>Alt+L</kbd> | Open the Library over the picker; <kbd>Esc</kbd> there comes back to it. |
| <kbd>Ctrl+L</kbd> | Open the log viewer over the picker; <kbd>Esc</kbd> there comes back to it. |
| <kbd>Alt+S</kbd> | Cycle the sort key (Name, Created, Modified, Turns, Duration, Size). |
| <kbd>Alt+&lt;</kbd> / <kbd>Alt+></kbd> | Sort ascending or descending. |
| <kbd>Esc</kbd> | Close the picker while a chat is shown. In Details, go back. |

## Settings and Library {#board}

Both share one layout: a list of categories on the left and rows on the right. Explained in [Using the board](@/settings.md#board).

| Key | Does |
|---|---|
| <kbd>←</kbd> / <kbd>→</kbd> | Switch between the category pane and the rows. |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move in the current pane, skipping headings and categories that do not apply. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Page the rows. |
| mouse click | Highlight the category or row clicked and move to its pane. |
| <kbd>Enter</kbd> | Change the row: flip a checkbox, open a choice list, open a text editor, edit a value in place, or run an action row. |
| <kbd>Tab</kbd> | Open the row's actions (Save, Save as, Rename, Delete, Reset and so on). |
| <kbd>Alt+S</kbd> | Cycle the sort key of a sortable list such as lore entries. |
| <kbd>Alt+&lt;</kbd> / <kbd>Alt+></kbd> | Sort ascending or descending. |
| printable characters | Filter rows where a filter is offered, such as lore entries. |
| <kbd>Esc</kbd> | Close an open entry; otherwise clear the filter; otherwise close the board. |

### Editing a value in place {#fields}

| Key | Does |
|---|---|
| <kbd>Enter</kbd> | Save the value after checking it. |
| <kbd>Esc</kbd> | Cancel. |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Step a number by its step size. |
| <kbd>Ctrl+V</kbd> | Paste from the system clipboard; a number takes no paste. |

## Full-screen text editor {#text-editor}

Opens from long text rows such as a system prompt or a lore entry's content. Explained in [Using the board](@/settings.md#board).

| Key | Does |
|---|---|
| <kbd>Enter</kbd> | Insert a newline. |
| <kbd>Ctrl+S</kbd> | Save. |
| <kbd>Esc</kbd> | Close at once if unchanged; otherwise ask Discard and close, Save then close, or Cancel. With text selected, clear the selection first. |
| <kbd>Ctrl+Q</kbd> | Quit; the quit question names unsaved changes. |
| <kbd>Ctrl+Z</kbd> | Undo. |
| <kbd>Ctrl+R</kbd> | Redo. |
| <kbd>Home</kbd> / <kbd>End</kbd> | Start or end of the wrapped row. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Move by a page; with <kbd>Shift</kbd>, select. |
| <kbd>Shift</kbd> + movement | Extend the selection. |
| <kbd>Ctrl+C</kbd> | Copy the selection. |
| <kbd>Ctrl+X</kbd> | Cut the selection. |
| <kbd>Ctrl+V</kbd> | Paste from the system clipboard. |
| mouse click, drag, wheel | Place the cursor, select, scroll. |

## File dialog {#file-dialog}

Explained in [The file dialog](@/import-export.md#file-dialog).

| Key | Does |
|---|---|
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>Home</kbd> <kbd>End</kbd> <kbd>PageUp</kbd> <kbd>PageDown</kbd> | Move the cursor. |
| <kbd>Enter</kbd>, <kbd>→</kbd> | Enter the highlighted folder; <kbd>Enter</kbd> on "../" goes up. |
| <kbd>Enter</kbd> on a file | Import it, or when exporting, ask for a name prefilled with that file's name. |
| <kbd>Ctrl+S</kbd> | When exporting, ask for a name in this folder, prefilled from the item or chat. |
| <kbd>←</kbd>, <kbd>Backspace</kbd> | Go to the parent folder, with the cursor on the folder you left. |
| <kbd>Alt+H</kbd> | Show or hide hidden files. |
| <kbd>Esc</kbd> | Back. |

## Log viewer {#logs}

Explained in [The log viewer](@/files.md#log-viewer).

| Key | Does |
|---|---|
| <kbd>Tab</kbd> / <kbd>Shift+Tab</kbd>, <kbd>→</kbd> / <kbd>←</kbd> | Next or previous level tab, wrapping between Trace and Error. |
| <kbd>↑</kbd> <kbd>↓</kbd> <kbd>PageUp</kbd> <kbd>PageDown</kbd> <kbd>Home</kbd> | Scroll back through the records. |
| <kbd>End</kbd> | Go to the newest record and follow new ones again. |
| <kbd>Ctrl+A</kbd> | Select every record on the tab. |
| mouse drag | Select; <kbd>Ctrl+C</kbd> copies. |
| <kbd>Esc</kbd> | Clear a selection, otherwise close. |

## Prompt inspector and itemization {#inspector}

Explained in [The prompt inspector](@/context.md#inspector) and [Itemization](@/context.md#itemization).

| Key | Does |
|---|---|
| <kbd>Enter</kbd> | Inspector: send the prompt as shown. Itemization's Breakdown tab: expand the selected row. |
| <kbd>Esc</kbd> | Inspector: cancel the send. Itemization: close. |
| <kbd>Tab</kbd> / <kbd>Shift+Tab</kbd>, <kbd>→</kbd> / <kbd>←</kbd> | Itemization: step forward or back through Overview, Breakdown and Prompt as sent. |
| <kbd>↑</kbd> / <kbd>↓</kbd> | Breakdown: select a row. Elsewhere, scroll. |
| <kbd>Ctrl+A</kbd> | Prompt as sent: select all. |
| mouse drag | Prompt as sent: select; <kbd>Ctrl+C</kbd> copies. |
