+++
title = "Transcript"
description = "The transcript is the conversation itself: your messages, the model's replies and any system messages, in order. It renders markdown, folds the model's reasoning out of the way, and lets you mark messages to edit, move, copy, hide or delete them. This page is about reading and working with messages; for swiping see [Swiping](@/swipes.md)."
weight = 4

[extra]
group = "Chatting"
+++

## Scrolling {#scrolling}

The transcript stays pinned to the bottom while new text arrives, so a streaming reply is always in view. Scroll up and it unpins; scroll back to the bottom and it pins again.

- The **mouse wheel** scrolls three rows per notch with the pointer over the transcript.
- <kbd>PageUp</kbd> and <kbd>PageDown</kbd> scroll by a screen, from the transcript, the composer or a message you are editing. With a range selected they extend it by a screen instead.
- <kbd>Ctrl+Home</kbd> and <kbd>Ctrl+End</kbd>, with the composer focused, jump to the top and the bottom.
- <kbd>Home</kbd> and <kbd>End</kbd>, with the transcript focused, scroll to either end as well.

The view follows what you are working on: a mark moved off screen is placed a quarter of the way down, a message taller than the screen shows from its top, and an edit cursor, a moved message or the message a delete question is open for are kept in view.

## Marking messages {#mark}

Most things you do to a message start by marking it. Press <kbd>Ctrl+↑</kbd> to move focus into the transcript, then <kbd>↑</kbd> and <kbd>↓</kbd> to step the mark from message to message. An accent-colored `┃` runs down the left gutter beside the marked message while the transcript has focus. Clicking a message marks it too. When you switch to a chat with the transcript focused, the last message is marked.

To act on several messages at once, hold <kbd>Shift</kbd> with <kbd>↑</kbd> or <kbd>↓</kbd> to select a **range**; once a range exists, plain <kbd>↑</kbd> and <kbd>↓</kbd> extend it, and <kbd>Home</kbd> and <kbd>End</kbd> extend it to the first or last message. The status bar shows "N selected". <kbd>Esc</kbd> clears the range and leaves the mark where it is.

