+++
title = "Troubleshooting"
description = "When something goes wrong, Ashyo tells you in a sentence. It shows in red on the [notice line](@/screen.md#notice-line) above the composer, or in an open box's footer when it comes from something you did in that box, and a failure at startup is printed on the terminal before Ashyo exits. This page collects those sentences by the situation you are in, says what each one means, and what to do about it."
weight = 17

[extra]
group = "Reference"
+++

## Ashyo will not start {#startup}

A problem before the screen opens prints one line to the terminal starting with "ashyo: " and exits with status 1. When several things went wrong in a row, the causes follow one another after "; caused by: ".

| Message | Meaning | What to do |
|---|---|---|
| "Another copy of Ashyo is already running." | Only one Ashyo may use the config and data folders at a time. | Switch to the copy that is open, or quit it. A copy that crashed releases the lock as soon as its process is gone. |
| "ashyo: unknown option …" | The only option is `--version`; anything else is refused. Exits with status 2. | Start Ashyo with no arguments. |
| "neither XDG_CONFIG_HOME nor HOME is set" or "neither XDG_DATA_HOME nor HOME is set" | Ashyo cannot work out where your files live. | Make sure `HOME` is set in the environment you launch from. A relative XDG path is ignored. |
| "config file …: …", "config file is not valid JSON: …", "invalid value for config field at …", "missing required config key at …", "duplicate config name … at …", "duplicate lore entry uid … at …", "unknown config key at …" | The settings file could not be read. Each message names the JSON path of the problem. | Fix the file by hand at the path named, or move it aside to start from defaults. Ashyo never repairs or rewrites a file it cannot read. See [the config file](@/files.md#config-file). |
| "…/auth.json: the credentials file must be a regular file, not a symlink" or "…: permissions NNNN expose credentials; require 0600" | Ashyo refuses credentials other people on the machine could read. | Run `chmod 600` on the file, or replace a symlink with the real file. See [auth.json](@/files.md#auth). |
| "…/ashyo.log: …" | The log file could not be opened, and logging is not off. | Fix the folder's permissions or free disk space. With **Log level** set to off, Ashyo starts without the file. |
| A red "Terminal too small" in the middle of the screen | The window is under 80 columns by 24 rows; input is held until it grows. | Enlarge the terminal or shrink its font. |

On the very first start there is no config file, so Settings opens on the **Connection** tab with "Set up a connection to start chatting." That is not an error; see [First run](@/_index.md#first-run). Ashyo also quits gracefully and saves every chat on SIGHUP and SIGTERM, so closing the terminal window loses nothing.

## Cannot reach the model {#connecting}

Connection trouble shows on the notice line when a send fails, and as "Disconnected — " and the reason on the **Connection** row of the Settings' **Connection** tab after a test. Where a message names an address, it is the host and port Ashyo tried.

| Message | Meaning | What to do |
|---|---|---|
| "Connection refused." | Something answered at the address, but nothing is listening on that port. | Start KoboldCPP or llama.cpp, or check the **Port**, then send again. |
| "… did not accept a connection within N seconds" | No answer at all within the connect timeout. | Check the **Address** and any firewall. Raise `connect_timeout` in the config file for slow networks, see [Timeouts and proxies](@/connections.md#network). |
| "Cannot resolve host …" or "Host unreachable." | The name does not resolve, or the network cannot route to it. | Check the spelling of the host and your network, then press <kbd>Enter</kbd> on the **Connection** row to test. |
| "HTTP request timed out." | The server accepted the request but sent nothing for the whole read timeout. | A big local model may need longer before its first token: raise `read_timeout` in the config file. |
| "Invalid URL …", "Not a valid URL.", "Base URL is required." | The OpenAI-compatible **Base URL** is missing or malformed. | Give a full address starting with http:// or https:// and naming a host. |
| "Choose a connection provider first." | The chat has no provider, so there is nothing to send to. | Pick one under **Route** on the Connection tab. |
| "API key is required." | OpenRouter needs a key and the chosen account holds none. | Add an account with your key, see [Accounts and credentials](@/connections.md#accounts). |
| "… has no account named …" | The chat names an account that is missing or has been deleted. | Choose an account on the **Account** row. |
| "Model listing failed.", "Model provider listing failed.", "Model detection failed.", "Context window detection failed.", "Token count failed.", "Abort failed." | A background request to the server failed; these appear on the notice line, or in the footer of the box that asked for it, and most are harmless. | Check the connection. A failed token count only means Ashyo estimates instead; a failed abort only means the server finishes a stopped reply on its own. |
| "Model picker is not available for provider …" | KoboldCPP has no model list to show. | Nothing; it serves the model it loaded. |
| "{provider} answered {status} with no readable error." | The server returned an HTTP error without a message Ashyo could show. | Look at the server's own log, and at the [log viewer](@/files.md#log-viewer) for the status. |

## A reply fails or will not start {#generating}

While waiting, the streaming card says "Waiting for model… (Ns)" after 3 seconds, "Still waiting for first response… (Ns)" from 8 and "Provider is taking unusually long… (Ns)" from 30. That is patience, not failure; press <kbd>Ctrl+Q</kbd> if you would rather stop. A stopped reply keeps whatever text had arrived, and a reply that produced nothing is discarded without a trace.

| Message | Meaning | What to do |
|---|---|---|
| A red reason on the notice line after you send | The generation failed; the reason is the provider's or one of the sentences on this page. Nothing is added to the transcript. | Read the reason, then swipe with <kbd>→</kbd> or send again. A desktop notification "Generation failed in &lt;chat>: &lt;reason>" is sent when **Reply alert** is **Always**, or **When unfocused** while your terminal window does not have focus, also for a chat you have switched away from, whose failure otherwise only goes to the log. |
| "The response was cut off." | The server closed the stream mid-reply. | Check the server; what arrived is kept. |
| "The response was not valid text." or "Failed to decode JSON: …" | The server sent something Ashyo could not read. | Make sure the **Base URL** points at an OpenAI-style API and not a web page. |
| "HTTP transport error: …" | The network connection broke. | Retry once the network is back. |
| "The request was canceled." | You stopped it, or the chat closed. | Nothing. |
| "Streaming in progress." or "Cannot close chat while streaming is in progress." | The chat is busy generating. | Wait, or press <kbd>Ctrl+Q</kbd> to stop the reply first. |
| "The chat is still loading.", "Chat is still opening.", "Chat is still saving." | A long chat is still being read or written. | Wait for the notice line's "loading …" to clear; the command you typed stays in the composer. |
| "the fork is still opening" | A `/fork` copy is still being made, and until it shows, the chat takes no changes and no switch of chats. | Wait for the copy to show; your text stays in the composer. |
| "This turn holds the most messages it can." | A turn has reached 65,535 messages. | Delete the reply, which takes every message of its turn with it. See [Deleting messages](@/transcript.md#deleting). |
| "Chat not found." or "Chat not loaded." | The chat was closed or deleted out from under the action. | Reopen it from the picker. |
| "The … panicked." | A background task crashed. Ashyo keeps running. | Retry the action and check the [log viewer](@/files.md#log-viewer); the log has the details. |

## The prompt does not fit {#context}

| Message | Meaning | What to do |
|---|---|---|
| "The provider's context window is unknown and could not be retrieved. Test the connection or set a context size." | Ashyo needs to know the model's window to plan the prompt, and the provider did not say. | Press <kbd>Enter</kbd> on the **Connection** row to test, or type a **Context size** on the Connection tab. See [Context size](@/connections.md#context-size). |
| "The prompt does not fit the context budget: X tokens against the Y that fit. The system prompt and the last player message are never evicted, so raise the context size, lower the generation reserve, or shorten them." | Even with every old message dropped, the fixed parts of the prompt plus your message are bigger than the budget. | Lower **Max length** or **Max tokens** (the reserve), raise the context size if the model allows, or trim the system prompt and the lore budget. See [Context and budget](@/context.md#eviction). |
| The server's own "context length" or "too long" error | The model's real window was smaller than the estimate assumed. | Ashyo trims and resends once by itself. If it still fails, set a smaller **Context size** by hand. |

If replies seem to forget early events, the chat has simply grown past the window. The context marker, a row of hyphens across the transcript in the warning color, shows where the model's view began, and a reply's [itemization](@/context.md#itemization) lists exactly what was dropped. Lore books are the tool for keeping facts alive past that point, see [Lore books](@/lore.md).

## Files, saving and imports {#files}

| Message | Meaning | What to do |
|---|---|---|
| "Could not save &lt;chat>: …" | Writing the chat file failed. Nothing is lost: the changes stay in memory and Ashyo retries every few seconds. | Free disk space or fix permissions on the chats folder, then keep working; the next retry succeeds. The message shows once per failure. |
| "Could not load &lt;chat>: …" | The chat file could not be read, and the chat closes. | Check the file named; see below for version and integrity messages. |
| "chat … has format version N, not the M this app reads" | The file was written by a different version of Ashyo. | Open it with the version that wrote it. |
| "… is not valid" | The chat file failed an integrity check on opening. | Restore it from a backup; the file is not modified. |
| "Not a transcript Ashyo can read." or "No file at …" | The file you tried to import is not a ShareGPT transcript, or is gone. | See [Importing transcripts](@/import-export.md#import-transcripts) for the formats that work. |
| "Not a valid item file." | The file is not an Ashyo item file, the only kind the Library imports. | Import a file Ashyo exported; see [How Ashyo recognizes a file](@/import-export.md#how-files-are-recognized). |
| "Cannot write &lt;path>: …" or "Cannot open &lt;dir>: …" in red in the file dialog | An export could not be written, or a folder could not be listed. | Pick a folder you can write to; the dialog remembers the folder you were in for next time. |
| "Name is required.", "Name already exists.", "Cannot delete the default …", "Cannot rename the built-in …" | Library names must be unique and non-blank, the three default items cannot be deleted, and built-in items cannot be renamed. | Choose another name, or **Save as** a copy of a built-in to change it freely. |

### A field refuses a value {#validation}

Settings rows check what you type before saving it. The refusal appears in red under the field and names the row: "{Field} is required.", "{Field} must be one of: …", "{Field} must be true or false.", "{Field} must be an integer." or "must be a number.", "{Field} must be between X and Y.", "{Field} must be X or higher." or "X or lower.", "{Field} must be a JSON object.", "Invalid value for {Field}.", "Invalid JSON: …" and ""x" is not a number." Each row's note shows its limits as "min X · max Y · step Z". Commands have their own refusals above the composer: a usage line such as "usage: /model" when a command gets an argument it does not take, and "no message #N; the chat has K messages" for a number out of range.

## Copy and paste {#clipboard}

Copying never needs a helper program: Ashyo hands the text to your terminal, which puts it on the clipboard, and this works over SSH when the terminal allows it. The status bar confirms with "copied". If nothing lands on the clipboard, the terminal is blocking that feature; most terminals have a setting to allow it.

Pasting is the other way around. <kbd>Ctrl+V</kbd> asks the system for the clipboard through `pbpaste`, `wl-paste`, `xclip`, `xsel` or `termux-clipboard-get`, whichever is installed, and finally asks the terminal itself. If <kbd>Ctrl+V</kbd> pastes nothing where it should, look in the [log viewer](@/files.md#log-viewer) for a warning: "No clipboard tool is installed." means none of those programs was found, a warning that the program gave no clipboard within 2 seconds means the application holding the clipboard never answered it, and any other text is the program's own error. Copying the text again usually gives the clipboard a new owner that answers.

Install your desktop's clipboard tool (wl-clipboard on Wayland, xclip or xsel on X11), or simply use your terminal's own paste shortcut, which Ashyo accepts wherever text can be typed. <kbd>Ctrl+V</kbd> pastes only into the composer, a message you are editing in place, the full-screen text editor and a value edited in place in Settings or the Library.

## Known limitations {#limitations}

- **No proxies.** Ashyo connects to every server directly and ignores the proxy environment variables.
- **An unbalanced asterisk is shown as typed.** A finished reply with a stray `*` is not italicized or corrected.
- **Code inside a list item renders wrongly.** A fenced code block nested in a bullet point is not drawn correctly by the markdown renderer.

## When the message is not enough {#logs}

Everything Ashyo does is written to `ashyo.log` in the data folder at the level set by the **Log level** row on the **General** tab of Settings: info by default, debug or trace when you are chasing a problem, off to record nothing. Open the [log viewer](@/files.md#log-viewer) with `/log` to read this run's records as they are made, without leaving Ashyo. Refusals you could have corrected are logged at info; real failures at error, with the provider's full answer where there was one. See [Files and logs](@/files.md#log-level).
