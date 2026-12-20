+++
title = "Welcome"
description = "Ashyo is a terminal app for roleplaying and chatting with language models. You bring a model, whether that is a server running on your own machine or a hosted account, and Ashyo gives you lore books, replies you can swipe and full control over the prompt. Everything lives in your terminal and everything is saved on your disk."
sort_by = "weight"

[extra]
group = "Start here"
heading = "Welcome to Ashyo"
+++

## What Ashyo is {#what-is-ashyo}

The shape of it is simple: pick who you are, start a chat, and shape what the model sees with lore books, templates and samplers. Ashyo does all of it in a terminal window, with no browser and no server of its own to run.

- **The Player and the Narrator.** The Player is the name you speak under, and the Narrator is the name the model tells the story under. See [Participants](@/settings.md#participants).
- **Lore books.** Facts that enter the prompt only when the conversation touches them, with keys, recursion, timed effects and a budget so they never crowd out the chat. See [Lore books](@/lore.md).
- **Swiping.** Swipe a reply to generate a new message for its turn, keeping the old one. See [Swiping](@/swipes.md).
- **Forking.** Copy a chat into a new one to try another direction while the original stays as it was. See [Forking a chat](@/chats.md#forking).
- **The prompt is yours.** System prompts, context templates, instruct templates and samplers are all presets you can switch per chat. A built-in inspector shows you the exact prompt before it leaves. See [Prompt building](@/prompt.md) and [Context and budget](@/context.md).
- **Your files stay with you.** Chats are single files on your disk, settings are one JSON file, and nothing is sent anywhere except to the model you chose. See [Files and logs](@/files.md).
- **Files in and out.** Share Library items as Ashyo item files, export chats as Markdown or ShareGPT, and bring ShareGPT transcripts in as new chats. See [Import and export](@/import-export.md).

## What you need {#requirements}

- A Linux machine on x86_64 and a terminal window at least 24 columns by 12 rows. Ashyo uses the mouse when your terminal offers it, but every action has a key.
- A model to talk to. Ashyo connects to **KoboldCPP** or **llama.cpp** running on your own machine, to any **OpenAI-compatible** server, or to **OpenRouter** with an API key. See [Connections](@/connections.md).
- Optional helpers: a clipboard tool such as `wl-paste`, `xclip` or `xsel` for pasting with <kbd>Ctrl+V</kbd> (copying needs nothing, it works over the terminal itself, even through SSH), and `notify-send` for a desktop notification when a reply arrives.

## Install {#install}

Ashyo is built from source with the Rust toolchain. The build targets static musl, so the result is one file that runs on any x86_64 Linux machine with nothing else installed. You need `rustup` with the musl target added, plus the `musl-gcc` wrapper from your distribution's musl package.

```ashyo-terminal
$ rustup target add x86_64-unknown-linux-musl
$ git clone https://github.com/AshySoft/ashyo
$ cd ashyo
$ cargo build --release
```

The binary lands at `target/x86_64-unknown-linux-musl/release/ashyo`. Copy it somewhere on your `PATH` and check it runs:

```ashyo-terminal
$ ashyo --version
ashyo 0.1.0 (c90343a8)
```

That is the only command line option. Anything else, `--help` included, is refused with "ashyo: unknown option". Everything happens inside the app.

## First run: connect a model {#first-run}

Start Ashyo with no arguments. Because there is no configuration yet, it opens Settings on the **Connection** tab and tells you to "Set up a connection to start chatting." The rows you fill in here become the defaults for every new chat.

```ashyo-terminal
$ ashyo
```

1. Move to **Provider** and press <kbd>Enter</kbd>. Pick the kind of server or service you are using. KoboldCPP is the default.
2. Fill in how to reach it. Local servers want an **Address** and **Port** (KoboldCPP defaults to 127.0.0.1:5001, llama.cpp to 127.0.0.1:8080). An OpenAI-compatible server wants a **Base URL**. OpenRouter needs nothing here.
3. If the service needs credentials, pick an **Account** and paste your **API key**. OpenRouter always needs one; leave it unset for a server that takes none.
4. Choose a **Model** where the provider has one. Ashyo lists what the server offers. KoboldCPP has no model row at all, since it serves whatever it has loaded, and llama.cpp uses its loaded model when you leave the row empty.
5. Press <kbd>Enter</kbd> on the **Connection** row under **Test**. It reads "Connecting", then "Connected", or "Disconnected" with the reason.

Press <kbd>Esc</kbd> to leave Settings. You land in the chat picker, which is empty for now. The details of every provider, including the two protocols and what context size means, are in [Connections](@/connections.md).

<div class="callout">
<span class="label">Tip</span>

You can come back to Settings any time with `/settings` or <kbd>Ctrl+S</kbd>. With a chat open, the Settings screen edits that chat; with no chat open it edits the defaults new chats start from. See [Settings and presets](@/settings.md).

</div>

## Your first chat {#first-chat}

Press <kbd>Alt+N</kbd> in the empty picker, or close it with <kbd>Esc</kbd>, type `/new` in the composer and press <kbd>Enter</kbd>. A fresh chat opens with your messages named **Player**, and the model replies as the **Narrator**. Type a message and press <kbd>Enter</kbd> to send it. The reply streams in under your message, and while it does the status bar shows a sweeping scanner and how long it has been generating.

A few things to try straight away:

- Press <kbd>←</kbd> or <kbd>→</kbd> on an empty composer to swipe the last reply. <kbd>→</kbd> past the turn's last message generates a new message for the turn.
- Press <kbd>Ctrl+Q</kbd> while a reply is generating to stop it. Whatever arrived so far is kept.
- Press <kbd>Ctrl+↑</kbd> to move into the transcript, then <kbd>↑</kbd> and <kbd>↓</kbd> to mark a message, <kbd>Ctrl+C</kbd> to copy it, <kbd>Delete</kbd> to delete it, <kbd>e</kbd> to edit it and <kbd>h</kbd> to hide it from the model.
- Type `/` at the start of the composer to see every command with a one-line description. The list narrows as you type.
- Press <kbd>Alt+C</kbd> to open the chat picker, and `/rename My first chat` to give the chat a name.

To give the model a story to tell, write its people and places into the system prompt on the **Prompt** tab of [Settings](@/settings.md#prompt), or into a [lore book](@/lore.md). When you are done, `/quit` saves everything and leaves.

## Where things live {#where-things-live}

Ashyo follows the XDG base directories. The paths below are the defaults when `XDG_CONFIG_HOME` and `XDG_DATA_HOME` are unset.

| What | Path |
|---|---|
| Settings and library | `~/.config/ashyo/ashyo.json` |
| Chats, one file each | `~/.local/share/ashyo/chats/` |
| Accounts and keys | `~/.local/share/ashyo/auth.json` |
| Log file | `~/.local/share/ashyo/ashyo.log` |

More about each file, including what is safe to edit by hand, in [Files and logs](@/files.md).

## What Ashyo leaves out {#what-ashyo-leaves-out}

A few things are decisions rather than gaps. Ashyo has no image generation, no text-to-speech and no browser interface. Today a chat is one Player and one Narrator. Keybindings are fixed; there is no keymap to configure. Only one copy runs at a time: a second start is refused with "Another copy of Ashyo is already running."
