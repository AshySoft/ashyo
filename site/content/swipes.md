+++
title = "Swiping"
description = "When you don't like a reply, you don't have to delete it. You swipe for a new message, and its turn keeps both, so you can go back to the old one at any time. This page covers swiping."
weight = 5

[extra]
group = "Chatting"
+++

## Swiping {#swipes}

A chat is a sequence of turns, and each turn holds one or more messages, one of which is showing. To swipe is to move between a turn's messages, or to generate a new message for the turn. When the model's answer misses the mark, you don't delete it; you swipe for another one and keep both. Only the chat's last turn can be swiped, and you swipe with the arrow keys.

You can swipe a reply the model wrote. A message you added as the Narrator with `/send from=narrator` cannot be swiped.

- **Swiping.** With the composer empty and nothing generating, press <kbd>←</kbd> or <kbd>→</kbd> to move between the last turn's messages. The same keys work from the transcript when it has focus and the last reply is the only message [marked](@/transcript.md#mark); with an earlier message or a range of several marked, they do nothing. Press <kbd>→</kbd> past the turn's last message and Ashyo generates a new message for the turn.
- **The counter.** A line under the last reply's text, after a blank line, shows where you are, for example "‹ 2/3 ›", or "‹ 1/1 ›" while its turn holds only that message. It appears only when the last message can be swiped, whichever message is marked. While swiping generates a new message, the counter already counts it, so you see "‹ 4/4 ›" as it streams.
- **Messages go with their turn.** You cannot delete one message out of a turn; deleting the reply removes the turn with all its messages. See [Deleting messages](@/transcript.md#deleting).

Swiping cycles: past the first message you come around to the last. A turn holds at most 65,535 messages; after that, swiping for a new one is refused with "This turn holds the most messages it can." When you export a chat, each turn keeps only the message currently showing. See [Exporting transcripts](@/import-export.md#export-transcripts).

<div class="callout">
<span class="label">Tip</span>

When you swipe, the prompt is planned without the turn being swiped, so the model never sees the reply it is about to rewrite.

</div>
