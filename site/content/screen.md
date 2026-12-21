+++
title = "The screen"
description = "Ashyo takes over your terminal window and divides it into a few fixed parts: the conversation on top, the line you type into near the bottom, and a status bar under that, with one blank row left at the very bottom. Screens that need more room, such as Settings or the chat picker, open as boxes over the conversation. This page walks through each part, then covers colors, the mouse, the clipboard and how Ashyo writes dates and sizes."
weight = 2

[extra]
group = "Chatting"
+++

## Layout {#layout}

From top to bottom, the window holds these rows. Only the transcript, the composer, the status bar and the blank row under it are always there; the rest appear when they have something to say.

```
   Player · #1 · 2026-10-17 10:42am                                ┐
                                                                   │
   Hello there.                                                    │
                                                                   │ transcript
   Seraphina · #2 · 2026-10-17 10:42am                             │
                                                                   │
   "Welcome, traveler," she says, lowering her hood.               ┘
   no message #9; the chat has 2 messages                          notice line
   model       Open the model picker…                              completion dock, while typing a command
                                                                   ┐
   What brings you here?                                           │ composer
                                                                   ┘
  My chat                                llama-3-8b · 3.1K (38%)   status bar
                                                                   blank row
```

- **Transcript.** The conversation. It keeps at least six rows however much the other parts grow, as long as the window has room for them. A window too short for that shows fewer. A three-column gutter sits on its left, and each message's header and text start right after it. See [Transcript](@/transcript.md).
- **Quit question.** One row in the warning color, docked above the notice line when you ask to quit.
- **Notice line.** One row for refusals, failures, notices and progress messages. While a box is open, what you do in the box reports in the box's own footer instead, and with no chat shown every report goes there.
- **Composer.** Where you type, on a band of the scheme's [shadow color](#themes) under one blank row, sitting right on the status bar. The band has a shaded row above your text and another below it. It grows as you write, up to 12 rows of text or a quarter of the window's rows, whichever is fewer, so a 24-row window shows at most 6 rows of text and an 80-row window 12, then scrolls. A box opened over it leaves it at the height your draft gives it. Each open chat has its own composer. See [Composer and commands](@/composer.md).
- **Completion dock.** Opens right above the composer while you type a command, in the same shadow color as the composer's band, so the two read as one panel. It covers the blank row above the composer first, then the notice line, then the bottom of the transcript, as far as the transcript's top row if it must, while the composer and the status bar stay put. The transcript keeps its rows and its scroll position underneath, so none of its text moves when the dock opens or closes, and the mouse never reaches what the dock covers. The dock closes when you open a message's edit, a delete question or a search, or when a box opens.
- **Status bar.** The row above the window's last row, which always stays blank. It reaches exactly as far as the composer's band on each side. See [below](#status-bar).

On a wide window, every row under the transcript, from the quit question down to the status bar, narrows to the centered [reading page](#reading-format), with side panels filling the window on either side.

The transcript, the composer, the completion dock and the lists in boxes scroll with their keys and the mouse wheel when they hold more rows than they can show. A list in a box or a popup keeps its full width whether it scrolls or not.

Your keys go to the composer, to a message you are editing in place, or to the transcript search while it is open; see [Focus and global keys](@/composer.md#focus). The composer shows its cursor while it takes your keys.

Ashyo sets the window title to `ashyo`. It needs a window of at least 24 columns by 12 rows; below that it shows a centered red "Terminal too small" notice saying what it needs, and holds every key until you resize. With no chat shown there is no transcript, notice line or composer, and the [chat picker](@/chats.md#picker) stays up over the screen. While a chat is being saved on the way out, or opened from the picker, the transcript's place reads "Saving *name*…" or "Opening *name*…".

<div class="callout">
<span class="label">Tip</span>

Everything is undone when Ashyo exits, including after a crash, so your terminal comes back the way it was: no leftover alternate screen, no stuck mouse reporting.

</div>

## Status bar {#status-bar}

The status bar tells you where you are and how full the model's context is. Reading from the left, separated by " · ":

- The **chat name** in a dim gray. A chat you have not named shows its file name without the `.db` ending.
- "inspect" in the warning color when the [prompt inspector](@/context.md#inspector) is on for this chat.
- "editing" while you [edit a message](@/transcript.md#inline-editing) in place.
- "3/17" or "no matches" while a [search](@/transcript.md#search) has run.
- Short confirmations that stay for three seconds: "copied", "deleted N messages", "saved preset", and "verbose on" or "verbose off" when you flip [Verbose mode](@/transcript.md#reasoning). When no chat is shown, these appear alone.

On the right, in the same dim gray as the chat name, is the chat's **model**, then " · " and the **context usage** as "used (pct%)": the tokens the last prompt used, shortened to forms like `12.3K` and `1.25M`, and their share of the budget that prompt had to fit in, rounded down to a whole percent. It is the same share the bar in the reply's [itemization](@/context.md#itemization) shows. What counts as used, and what the budget is, is explained in [Context and budget](@/context.md#budget). The model's name lights up when the mouse pointer is over it, and clicking it opens the [model dialog](@/composer.md#model-dock).

The model goes by the name its provider gives it. An OpenRouter chat shows OpenRouter's display name, such as "Z.ai: GLM 4.6" for `z-ai/glm-4.6`, and an alias such as `~z-ai/glm-latest` shows the alias's own name. A KoboldCPP or llama.cpp chat shows the model its server reports loaded. An OpenAI-compatible chat, and a llama.cpp chat whose [Model](@/connections.md#model) setting names a model, show that setting at once, whether or not the server answers.

Ashyo asks the provider for the name in the background as a chat opens, starts with `/new` or comes from [`/fork`](@/chats.md#forking), and again when its provider, model, address, port or base URL changes. These are the values in effect, whether set on the chat or through its connection preset, so editing that preset in the [Library](@/library.md#connection-presets) counts as a change for every open chat using it, while switching to another preset that holds the same values keeps the name, as other settings changes do. A KoboldCPP or llama.cpp chat also takes the server's model again with each reply, so a model swapped on the server shows after the next reply.

Until the name arrives, or when the server can't be reached or doesn't list the model, the usage stands alone. A request that fails, such as one made before the chat has an account for its provider, is asked again the next time the chat opens, one of its settings changes, you test its connection or you save an API key, so adding the missing account or its key brings the name. The usage shows once the chat has a reply, and until then the model stands alone.

```
Seraphina's garden · 3/17 · copied                              Z.ai: GLM 4.6 · 3.1K (38%)
```

While the shown chat's reply is generating, the chat name gives way to a **scanner**, a bar of eight small squares. A lit square sweeps from the left end to the right and back in the scheme's accent color, a tail of fading squares behind it, and it pauses at each end while the tail drains away. The unlit squares glow faintly, growing brighter as the light sweeps across and dimming while it pauses.

After the scanner come "interrupt" in bold and "ctrl+q" in the dim gray, then " · " and how long the reply has been generating: "12s", then "1m 05s", then "1h 02m" for a very long one. <kbd>Ctrl+Q</kbd> stops the reply, and pressing it again once the reply has stopped asks whether to quit. The key works with a box open too, and only the quit question ignores it. See [Streaming](@/transcript.md#streaming) for what a stopped reply keeps. The chat name comes back when the reply ends.

```
⬝⬝⬝■■■■■ interrupt ctrl+q · 12s · 3/17                          Z.ai: GLM 4.6 · 3.1K (38%)
```

When the window is too narrow for the whole bar, the right side goes first, all of it at once. If the left side still does not fit, the pieces after the chat name, or after the scanner and its time while a reply is generating, go one at a time, starting with the nearest.

While you search the transcript, a "🔍 query" line covers the transcript's top row, and the status bar itself is unchanged. It shows up as soon as you press <kbd>Ctrl+F</kbd>, even while empty, and stays until <kbd>Esc</kbd>. A box that opens on its own during a search, such as the chat picker when the shown chat fails to load, ends the search as <kbd>Esc</kbd> would, dropping what you typed, and takes your keys from then on. A search ends the same way when its chat closes on its own while another chat is open, and the chat shown next takes your keys.

## Notice and quit lines {#notice-line}

The **notice line** is where Ashyo tells you something: refusals, failures and notices land here, and never in the transcript, which only ever holds messages. Refusals and failures show in red and notices in the muted color. It holds one report at a time, and a newer report replaces the one showing. A long report is cut to fit the row with "…", and when it is a failure or a refusal the [log](@/files.md#log-level) keeps its full text.

While a [box](#boxes) is open, the failures and notices that come from what you do in the box show in the box's own footer instead. The notice line under the box keeps only the shown chat's own reports, such as a reply or a save that failed or a settings problem Ashyo finds on its own, dimmed with the rest of the screen behind the box. Such a report stays through every key and paste you make in the box, the key that closes it included, so you can read it at full strength once the box is gone, and it clears on your next key after that. Feedback that belongs to something inside a box stays in that box instead: a refusal from a field, the file dialog's "Cannot open …", "Cannot write …" and refused imports, the OpenAI-compatible model list's note when fetching fails, and a connection test's verdict on the **Connection** row.

A report stays until you press a key or paste, a newer report replaces it, or another chat is shown, and one the completion dock covers clears the same way without ever showing; a report that comes with the switch itself, such as why a chat could not open, stays on the chat shown next. The key that clears a report still does its usual job, whichever pane has focus and whether or not a box is open. Clicking and the mouse wheel leave the report alone. When there is no report, the line shows loading progress such as "loading 1.2k/3k messages".

A failure in a parked chat never reaches the notice line: it is only written to the log, and the desktop [reply alert](#alerts) still fires when **Reply alert** is **Always**, or **When unfocused** while your terminal window does not have focus.

The **quit question** appears whenever you quit. It asks "Quit? \[y/N\]", or names what quitting would cut short or lose: "A generation is running. Quit anyway? \[y/N\]", "A message edit is open. Quit anyway? \[y/N\]", "The text editor has unsaved changes. Quit anyway? \[y/N\]", or two or three of these joined, such as "A generation is running and a message edit is open. Quit anyway? \[y/N\]". It is a single row in the warning color, cut with "…" when the window is too narrow for it. While a box is open, it shows at the bottom of the box's footer instead, wrapped onto a second row when it is too long for one. <kbd>y</kbd> quits and <kbd>n</kbd> or <kbd>Esc</kbd> keeps working, with focus and any open box as they were. A click on it does nothing. A paste while the question is open goes nowhere. A failure to refresh a chat is reported once and not repeated until the message changes.

## Boxes {#boxes}

Anything bigger than a line opens as a box over the transcript: the Settings and Library board, the chat picker, the model dialog, the prompt inspector and itemization, the log viewer and the file dialog. Boxes stack, so a file dialog can open over the Library.

A box is centered on the window, 80 columns wide and three quarters of the window's height, so in a window of 120 columns by 24 rows it is 80 columns wide and 18 rows tall. In a window narrower than 80 columns, a box is as wide as the window. It is filled with the scheme's [shadow color](#themes): its text sits two columns in from each side and one row in from the top and bottom. The bold title is its first row, with a blank row under it, and when there is something to note, the bottom holds a blank row, up to two rows of notes and up to two rows for a report. Every key is listed in the [Keyboard reference](@/keys.md). With nothing to note, the box's content runs down to its bottom row.

- The mouse wheel over a box scrolls it, and a wheel turn outside it does nothing.
- A click anywhere outside a box closes it, even with a popup or a field open inside it, as if you had pressed <kbd>Esc</kbd> until it closed. A box opened over another box closes back to the one under it. The click does nothing on the chat picker while no chat is shown, in the text editor while it holds unsaved changes, and in the file dialog while it is writing a file.
- A click on a row of a list moves the highlight to that row and does nothing more, so opening or choosing it still takes <kbd>Enter</kbd>. This works in the chat picker, the model dialog, the Settings and Library boards and the file dialog. A click on a heading does nothing. While an inline field or a popup is open, a click in its text places the cursor and a drag selects, and any other click inside the box does nothing.
- Closing a box refreshes the screen behind it. Opening a box over the Settings or Library board clears whatever filter you had typed there.
- The boxes that belong to the shown chat close when that chat closes on its own, as a chat that fails to load does: its Settings, the model dialog, the prompt inspector and an itemization. The Library, the log viewer, the file dialog and the Settings for new chats stay open.
- Pasting while a box is open goes into the box's current field.

A failure or notice that comes from what you do in a box shows in the box's footer, under its notes, in red for a failure and the muted color for a notice. It wraps to at most two rows and stays until your next key, as on the [notice line](#notice-line). The first-run hint "Set up a connection to start chatting." shows there too, for as long as that Settings box is open.

In a short window the report, or the first-run hint, gets its footer rows before the notes do, and a box too short for it gives up rows of its own content, so it shows in the footer and never on the notice line.

While a box is open, everything outside it is dimmed to about 40% of its brightness, so the box stands out from the screen behind it. Every character stays where it is, only darker. A box opened over another box dims the screen once, since only the top box is drawn, and a popup dims nothing, whether it opens inside a box or over the transcript.

A **popup** is a small box that opens under the row it belongs to, or above it when there is no room below, such as an actions menu, a question or a one-line field like **Rename**. It is drawn like a box, its text two columns and one row in from its edges and its title on its first row. A popup inside a box sits on a raised color so it stands out from the box under it, while the question that asks before deleting messages in the transcript sits on the shadow color.

In every list, the highlighted row is filled with the accent color and its text is drawn in black or white, whichever reads better on that accent. A list's text starts one column in from its edge, and the fill runs across the list with one column of it on each side of the text, so in a box it stops at the box's padding. This holds in the chat picker, the model dialog, the Settings and Library boards, the file dialog, the itemization's Breakdown, popup menus and the completion dock above the composer.

Some boxes have a **tab strip** under the title: the itemization and the log viewer. The current tab is filled with the accent color and its name is bold, in black or white like a highlighted row's text. Other available tabs are dim, and tabs that do not apply right now are muted. <kbd>Tab</kbd> moves to the next tab and <kbd>Shift+Tab</kbd> to the previous one, wrapping around and skipping unavailable ones, and a click switches straight to a tab. A strip wider than the box scrolls to keep the current tab in view.

## Colors {#themes}

The **Theme colors** row on the **General** tab of Settings offers ten color schemes. While you browse the list the whole screen previews each scheme live. The Settings box shows the scheme at full strength, and the screen behind it shows the scheme dimmed, as behind any box.

| Scheme | Background |
|---|---|
| Ashyo Dark (default), Ashyo Light | Ashyo's own palette. These two also carry their own colors for markdown (headings, lists, links, quotes, code, markup) and for syntax highlighting in code blocks. |
| Blue Graphite, Rose Graphite, Violet Graphite, Graphite | Dark. The Graphite schemes have no syntax colors, so code blocks show in plain text. |
| Blue Mist, Rose Mist, Violet Mist, Mist | Light. The Mist schemes use the light syntax colors. |

Each scheme has a Player color, a Narrator color and a system color (its accent, success and text colors). These color only the message headers in the transcript and the header of a reply as it streams.

Each scheme also has a shadow color, one step lighter than a dark scheme's background or one step darker than a light scheme's. The composer, boxes, popups over the transcript and the side panels of a wide window all sit on it. A popup inside a box sits on a raised color, one more step away from the background.

## Reading width {#reading-format}

On a wide window the transcript sits in a centered page 150 columns wide, so long lines stay easy to read. A message's header and its text both start at the page's left edge. When the window is too narrow to hold that page beside its margins, the transcript uses the full width instead. The page has three columns of space on each side. Those columns stay empty, apart from one case: while you are [editing a message](@/transcript.md#inline-editing), the cursor at the end of a full row sits in the first column on the right.

The "No messages yet." of an empty chat lines up with the page's text. A code block or table wider than the page stays inside it and is cut with "…" at the page's edge; see [Message cards](@/transcript.md#message-cards).

While the page is centered, the space on each side of it is a side panel in the scheme's [shadow color](#themes), running from the top of the window to the bottom. Three columns of plain background separate the page's text from each panel, and they stay empty but for that editing cursor on the right. A side with no room past those three columns has no panel. The panels are empty and ignore the mouse: a click or a wheel turn over them does nothing unless it lands on a box drawn there.

The rows under the transcript line up with the page: the quit question, the notice line, the composer, the completion dock and the status bar. The composer's band reaches one column past the page on each side, with your text in the page's own columns, and the dock's shadow, the fill of its highlighted row and the status bar reach exactly as far. Boxes still center on the whole window and draw over the panels.

## Mouse {#mouse}

Ashyo listens for mouse presses, drags and pointer movement when your terminal reports them. You never need the mouse, but it is handy.

- **Wheel.** Scrolls three rows per notch. While a box is open, the wheel scrolls the box with the pointer over it and does nothing elsewhere. Otherwise it scrolls whatever is under the pointer: the completion dock, the composer or the transcript. In the composer, scrolling drags the cursor along with the view. Over the quit question, the notice line or the blank row above the composer while the completion dock does not cover them, the status bar, the blank row under it and the "🔍 query" line of a transcript search, it does nothing.
- **Click.** Clears any selection. In the composer, and in any other text you can type in, such as a message you are editing, a search line or a field in a box, it places the cursor and gives that text your keys, except that a click in the composer does nothing while you search the transcript. While you edit a message in place, a click outside it cancels the edit first. In the transcript a click starts a selection and leaves your keys where they were, except that a click on a reply's "Thought" line opens or folds its [reasoning](@/transcript.md#reasoning), and a click on one of a header's [buttons](@/transcript.md#buttons) acts on its message. In a list inside a box, a click highlights the row under the pointer, as [Boxes](#boxes) explains. Clicking a tab in a tab strip switches to it. Clicking the model's name on the [status bar](#status-bar) opens the model dialog. A click on the completion dock does nothing, and while a box is open, a click outside the box closes it, as [Boxes](#boxes) explains.
- **Drag.** Selects text. In the transcript the view scrolls on when you drag past the bottom, and releasing the button copies the selection; see [Copying from the transcript](@/transcript.md#copying). In the composer, or any other text you can type in, a drag selects for <kbd>Ctrl+C</kbd> or <kbd>Ctrl+X</kbd>.

The mouse is ignored while a popup menu is open, except that a click outside a box closes the box with its popup. Over the [side panels](#reading-format) of a wide window, a click or a wheel turn does nothing unless it lands on a box drawn there. Resizing the window drops any mouse selection.

## Copy and paste {#clipboard}

Copying goes out through your terminal itself (the OSC 52 escape), so it reaches your system clipboard even when Ashyo runs on another machine over SSH, as long as your terminal allows it. Every copy shows "copied" on the status bar for three seconds. Where a copy comes from depends on where you are:

- In the **composer**, a message you are [editing in place](@/transcript.md#inline-editing) and the **full-screen text editor**, select text with <kbd>Shift</kbd> and the arrow keys or a mouse drag. In the [log viewer](@/files.md#log-viewer) and the [Prompt as sent](@/context.md#prompt-as-sent) tab of a prompt itemization, select it with a mouse drag, or all of it with <kbd>Ctrl+A</kbd>. Then press <kbd>Ctrl+C</kbd> or <kbd>Ctrl+Shift+C</kbd>. The selection is cleared after the copy. <kbd>Ctrl+X</kbd> cuts in the composer, a message you are editing and the text editor.
- In the **transcript**, releasing a mouse drag copies at once, and the `/copy` command copies whole messages by number. See [Copying from the transcript](@/transcript.md#copying).

In the text editor, the log viewer and the Prompt as sent tab, <kbd>Esc</kbd> clears a selection. A selection in the composer clears when you move the cursor or type, and a drag in the transcript clears itself when you let go.

Pasting works two ways. Your terminal's own paste shortcut (usually <kbd>Ctrl+Shift+V</kbd> or a middle click) is understood everywhere: into a search field, where newlines become spaces, into the topmost box, into a message you are editing in place while it has your keys, or otherwise into the composer. It is ignored while the quit question or a popup menu is open, and once a transcript search has run.

<kbd>Ctrl+V</kbd> instead asks the system clipboard directly, and only where you write real text: the composer, a message you are editing in place, the full-screen text editor, and a value you edit in place in Settings or the Library, such as an API key. It tries `pbpaste`, `wl-paste`, `xclip`, `xsel` and `termux-clipboard-get` in turn, then falls back to asking the terminal for its clipboard. The screen stays live while the program runs, so you can keep typing, and the text lands when it arrives. If by then you have moved somewhere <kbd>Ctrl+V</kbd> does not paste into, such as a search line or the quit question, the text is dropped, and a program that failed does not lead Ashyo to ask the terminal either. A program that has not answered within 2 seconds is stopped, which happens when the application holding the clipboard never replies. Quitting while one runs waits for it to answer or be stopped. When no clipboard program works, the reason goes to the [log](@/files.md#log-level) as a warning, either "No clipboard tool is installed.", a note that the program gave no clipboard within 2 seconds and was stopped, or the program's own error, with nothing on screen, and if the terminal ignores the request too, nothing is pasted.

<div class="callout warn">
<span class="label">Heads up</span>

Some terminals block clipboard access through OSC 52 by default for safety. If "copied" shows but nothing reaches your clipboard, look for a clipboard or OSC 52 setting in your terminal's configuration.

</div>

## Reply alerts {#alerts}

Ashyo can tell you when a reply is in, so you can leave it generating and switch to something else. The **Reply alert** row on the General tab of Settings has three values: **Off**, **When unfocused** (the default, which fires only while your terminal window does not have focus) and **Always**. Alerts go out as desktop notifications titled "Ashyo" through `notify-send`; if that is not installed, Ashyo rings the terminal bell instead.

Ashyo learns about focus from your terminal, which reports each time its window gains or loses focus. Ashyo counts its window as focused from the moment it starts, since you have just launched it, and only a report that the window lost focus makes it count as unfocused. So a terminal that never reports focus never raises an alert under **When unfocused**; with such a terminal, pick **Always** instead.

<div class="callout warn">
<span class="label">Heads up</span>

Inside tmux, focus reports reach Ashyo only when your tmux configuration has `set -g focus-events on`. Without it, Ashyo never learns that you looked away, and **When unfocused** never alerts.

</div>

The notification reads "*speaker* replied in *chat*", or "*speaker* sent an empty reply in *chat*" when the model returned nothing (not when you stopped it yourself), or "Generation failed in *chat*: *reason*".

## Dates, times, durations and sizes {#formats}

Ashyo writes dates, times, durations and sizes the same way whatever your locale:

- **Dates** are written year, month and day in numbers, as `YYYY-MM-DD`.
- **Times** are 12-hour with am and pm. A missing time or a zero duration reads "—".
- **Durations** start at the largest non-zero unit and pad nothing: "42s", "1h 5m 3s", "1d 0h 0m 4s". Short timings are given in seconds with two decimals.
- **Sizes** use B, KiB, MiB and GiB with one decimal. Token counts on the status bar shorten to "12.3K" and "1.25M", in thousands and millions rather than binary units; the [itemization](@/context.md#itemization) writes them in full with a comma every three digits, as in "12,345".

Text that does not fit its space is cut with "…". Wrapped text keeps its leading spaces and breaks a word that is longer than the line.
