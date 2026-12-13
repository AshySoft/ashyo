+++
title = "Files and logs"
description = "Everything Ashyo knows about you lives in a handful of files on your own disk: one settings file, one file per chat, one file of accounts and a log. This page tells you where each one is, what is in it, what is safe to touch by hand, and how to read the log when something needs explaining."
weight = 16

[extra]
group = "Reference"
+++

## Where everything lives {#locations}

Ashyo follows the XDG base directories. Your settings go under `XDG_CONFIG_HOME` and your data under `XDG_DATA_HOME`; when a variable is unset, or set to a relative path, which Ashyo ignores, the usual defaults under your home folder apply. Both folders are created at startup if they are missing. If neither `XDG_CONFIG_HOME` nor `HOME` is set, Ashyo cannot start and says so.

| What | Default path |
|---|---|
| Settings and library | `~/.config/ashyo/ashyo.json` |
| Chats, one file each | `~/.local/share/ashyo/chats/*.db` |
| Accounts and keys | `~/.local/share/ashyo/auth.json` |
| File dialog memory | `~/.local/share/ashyo/file-dialog.json` |
| Log | `~/.local/share/ashyo/ashyo.log` |

To back Ashyo up, copy the two folders. To move to another machine, copy them there. Nothing else is stored anywhere.

## The settings file {#config-file}

`ashyo.json` holds your whole [Library](@/library.md), every preset and lore book, together with the app-wide settings from the General and Appearance tabs, the defaults new chats start from, and a few values that have no row on screen. Ashyo writes it every time you change something, so there is no save step and nothing to lose if the power goes.

The file is sparse: only values that differ from Ashyo's defaults and built-ins are written, and a built-in item you never changed does not appear at all. A missing file simply means the built-in defaults, which is why a first run opens Settings. There is no migration from older layouts.

