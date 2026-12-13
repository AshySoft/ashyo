+++
title = "Macros"
description = "A macro is a placeholder in double curly braces that Ashyo fills in before text reaches the model. Write `{{narrator}}` in a system prompt and it becomes the chat's Narrator name; write `{{roll::d20}}` in a lore entry and fate takes a hand. They work almost everywhere you can type text that ends up in a prompt."
weight = 12

[extra]
group = "Participants and prompts"
+++

## The macros {#reference}

| Macro | What it gives you | Example |
|---|---|---|
| `{{player}}` | The chat's Player name. | `{{player}} enters the hall.` |
| `{{narrator}}` | The chat's Narrator name. | `Write {{narrator}}'s next reply.` |
| `{{random::a::b}}` | One item from the list, chosen fresh every time the text is expanded. Items can also be separated by commas after a single colon. | `{{random::coffee::tea::cocoa}}`, `{{random:rain,fog,snow}}` |
| `{{roll::formula}}` | Dice. `2d6+3` rolls two six-sided dice and adds three; `d6` is one die; a bare number such as `20` is one die with that many sides. A formula Ashyo cannot read gives nothing and leaves a warning in the log. | `{{roll::2d6+3}}`, `{{roll::20}}`, `{{roll::d6}}` |
| `{{newline}}` | A line break. `{{newline::N}}` gives N of them. | `{{newline::2}}` |
| `{{trim}}` | Nothing, but it eats the line breaks on both sides of itself. Use it to pull two lines together when a template puts a break between them. | A `{{trim}}` at the end of a line joins the next line onto it. |

## How macros are read {#rules}

- **Names are forgiving.** Case and surrounding spaces do not matter: `{{ Player }}` and `{{NARRATOR}}` both work.
- **Arguments follow the name** after a space, a single colon or a double colon. Several arguments are separated by `::`, as in `{{random::a::b}}`. With a single colon the whole rest is one argument and splits on commas, as in `{{random:a,b}}`; write `\,` for a comma that belongs to an item. Items are trimmed either way.
- **Macros nest** and expand from the inside out, so `{{random::{{player}}::{{narrator}}}}` picks one of the two names.
- **Three braces are not a macro.** A run of three opening braces treats the first as plain text, so `{{{narrator}}}` gives the Narrator's name wrapped in single braces.
- **Unknown macros stay as written.** `{{foo}}` reaches the model untouched, and so does a macro left unclosed. That includes SillyTavern's `{{user}}` and `{{char}}`, which Ashyo writes as `{{player}}` and `{{narrator}}`. A known macro given arguments it does not take, such as `{{player::x}}`, is also left as written, with a warning in the log.
- **Random is fresh.** `{{random}}` is drawn anew on every generation.
- **Dice formulas** are `NdS`, `dS` or `S`, optionally followed by `+M` or `-M`. The count and the sides must be whole numbers above zero.

## Where macros work {#where}

Macros are expanded in every piece of text that becomes part of a prompt:

- The system prompt.
- Lore entry keys, which are expanded before matching, and lore entry content.
- Messages you send. These are expanded as they are sent and stored that way, so the transcript shows the result rather than the macro.

They are never expanded in instruct template sequences, in stop strings or in sampler values, where a pair of braces means exactly what it says.
