+++
title = "Managing chats"
description = "Every conversation in Ashyo is a chat: one file on your disk with its own name, its own settings and its own list of turns. This page is about the housekeeping around them. How to start, open, name, park and close chats, how the chat picker works, and what Ashyo does to keep your chats saved without you having to think about it."
weight = 6

[extra]
group = "Chatting"
+++

## The chat picker {#picker}

The picker is the list of your chats. It opens on its own when Ashyo starts, since the last chat you were in is not reopened automatically, and you can bring it up any time with <kbd>Alt+C</kbd> or `/chat`. Its title reads "Chats — Modified ↓", naming the sort order and direction. The list takes the left half of the box, and the right half shows the [details](#details) of the highlighted chat.

Chats that are already open come first, then a rule, then every other chat on your disk. The cursor skips the rule. Opening the picker rescans the chats folder, so a file you copied in while Ashyo was running shows up.

- **Every chat is listed**, except a new chat you have not sent anything in yet. With no chats at all, the list reads "(no chats)".
- <kbd>Enter</kbd> **opens** the highlighted chat. The picker stays up until the chat is ready, then closes.
- <kbd>Esc</kbd>, or a click outside the picker, **closes** it while a chat is shown. With no chat shown the picker stays up, and a box you open over it, such as Settings, closes back to it.
- <kbd>Alt+N</kbd> **starts a new chat**, as `/new` does, and closes the picker.
- <kbd>Ctrl+S</kbd> **opens Settings**, <kbd>Alt+L</kbd> **opens the Library** and <kbd>Ctrl+L</kbd> **opens the log viewer** over the picker, and <kbd>Esc</kbd> there brings you back to it.
- <kbd>Alt+I</kbd> **imports** a transcript file from another app. See [Importing transcripts](@/import-export.md#import-transcripts).
- <kbd>Tab</kbd> **opens the actions** for a saved chat: **Rename**, **Export…** and **Delete**. A chat that has never been saved, or an empty list, has no actions.
- The mouse wheel scrolls the list, wherever the pointer is in the box, and a click highlights the chat under the pointer. Opening it still takes <kbd>Enter</kbd>. A click on the details does nothing.

While the picker is open over a chat, the composer underneath keeps its height and your draft. With no chat shown there is no composer: the screen under the picker holds only the status bar, and failures and notices show in the picker's footer.

### Details {#details}

The details let you see a chat before opening it. They are the rows **Player**, **Narrator**, **Turns**, **Size**, **Path** (with your home folder shortened to `~`), **Created**, **Modified** and **Duration**, lined up in one column, and under them, after a blank row, the last message, wrapped to fill the rest of the pane, or "No message excerpt." for a chat with no messages. Duration is the total time the model spent generating the messages showing, reasoning included. The details never scroll and never take your keys: in a small window a value too long for its row is cut with "…", and rows past the bottom are not shown. A chat that has never been saved shows no details.

### Deleting {#deleting}

**Delete** asks "Delete &lt;name>?" with **Keep** and **Delete**, defaulting to Keep. Deleting removes the chat's file from disk. If the chat is open and still generating, its reply is stopped first. A chat that is in the middle of being saved shows "Saving…" instead of acting, and the picker refuses to operate on a chat while it is saving or opening ("Chat is still saving.", "Chat is still opening.").

### Sorting {#sorting}

Press <kbd>Alt+S</kbd> to cycle the sort key and <kbd>Alt+&lt;</kbd> or <kbd>Alt+></kbd> to set the direction. The picker remembers both, even after you quit.

| Sort key | Orders by |
|---|---|
| **Name** | The chat's name, ignoring case. |
| **Created** | When the chat was created. |
| **Modified** | When its turns, messages or settings last changed. The default. A chat never modified sorts by its creation time. |
| **Turns** | How many turns it holds. |
| **Duration** | Total generation time of the messages showing. |
| **Size** | The file's size on disk. |

The highlight stays on the same chat when the list refreshes. After an import, the imported chat is highlighted.

## Open and parked chats {#open-chats}

Ashyo keeps more than one chat open at a time. The one you are looking at is the shown chat; the others are parked. A parked chat keeps going: if it was generating a reply when you left, the reply keeps streaming in. Anything that goes wrong in it is only written to the log, and the desktop [reply alert](@/screen.md#alerts) still tells you about a failed reply when **Reply alert** is **Always**, or **When unfocused** while your terminal window does not have focus; a settings problem that is still there when you come back shows on the notice line then. Opening the picker shows the open chats at the top of the list, so switching between them is <kbd>Alt+C</kbd>, a couple of arrow presses and <kbd>Enter</kbd>.

- **Opening.** Choosing a chat from the picker parks the chat you were in and shows "Opening &lt;name>…" under the picker, where the transcript will appear. Once the chat is ready it is shown, the picker closes and the focus is in the composer. Opening happens in the background, so you can pick another chat meanwhile: both open, the last one you picked is shown and the rest are parked. A chat already on its way is not opened twice. Picking a chat that is already open, or pressing <kbd>Alt+N</kbd>, shows that chat at once, and the chats still opening are parked when they are ready. If a chat cannot be opened, the picker's footer says why and the chat you were in comes back under the picker, unless it was a new chat with nothing in it, which was discarded when you picked.
- **Starting a new chat.** `/new`, or <kbd>Alt+N</kbd> in the composer, creates a chat from your [default settings](@/settings.md#how-settings-work), parks the chat you were in and shows the new one. It is refused if the defaults cannot be used as they are. The new chat is saved and listed in the picker only once it holds a message, whether you send one, add one with `/send` or have the model speak first. If you leave it before then, by picking another chat, starting another new one, closing it or quitting, it is discarded along with anything you typed or changed in it, so an <kbd>Alt+N</kbd> pressed by accident leaves nothing behind. If you leave it while the model is writing its first reply and that reply fails or comes back empty, the chat is discarded then.
- **Forking.** `/fork` keeps the original shown until a copy of it is ready, then shows the copy and parks the original. See [Forking a chat](#forking).
- **Closing.** `/close`, or <kbd>Alt+W</kbd>, closes the shown chat and shows the next parked chat, or the picker when there is none. Closing is refused while the chat is streaming a reply.
- **Idle chats close themselves.** A parked chat that has been left alone for the number of hours in **Close idle chats after** (4 by default, on the [General](@/settings.md#general) tab) is closed quietly to free memory. Idle means no visit, no reply and no failure in that time. A chat that is busy is never closed this way. Set the row to 0 to keep every chat open.
- **Switching remembers your place.** Coming back to a parked chat restores its scroll position. A mouse selection and an open delete question do not survive the switch.
- **Failures.** A chat that cannot be opened or loaded is closed with the error.

## Forking a chat {#forking}

Deleting, moving and editing messages change a chat for good. To try something else and still keep the chat as it is, fork it first. `/fork` copies the shown chat into a new chat and shows the copy, and `/fork 12` copies it only through message 12, leaving out everything after it. The original stays open behind the copy, unchanged.

The copy holds the copied messages with all their swipes, the chat's settings with its Player's and Narrator's names, and its [input history](@/composer.md#history). It also takes the [prompt records](@/context.md#records) of the copied replies, so their [itemization](@/context.md#itemization) still opens in the copy and [timed lore](@/lore.md#timed) such as sticky and cooldown carries on from where the original left it. Your unsent [draft](#drafts) stays with the original.

A fork of a chat named Tavern is named **Tavern (fork)**. A fork of an unnamed chat is unnamed too and is listed under its own file name, as [Naming chats](#naming) describes. Rename it with `/rename` like any chat.

The copy is saved right away, even while another chat is streaming a reply, and then opens like any saved chat. Until it is ready the original stays shown, with "Opening Tavern (fork)…" in a muted color on the notice line above the composer, and then the copy takes its place. Until then, anything that could get in its way is refused with "the fork is still opening": pressing <kbd>Enter</kbd> in the composer, editing, deleting, hiding, moving or swiping messages, the prompt itemization, the chat's Settings, the model dialog, picking another chat, starting a new one, and closing or deleting this one. You can still type, scroll, search, select and copy. If it cannot be saved, Ashyo says so with "Could not save Tavern (fork): …" and the original stays shown. Quitting while the copy is being saved waits for it under "Saving Tavern (fork)…", so a fork is never lost, and a failure to save it that Ashyo has not shown you yet is reported on exit like any failed save. While the shown chat is generating, still loading or busy with a delete or a move, `/fork` waits in the composer until it can run. A new chat with no messages yet cannot be forked, and `/fork` there is refused with "The chat has no messages to fork." An argument other than the number of one of the chat's messages is refused with "usage: /fork \[&lt;n>\]".

## Naming chats {#naming}

A new chat has no name. Give it one with `/rename` followed by the title, or from the picker's **Rename** action, which opens a field prefilled with the current name. Runs of whitespace collapse to one space and an empty name is refused. Submitting the name unchanged simply closes the field. Renaming a chat does not count as modifying it, so it keeps its place when the picker sorts by **Modified**.

A chat without a name is listed under its file name, minus the `.db` extension. File names are built from the chat's creation time and the start of its id, like `2026-10-22_14-03-27Z_3f2a1b9c.db`, and never change afterward, so renaming a chat does not rename its file. The status bar shows the same thing in place of a name. See [Chat files](@/files.md#chat-files).

## What a chat records {#what-a-chat-records}

Besides its turns, a chat remembers when it was created and when it was last modified; the total generation time of its showing messages; its turn count; the excerpt of its last message; and its Player's and Narrator's names. Any change to a turn, a message or the chat's settings stamps the modified time.

Each message belongs to one of three roles. Your messages take the chat's Player name, replies take the chat's Narrator name, and system messages are always named **System**. Messages are numbered from 1 in the order they sit, and a delete or a move numbers them again. Those numbers are what the [number commands](@/composer.md#message-numbers) use.

Every chat also carries its own settings: which connection, samplers, system prompt and templates it uses and its Player's and Narrator's names, plus any values you changed just for this chat. New chats start from the defaults you set in Settings with no chat open, and changing a chat's settings never touches another chat. See [How settings work](@/settings.md#how-settings-work).

## Opening long chats {#loading}

A chat with thousands of turns does not make you wait for all of it. It opens on the newest screenful right away and loads the older turns in batches above it while you read. While that is going on, the notice line shows the progress, "loading 1.2K/3K messages".

Until the load finishes, anything that would need the unloaded turns is refused with "The chat is still loading.": sending a message, editing, deleting and moving. `/copy` waits until the load finishes. Message numbers already account for the unloaded part, so they do not jump around as older turns arrive. The chat's duration uses the stored value for the unread part until then.

## Drafts {#drafts}

Whatever you have typed in the composer belongs to the chat you typed it in. One second after you stop typing it is saved with the chat, so a draft survives switching chats and quitting. A new chat you have not sent anything in is not saved at all, so its draft is discarded with it when you leave it. Each open chat has its own composer, so switching away and back finds your text, cursor, selection and undo history as you left them. A chat opened from disk starts with its draft, the cursor at the end and nothing to undo. Sending or running a command empties the composer and its undo history.

## How saving works {#saving}

You never save a chat by hand. Ashyo writes changed chats on its own every few seconds, and only the parts that changed. A chat whose file has gone missing is written out whole. A chat you close is written out and then dropped from memory. A new chat is written for the first time once it holds a message, as [Open and parked chats](#open-chats) describes. When Ashyo cannot write a chat, it tells you once with "Could not save …", keeps your changes in memory and keeps trying.

Once you confirm, quitting with `/quit`, or <kbd>Ctrl+Q</kbd> when the shown chat has no reply generating, closes every box, every chat and every running generation, then writes whatever is still unsaved while the screen reads "Saving &lt;name>…". If nothing is pending it exits at once. A hangup from the terminal or a termination signal from the system quits the same way without asking, so closing the window does not lose a chat. If a save fails during quit, the failure prints as "ashyo: …" after the screen is restored and goes into the log. See [Logging](@/files.md#log-level).

Quitting always asks first, above the composer. The question reads "Quit? \[y/N\]", or, while a reply is generating or an edit is open, asks whether to quit anyway, for example "A generation is running. Quit anyway? \[y/N\]". <kbd>y</kbd> quits and <kbd>n</kbd> or <kbd>Esc</kbd> keeps working. Everything received up to that point is kept.