Two settings exist only in the file, under a `backend` key, because almost nobody needs them: `connect_timeout`, how many seconds a reply or the connection test waits for a server to accept a connection (30), and `read_timeout`, how many seconds of silence end a request (300). A `sampler_globals` key holds the **Global bans** list that is applied under every text sampler preset, which you can also edit on the [Samplers](@/samplers.md#bans) tab.

### Editing it by hand {#hand-editing}

You can, but quit Ashyo first: the app rewrites the file on every change, and it would overwrite your edit. Ashyo is strict when it reads the file back. A key it does not know, a duplicate name, a default list of lore books naming one that does not exist, a value out of range or of the wrong type: any of these stops startup with a message that names the problem and where it is, such as "missing required config key at …" or "duplicate config name "Ada" at …". Nothing is repaired or dropped for you. Fix the file, or move it aside to start fresh.

<div class="callout warn">
<span class="label">Heads up</span>

The settings file is the only place your library exists. A preset you delete in the Library is gone from the file at the next write, and there is no undo. Copy `ashyo.json` somewhere safe before a big reorganization, or export the items you care about as [Ashyo item files](@/import-export.md#ashyo-items).

</div>

## Accounts and keys {#auth}

Credentials are kept apart from everything else in `auth.json`, so you can share or back up your settings file without handing out your keys. The file lists your accounts per provider, each holding an API key or nothing. A missing file means no accounts. You never edit it: keys are pasted on the [Connection](@/connections.md#accounts) settings, and the file is written for you with permissions that keep it private.

Ashyo refuses to read a credentials file that anyone else could: it must be a regular file, not a symlink, and must not be readable by the group or by others. The folder around it is created private as well. If you copied the file over and the permissions came along too loose, Ashyo tells you, "permissions 0644 expose credentials; require 0600", and the fix is `chmod 600 ~/.local/share/ashyo/auth.json`.

Account names have their spaces collapsed, must not be empty, and must be unique within a provider. They are listed alphabetically, ignoring case. Removing the last account of a provider removes that provider's section; clearing a key leaves the account in place with no credential. Renaming or removing an account carries through to every preset, the defaults and every open chat that named it; a chat that is not open opens with no account once the account it names is gone.

## Chat files {#chat-files}

Each chat is one SQLite file in the `chats` folder, named from its creation time and the start of its id, for example `2026-10-22_14-03-27Z_3f2a1b9c.db`. The name never changes, even when you rename the chat inside Ashyo. The file holds the chat's name, settings, draft, [input history](#history) and every turn and message, along with the prompt records the [itemization](@/context.md#itemization) reads.

The chats folder is scanned when Ashyo starts and again whenever you open the picker, so you can drop a chat file from another machine into it and open it. The picker remembers chats it has already seen and only rereads files whose size or modification time changed; a file it cannot read is skipped with a warning in the log. Deleting a chat from the picker deletes its file.

A new chat's first save is written to a temporary file ending in `.db.tmp`, which takes the chat's name only once it is complete, so a chat file never appears half written. A save that fails removes its temporary file again. If Ashyo is killed in the middle of that first save, the file stays in the folder until the next start, which removes it and notes each removed file in the log.

Ashyo checks a chat before it trusts it. A file written by a different version of the format is refused, naming the version it found and the one this app reads. A file whose contents do not hang together, with a message pointing nowhere or a turn holding no message, is refused with "&lt;what> is not valid", for example "an active message is not valid". Chats on disk are never rewritten to repair them.

## Input history {#history}

There is no separate history file: each chat keeps its own input history in its [chat file](#chat-files). It holds the messages that go out and the commands that run from the composer while that chat is shown, newest first, so you can recall it one entry at a time with <kbd>↑</kbd> and <kbd>↓</kbd> on an empty composer. An entry keeps only its text, not when you sent it. A repeated entry moves to the front rather than appearing twice, blank input is skipped, and each chat keeps its most recent 1,000 entries. What you send with no chat shown is not kept.

The history is saved with the rest of the chat, so a write that fails is reported as that chat's "Could not save …". See [Input history](@/composer.md#history) for the keys.

## Logging {#log-level}

Ashyo keeps a log of what it does in `ashyo.log`. How much goes in is set by the **Log level** row on the [General](@/settings.md#general) tab of Settings: **off**, **error**, **warn**, **info**, **debug** or **trace**, with info as the default. The row describes itself as "Choose how much Ashyo records in ashyo.log and the log viewer. Off records nothing." A change applies at once, no restart needed.

Log lines go to the log file and to the [log viewer](#log-viewer); nothing is printed to the terminal while Ashyo runs. Each line reads as a UTC time with microseconds, the level, which part of Ashyo wrote it, and the message. Every generation adds one summary line. Things you can correct yourself, such as a refused command, are logged at info; real failures at error. Lines written before the settings file has been read are held back and written once the level is known. Logging from the libraries Ashyo is built on is capped at warn so it does not drown your own lines.

If the log file cannot be opened at startup, Ashyo does not start unless the level is off. If you turn logging on in Settings and the file cannot be opened, the level you chose is kept, Settings shows "&lt;path>: &lt;error>" in red in its footer, the [log viewer](#log-viewer) records the failure, and the file is tried again the next time you change the level.

**debug** and **trace** are for when something needs explaining and you want the detail in the log; day to day, info is plenty.

## The log viewer {#log-viewer}

`/log` opens the **Log viewer**, a box showing the records Ashyo has made since it started, oldest at the top. New records appear as they are made, so you can keep it open while you work. Each record is one line: its time of day on your clock in the 12-hour form the rest of the screen uses, its level, the part of Ashyo that wrote it, and its message, as in `01:56:21pm INFO  ashyo::runtime Opened.` The levels are padded so the parts line up, and a record too long for the box wraps onto the lines below it.

Each level is drawn in its own color from your [theme](@/screen.md#themes): errors and warnings in the error and warning colors, information in the normal text color, and debug and trace dimmer than the text. Only the level is colored, so the message always reads in the text color.

### Level tabs {#log-viewer-tabs}

Tabs across the top of the box name the levels: **Error**, **Warn**, **Info**, **Debug** and **Trace**. Each tab shows its own level and every more severe one, so **Info** shows errors, warnings and information, and **Trace** shows everything. The viewer opens on the tab matching your **Log level**. <kbd>Tab</kbd> steps to the next tab and <kbd>Shift+Tab</kbd> to the previous one, wrapping between **Trace** and **Error**, and a click on a tab name switches straight to it. A tab with nothing to show says "No records at this level yet."

### Scrolling and copying {#log-viewer-scrolling}

The viewer, and each tab you switch to, opens scrolled to the newest record. While it stays there, new records scroll into view as they arrive. Scroll back with <kbd>↑</kbd>, <kbd>↓</kbd>, <kbd>PageUp</kbd>, <kbd>PageDown</kbd>, <kbd>Home</kbd> or the mouse wheel and the viewer stays where you left it as records keep coming. <kbd>End</kbd> takes you back to the newest record, and the viewer follows new ones again.

Drag with the mouse to select text, past the top or bottom edge to scroll as you go, or press <kbd>Ctrl+A</kbd> to select every record on the tab. <kbd>Ctrl+C</kbd> copies the selection. The viewer has no search. <kbd>Esc</kbd> clears a selection first, then closes the viewer, and the footer reads "esc: close".

The viewer holds the newest 10,000 records of the run. An older record leaves the viewer and stays in `ashyo.log`. The **Log level** row decides what is recorded for the viewer and the file alike, so a record below the level shows in neither. With logging off, the viewer shows only "Logging is off; set Log level in Settings to turn it on."

## Starting and stopping {#startup}

- **First run.** With no settings file, Ashyo opens Settings on the **Connection** tab with "Set up a connection to start chatting." See [First run](@/_index.md#first-run).
- **One copy at a time.** Ashyo locks its settings and data folders while it runs. Starting a second copy against the same folders is refused with "Another copy of Ashyo is already running."
- **Quitting.** `/quit` saves every chat and leaves. Closing the terminal, which sends a hangup signal, or a termination signal from the system, does the same, so an accidentally closed window does not lose a chat. See [How saving works](@/chats.md#saving).
- **Errors.** Anything that stops Ashyo from starting or shutting down cleanly prints to the terminal as "ashyo: …" with the full chain of causes, and the process exits with status 1. The screen is always restored first.
- **Version.** `ashyo --version` prints "ashyo 0.1.0 (&lt;commit>)", with "-dirty" after the commit when the build had uncommitted changes. It is the only command line option; anything else is refused with "ashyo: unknown option &lt;arg>" and exit status 2.

For what the messages mean and what to do about them, see [Troubleshooting](@/troubleshooting.md).