| Key | With the transcript focused |
|---|---|
| <kbd>↑</kbd> / <kbd>↓</kbd> | Move the mark, or extend a range. |
| <kbd>Shift+↑</kbd> / <kbd>Shift+↓</kbd> | Start a range from the mark. |
| <kbd>Home</kbd> / <kbd>End</kbd> | Scroll to either end, or extend a range to it. |
| <kbd>PageUp</kbd> / <kbd>PageDown</kbd> | Scroll by a screen, or extend a range by a screen. |
| <kbd>t</kbd> | Show or hide the marked reply's [timing lines](#timing). |
| <kbd>e</kbd> | Edit the marked message in place, unless a range of several messages is selected or the chat is busy. See [Editing a message](#inline-editing). |
| <kbd>i</kbd> | Open the marked reply's [prompt itemization](@/context.md#itemization), even while a reply generates. On a message you typed, or a range of several messages, it does nothing. |
| <kbd>Ctrl+C</kbd>, <kbd>Ctrl+Shift+C</kbd> | Copy the marked message, or a range as a plain transcript. See [Copying from the transcript](#copying). |
| <kbd>Delete</kbd> | Ask to delete the marked message or range, unless the chat is busy. See [Deleting messages](#deleting). |
| <kbd>-</kbd> / <kbd>+</kbd> | Move the marked message or range one place up or down, unless the chat is busy. See [Moving messages](#moving). |
| <kbd>h</kbd> | Hide the marked message or range, or unhide it, unless the chat is busy. See [Hiding messages](#hiding). |
| <kbd>←</kbd> / <kbd>→</kbd> | Swipe the last reply while nothing is generating, when it is the only message marked. See [Swiping](@/swipes.md#swipes). |
| <kbd>/</kbd> | Open the [search](#search). |
| <kbd>n</kbd> / <kbd>N</kbd> | Jump to the next or previous search match, wrapping around. |
| <kbd>c</kbd> | Jump to where the last prompt's history began. See [the context marker](#message-cards). |
| <kbd>Esc</kbd> | Clear the range; the mark stays. |

Search, <kbd>n</kbd>, <kbd>N</kbd>, <kbd>c</kbd> and <kbd>i</kbd> wait until a long chat's older turns have loaded; see [Opening long chats](@/chats.md#loading). Other <kbd>Ctrl</kbd> and <kbd>Alt</kbd> combinations are ignored in the transcript, apart from the [global keys](@/composer.md#focus).

## Message cards {#message-cards}

Every message is a card: a header line, the text, and a blank row after it. The header carries what you have asked for on the **Appearance** tab of Settings.

```
Seraphina · #12 · 2026-10-17 10:42am · 128t · 4.00s · edited
"Welcome, traveler," she says, lowering her hood. *She studies you.*
```

- The **speaker's name** in the color of its role: the chat's Player name, its Narrator name, or "System".
- **\#N**, the [message number](@/composer.md#message-numbers), with **Show message indices** (on by default).
- The **date and time** the message was written, or when it was last edited, with **Show message timestamps** (on). An edited message also says "edited".
- The **token count** as "128t", with **Show message token count** (off). A count is shown only while the text is unchanged since it was counted.
- The **generation time**, with **Show message duration** (off).
- "hidden" in the warning color on a message that has been [hidden](#hiding), which keeps it in the transcript but out of the prompt. The text of a hidden message is dimmed, while its header keeps its colors.

The provider and model that wrote a reply are listed in its [itemization](@/context.md#overview).

A few more things you will see in the transcript:

- When the last reply is a message you can swipe, a counter such as "‹ 2/3 ›" sits under its text after a blank line and shows which of its turn's messages is showing, or "‹ 1/1 ›" while the turn holds only that one. See [Swiping](@/swipes.md#swipes).
- A row of hyphens across the page in the warning color marks where the model's view of the history began on the last generation; everything above it was not sent. Press <kbd>c</kbd> to jump to it. **Show context marker** (on) controls it, and [Context and budget](@/context.md) explains why the model sees less than you do.
- An empty chat reads "No messages yet."
- Code blocks and tables are never wrapped. A line too wide for the page is cut with "…" at the page's edge, in the centered [reading page](@/screen.md#reading-format) as on a narrow window. Code blocks have a filled background across the page's full width.

### Timing lines {#timing}

To see how a reply was generated, [mark](#mark) it and press <kbd>t</kbd>. Timing lines appear under its header: when the generation was queued, when the reply was received, time to first token, generation time and token rate. The generation time runs from the first token to the end of the reply and includes the time the model spent on its reasoning. Press <kbd>t</kbd> again to hide them.

Each reply keeps its own choice for as long as the chat stays open, and when you [swipe](@/swipes.md#swipes), so does each message of the turn: a new message generated by swiping streams in and finishes with its timing hidden, and swiping back to an earlier one shows its timing again if you had shown it. <kbd>t</kbd> does nothing on a range, on a message with no recorded timing such as one you typed, or on a reply that is still being generated.

## Reasoning {#reasoning}

Models that think before they answer send that thinking separately, and Ashyo keeps it out of your way. A reply with reasoning shows a muted line above its text that reads "▶ Thought" while the reasoning is folded and "▼ Thought" while it is shown in full. While a reply's reasoning is still arriving and none of its text has come yet, the line reads "Thinking…" with the same arrow. Shown reasoning is muted and indented two columns. Blank lines set the reasoning apart from the lines above it and from the reply's text below it.

**Verbose mode** folds or shows the reasoning of every reply at once. With it off, which is how Ashyo starts out, each reply shows only its line. With it on, each reply shows its reasoning in full under the line.

To open or fold a single reply's reasoning, click its "Thought" line, which lights up while the mouse pointer is over it. The line stays where it is and the reasoning opens below it. A reply you open or fold this way stays so until you flip Verbose mode, which sets every reply back to match it, or until you close the chat. A "Thinking…" line still streaming does not respond to a click.

Press <kbd>Alt+V</kbd> from the composer or the transcript to flip Verbose mode, and the status bar says "verbose on" or "verbose off" for three seconds. The flip is saved as the **Verbose mode** row on the Appearance tab, so the next start keeps it.

## Streaming {#streaming}

A reply streams into a live card under the last message as the model produces it. The header names the Narrator, and while swiping generates a new message, the counter already counts it, as "‹ 4/4 ›". Markdown is rendered as the text arrives.

Until the first token arrives the card stays blank for three seconds, then reads "Waiting for model… (Ns)", from eight seconds "Still waiting for first response… (Ns)", and from thirty "Provider is taking unusually long… (Ns)". The whole time, the [status bar](@/screen.md#status-bar) shows a sweeping scanner and how long the reply has been generating, such as "12s".

Press <kbd>Ctrl+Q</kbd> to stop, from anywhere in Ashyo, a box included. Once the reply has stopped, the same key asks whether to quit. A reply that has text keeps it and is marked as stopped; a reply that has received nothing is discarded, and so is a reply that finishes empty. Chats you have switched away from keep streaming in the background. A failed generation in the shown chat reports why on the [notice line](@/screen.md#notice-line); a failure in a chat you have switched away from is only written to the log. If a reply fails because the prompt was too long for the model, Ashyo trims the prompt and tries once more on its own; see [Eviction](@/context.md#eviction).

## Editing a message {#inline-editing}

[Mark](#mark) a message and press <kbd>e</kbd>, and its text is swapped for an editor right where it sits, with the hint "editing (enter: save, esc: cancel)". It edits like the [composer](@/composer.md#editing), with the same keys for typing, moving, selecting, deleting and undo, and a click in it places the cursor and a drag selects. Its undo history starts empty each time you open it. <kbd>Ctrl+C</kbd> and <kbd>Ctrl+X</kbd> copy and cut its selection, and a paste, with <kbd>Ctrl+V</kbd> or your terminal's own paste, goes into it. <kbd>PageUp</kbd> and <kbd>PageDown</kbd> scroll the transcript around it. <kbd>Enter</kbd> saves and <kbd>Esc</kbd> cancels. On a range of several messages, or while the chat is busy, <kbd>e</kbd> does nothing.

An edit changes the message in place, and the text it had is gone. Editing a reply changes only its text, and its reasoning stays as the model wrote it. On save, the context template's [formatting](@/prompt.md#formatting) applies, and the header shows the edit time with "edited". If you quit with an edit open, the [quit question](@/screen.md#notice-line) says so.

## Deleting messages {#deleting}

[Mark](#mark) a message, or select a range, and press <kbd>Delete</kbd>. Ashyo asks "Delete?", or "Delete N messages?" for a range, with **Keep** and **Delete**, defaulting to Keep; <kbd>Esc</kbd> closes the question. Deleting removes the messages for good, a reply together with every message of its turn, and the status bar shows "deleted N messages" for three seconds. The messages after them are numbered again from where the deleted ones were.

While the chat is busy, <kbd>Delete</kbd> does nothing. `/delete` in the composer deletes by [message number](@/composer.md#message-numbers) and waits for the chat to be free instead.

## Moving messages {#moving}

[Mark](#mark) a message, or select a range, and press <kbd>-</kbd> to move it up one place or <kbd>+</kbd> to move it down one place. It swaps places with its neighbor, and the mark or range goes with it, the view following the marked message. <kbd>-</kbd> does nothing when the selection starts at the first message, <kbd>+</kbd> when it ends at the last, and both do nothing while the chat is busy.

To move messages farther, or several that are not next to each other, use `/move` in the composer with their [numbers](@/composer.md#message-numbers) and a position. The first of them lands at the position and the rest follow it in their order: `/move 5-7 2` puts messages 5, 6 and 7 at 2, 3 and 4, and `/move 5-7 6` puts them at 6, 7 and 8, with message 8 moving up to 5. A position that would carry the last of them past the end of the chat is refused with "usage: /move &lt;n,n-m> &lt;position>", and while the chat is busy `/move` waits in the composer.

A move reorders the chat in place, each message taking its swipes along, and nothing keeps the old order, so [fork the chat](@/chats.md#forking) first if you want to keep it. Ashyo remembers that a moved message was moved, and the [prompt itemization](@/context.md#itemization) of a moved reply says so.

## Hiding messages {#hiding}

A hidden message stays in the transcript, keeps its number and is labeled "hidden", but is left out of the prompt, so the model never sees it. Its text is drawn dimmed so you can tell it apart at a glance, and so is the waiting text of a swipe, while its header, its reasoning and its timing lines keep their usual colors. [Mark](#mark) a message and press <kbd>h</kbd> to hide it, and press <kbd>h</kbd> again to unhide it. On a range, <kbd>h</kbd> unhides every message in it while any of them is hidden, and hides them all otherwise.

While the chat is busy, <kbd>h</kbd> does nothing. `/hide` and `/unhide` in the composer hide and unhide by [message number](@/composer.md#message-numbers) and wait for the chat to be free instead.

## Searching the transcript {#search}

With the transcript focused, press <kbd>/</kbd>. A "🔍 query" line appears over the top row of the transcript as you type; the status bar stays as it was. <kbd>Enter</kbd> runs the search and <kbd>Esc</kbd> cancels it. Your terminal's own paste goes into the field. The field has no undo.

The search ignores case, including accented and non-Latin letters, and looks at the text as it is shown rather than the raw markdown. The current match is bold in the accent color and the others are drawn in the search colors; the status bar reads "3/17", or "no matches". <kbd>n</kbd> and <kbd>N</kbd> step to the next and previous match, one at a time even when a line holds several, wrapping around and scrolling the match into view; if the chat has changed since you searched, they search again first. A reply being swiped is skipped, as are blank text and the text of a message you are editing, and highlights stop at the "…" of a cut line.

The search also covers the [reasoning](#reasoning) of each reply whose reasoning is shown, by Verbose mode or by a click on its "Thought" line, and the matches in a reply's reasoning come before the matches in its text. Folded reasoning is never searched, and the "Thought" line itself never matches. Opening or folding one reply's reasoning while a search stands updates its matches and leaves the view where it is. The match you were on stays current, and the counter on the status bar renumbers it. If you fold the reasoning that holds it, the next match after that reasoning becomes current, or the first match in the transcript if none follows. If you flip Verbose mode while a search stands, with <kbd>Alt+V</kbd> or the **Verbose mode** row on the Appearance tab, the search runs again at once and jumps to the first match in the transcript. A chat you had switched away from runs its search again the next time you show it, opening on its first match.

## Copying from the transcript {#copying}

Drag with the mouse across any text in the transcript and let go: the selection is copied the moment you release the button, and the status bar says "copied". A plain click, or a drag over empty space, copies nothing. The selection is highlighted from its start to its end column across rows while you hold the button, and dragging past the bottom scrolls the view.

What you get is the message's markdown source, not the characters on the screen, so a copied code block comes with its fence lines restored and a copied list keeps its markers. A drag that starts on the first letter of a line copies from the start of that line, so the markup that opens it comes along: dragging over `*smiles* hi` copies the stars too. Several messages copied together are separated by a blank line. See [Copy and paste](@/screen.md#clipboard) for how copying reaches your clipboard.

To copy from the keyboard, [mark](#mark) a message and press <kbd>Ctrl+C</kbd> or <kbd>Ctrl+Shift+C</kbd>. You get the message's text exactly as it is stored. On a range you get a plain transcript instead: each message as its speaker's name, a colon and its text, separated by blank lines, with hidden messages included and empty ones left out. The mark or range stays where it was.

Nothing is copied while the selection includes a reply that is still being generated. While you are [editing a message](#inline-editing), <kbd>Ctrl+C</kbd> copies the selection in the edit instead, and nothing when there is none.

## Markdown and highlighting {#markdown}

Messages and their reasoning are always rendered as markdown.

| Markdown | Shown as |
|---|---|
| \*emphasis\*, \*\*strong\*\*, \~\~strikethrough\~\~ | Italic, bold and struck-through text. |
| \`inline code\` | Text in the code color. |
| Links and images | Underlined link text, with the address in parentheses when it differs from the text. An image shows its alt text as a link. A link whose address is still arriving is shown without it. |
| \# Headings | Bold, with the `#` in the markup color. |
| \> Quotes | Each line prefixed with "┃ ". |
| Lists | Bullets as •, ◦ and ▪ by depth; numbered lists keep their numbers; both with a hanging indent. Task lists show "\[✓\]" and "\[ \]". |
| \--- | A horizontal rule of "─". |
| \`\`\`code blocks\`\`\` | A filled background with a one-space pad, syntax highlighted by the language on the fence. Bold and italic inside are kept. |
| Tables | Box borders, a bold header row, and left, center or right alignment as written. |
| HTML, footnote references | Shown as plain text, apart from the hidden tags below. |

A tag alone on its line, such as `<thinking>`, hides itself and every line after it through a line holding only its closing tag, `</thinking>`, and leaves no gap where they were. While a reply streams, a line starting with `<` appears once it is complete, and a tag whose closing line has not arrived yet hides the rest of the reply. Once the reply has finished, a tag that was never closed shows as written, as does any tag inside a line or a code block. A code block counts here when its first line starts with three or more backticks or tildes, and it ends at the next line holding only at least as many of the same mark. Spaces may come before a tag line or a fence line, while a list or quote marker before either keeps it from counting, so `- <thinking>` shows as written. Hidden text shows only when you [edit the message](#inline-editing): search never finds it and a drag leaves it out, while <kbd>Ctrl+C</kbd>, the prompt and exports keep it.

Roleplay text in a paragraph has its own highlighting. Speech inside double quotes is drawn in the accent color, and `*actions*` between asterisks are drawn italic and dim in the action color. Emphasis is styled by where each part of it falls: inside speech it stays speech, in italics, and outside speech it is an action, so emphasis that runs past a quote changes style at the quote. An asterisk markdown does not read as emphasis shows as typed, such as an escaped `\*` or both stars of `*smiles *`, where a space comes before the closing star.

A quote only counts as opening speech when a closing quote follows it. Inline code, links and struck-through text keep their own look inside speech and inside actions: emphasis around them leaves them upright, emphasis inside them is plain italic, and quotes inside them never open or close speech. Bold and block quotes still apply to them.

Headings and table cells have no speech or action styling. Emphasis in them is plain italic and reaches whatever it wraps, inline code, links and struck-through text included.
