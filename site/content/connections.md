+++
title = "Connections"
description = "Ashyo does not run a model itself. It talks to one: a server on your own machine or a hosted API. A connection is the handful of settings that say which service that is, how to reach it, who you are to it and which model to ask for. This page walks through setting one up and then explains each provider in turn."
weight = 1

[extra]
group = "Start here"
+++

## How a connection is set up {#how-it-works}

Everything about a connection lives on the **Connection** tab of Settings (`/settings`). The tab shows only the rows the chosen provider actually uses, plus the few every provider shares, so it changes shape when you switch providers. From top to bottom you will find:

- **Preset.** A saved connection to start from, listed as "name · provider · protocol", or **None**. It reads "No saved presets." until you save one. See [Presets](#presets).
- **Provider** and **Protocol**, under **Route**. Which service you are talking to (it reads "No provider selected" until you choose) and whether you talk to it with **Chat Completions** or **Text Completions**. The protocol list only offers what the provider supports.
- **Address**, **Port** and **Base URL**, under **Endpoint**. Local servers take an address and a port (1–65535). The OpenAI-compatible provider takes a base URL instead, which must start with http or https and name a host. Hosted services show none of these.
- **Account** and a credential row, under **Authentication**. Which of your saved accounts to use, then the **API key** it holds. Every provider shows this section, and only OpenRouter refuses to send without a key. See [Accounts and credentials](#accounts).
- **Model.** A searchable list of what the service offers. See [Choosing a model](#model).
- **Extra request fields.** A JSON object merged into every request, for servers that take options Ashyo has no row for. Only llama.cpp and OpenAI-compatible servers show it.
- **Model providers**, **Model quantizations** and **Allow fallback providers**, under **Routing**. OpenRouter only. See [OpenRouter](#openrouter).
- **Context size** and **Auto-update on connect**. How many tokens the model can read at once. See [Context size](#context-size).
- **Connection**, under **Test**. Press <kbd>Enter</kbd> on it to try the connection. See [Testing the connection](#test).

With a chat open, the tab edits that chat's connection and the header counts your unsaved changes ("No unsaved changes." or "3 unsaved changes."). With no chat open it edits the defaults every new chat starts from. A row you changed away from its preset is marked with "∗ " and offers a **Reset** action. The whole mechanism is explained in [Settings and presets](@/settings.md#how-settings-work).

## The four providers {#providers}

| Provider | What it is | Protocols | Needs |
|---|---|---|---|
| **KoboldCPP** (default) | A model server you run yourself | Text Completions | Address and port |
| **llama.cpp** | The llama.cpp server you run yourself | Text Completions | Address and port |
| **OpenAI-compatible** | Any server speaking the OpenAI API, local or hosted | Chat and Text Completions | Base URL, often an API key |
| **OpenRouter** | A hosted gateway to many models | Chat Completions | An API key |

The providers are built in. You cannot add your own, but the OpenAI-compatible provider covers most servers that are not on the list.

## Chat Completions and Text Completions {#protocols}

There are two ways to hand a model a conversation, and the protocol row picks which one Ashyo uses.

With **Chat Completions**, Ashyo sends a list of messages, each tagged as system, user or assistant, and the server wraps them in the model's own format. It is the simpler choice and the only one hosted services offer. How Ashyo arranges the list is described under [Prompt building](@/prompt.md#chat-completions).

With **Text Completions**, Ashyo builds the entire prompt as one piece of text and the server continues it. You control the wrapping yourself through an [instruct template](@/prompt.md#instruct-template), which is why this protocol has a far longer list of [samplers](@/samplers.md#text-completions). Both local servers speak it.

<div class="callout">
<span class="label">Tip</span>

Samplers belong to a protocol, not a provider. Switching between Chat and Text Completions switches which sampler preset applies, and the **Samplers** tab only appears once a protocol is set.

</div>

## KoboldCPP {#koboldcpp}

The default provider. KoboldCPP serves one model at a time from your own machine, so the connection is just an **Address** and **Port**, defaulting to 127.0.0.1 and 5001, with no encryption. There is no model row: Ashyo asks the server what it has loaded and stamps that name on every reply.

KoboldCPP is also the provider Ashyo knows best. The server reports its true maximum context length, so [context size](#context-size) fills itself in, and it counts tokens exactly, so prompt estimates carry no safety margin. Every text-completions sampler is sent under the name KoboldCPP expects, and stopping a reply tells the server to abort generation rather than just closing the connection.

## llama.cpp {#llamacpp}

The llama.cpp server, reached by **Address** and **Port** with defaults of 127.0.0.1 and 8080. It speaks Text Completions through its OpenAI-style endpoint, so it shares most of its behavior with the [OpenAI-compatible](#openai-compatible) provider, including the sampler translation described under [What gets sent](@/samplers.md#sent).

The **Model** list shows a "Loaded model" entry above whatever the server lists. You can leave the row empty: the reply is then stamped with the first model the server names. The context size is read from the server's own settings, and tokens are counted exactly, so there is no estimate margin here either. **Extra request fields** let you pass server options Ashyo has no row for.

## OpenAI-compatible {#openai-compatible}

For any server that speaks the OpenAI API, from a local program to a hosted service. There is no default address: you give a **Base URL** such as `http://127.0.0.1:1234/v1`, and it must start with http or https and name a host. The provider offers both protocols, lists models from the server, and shows an **Extra request fields** row.

- **Model.** Pick one from the server's list, or type any name; the list offers your text as "Use &lt;text>". The model is only included in requests when you set one, since many local servers ignore it.
- **Extra request fields.** A JSON object merged into every request last, so a key you set here overrides what Ashyo would have generated. Setting a key to `null` removes it from the request entirely.
- **API key.** Many servers need none. If yours does, add an account and paste the key; it goes out as a bearer token.

Because a generic server cannot be asked how it tokenizes, Ashyo estimates prompt sizes itself and keeps a 500-token margin in reserve, see [Token estimation](@/context.md#estimation). When the server reports that the prompt was too long, Ashyo trims and resends once. Error messages come from the server as it phrases them.

## OpenRouter {#openrouter}

A hosted gateway that routes one request to many underlying model hosts. It is Chat Completions only, always over an encrypted connection, and it is the one provider that insists on a key: a send without one fails with "API key is required." Create a key on the OpenRouter site, then save it under an [account](#accounts).

- **Model.** OpenRouter's full catalog with display names, prices and context lengths. OpenRouter's aliases, whose ids start with `~` such as `~z-ai/glm-latest`, are listed as well as the models they point at, and an alias that points at no model is left out. A price reads as dollars per million input tokens and per million output tokens, such as "$3/$15 per M" left of the context, or "free" for a free model; a router such as Auto Router shows none, since its cost depends on the model it picks. In a list too narrow for both, such as the **Model** row in an 80-column window, the context is left out and the price takes its place.
- **Model providers.** The hosts OpenRouter tries first, in the order listed, one per line, picked from the live list as "name · id". Each entry gets a "Remove &lt;id>" action. Empty means "Any provider", and OpenRouter picks the host.
- **Model quantizations.** A multi-select of the quantizations you accept: int4, int8, fp4, mxfp4, nvfp4, fp6, fp8, mxfp8, fp16, bf16, fp32 and unknown.
- **Allow fallback providers.** On by default. When none of your listed hosts can serve the request, OpenRouter goes on to its other hosts. Turned off, the request stays with your listed hosts, and with none listed it goes only to the host OpenRouter would try first.

The chat-completions **Reasoning effort** sampler is passed through, and setting it to "none" turns reasoning off for the request. OpenRouter's own context-compression plugin is switched off on every request so Ashyo stays in charge of what the model reads. If OpenRouter rejects a request for a real model, Ashyo treats that as a context overflow and replans once.

## Accounts and credentials {#accounts}

Credentials are kept apart from settings in `auth.json`, grouped by provider as named accounts. A connection preset or a chat names an account; the account holds the key. That way a preset you export never carries a secret, and several presets can share one key.

The **Account** row opens a list of the provider's accounts plus **None** and **Add account…**. Account names can be anything non-blank and unique; extra spaces are collapsed. An existing account row offers **Rename account** and **Delete account**, the latter warning that "Presets and chats using this account will have none." Renaming or deleting carries through to every preset, the defaults and every open chat. A chat that is not open is left naming the old account and opens with none. With no account chosen the credential row reads **None** with the note "No account is chosen; choose or add one to hold a credential."

### API keys {#api-keys}

Whatever the provider, the credential row is **API key**, reading "Saved key" or "No key". Press <kbd>Enter</kbd> and paste the key; it is typed hidden and saved straight to the account. A blank key removes it, as the row's note says. Removing the last account of a provider removes that provider's section from the file. The file holding your keys must be readable by you alone; Ashyo refuses to read it otherwise, and says so when it needs the keys, see [auth.json](@/files.md#auth).

## Choosing a model {#model}

The **Model** row opens a list fetched from the service. Type to filter it by id or name, press <kbd>Esc</kbd> to clear the filter, and <kbd>Enter</kbd> to choose. The list opens on the current model and reads "Loading models…" while it fetches and "No models." when the service has none. If fetching fails, the reason shows in the [footer](@/screen.md#boxes) of the box you are editing in, right above the keys; for an OpenAI-compatible server, where you can type a model instead, it shows as a note in the list and the list stays open. For providers that accept any name, your typed text is offered as "Use &lt;text>".

You can also switch a chat's model without opening Settings: press <kbd>Alt+M</kbd> on an empty composer or type `/model` to open the [model dialog](@/composer.md#model-dock). It offers only the models the service lists, and a failed fetch closes it with the reason on the notice line, so a model an OpenAI-compatible server does not list is set by typing its id on the **Model** row.

## Context size {#context-size}

The context size is the number of tokens the model can read in one request, and it is the ceiling every prompt is planned against, see [Context and budget](@/context.md#budget). The row is unset by default. When it is unset, or when **Auto-update on connect** is on, Ashyo asks the provider for the model's maximum whenever a chat opens or a connection is tested, and saves the answer into the chat. Set the row by hand when you want a smaller window than the model allows, or when the provider cannot report one.

If no size is known at all when you send, the send is refused: "The provider's context window is unknown and could not be retrieved. Test the connection or set a context size."

## Testing the connection {#test}

At the bottom of the tab, under **Test**, the **Connection** row runs a test when you press <kbd>Enter</kbd> and shows how it went. The test first checks that credentials are in place, then sends "Reply with OK." asking for a single token, and finally refreshes what Ashyo knows about the service, including the context size. The row reads "Connecting" while it runs, then "Connected" in green or "Disconnected — " followed by the reason. Until you test it reads "Not tested", and a change on the Connection, Samplers, Prompt or Lore tab brings that back. Such a change also cancels a running test, unless it is to **Context size**, which the test itself may fill in.

Every request tries the server afresh and fails with a plain reason when it cannot get through: "Connection refused.", "Cannot resolve host …", "Host unreachable.", or "… did not accept a connection within N seconds." when nothing answers in time. A reply and the connection test wait up to the connect timeout for the server to answer; every other request, such as a model list or a token count, waits 3 seconds. A server that connects but then sends nothing for the read timeout is cut off with "HTTP request timed out." What to do about each is in [Troubleshooting](@/troubleshooting.md#connecting).

## Timeouts and proxies {#network}

Two limits are not on any screen but can be edited in the config file under `backend`: `connect_timeout`, how long a reply or the connection test waits for a server to accept a connection (30 seconds by default), and `read_timeout`, how long a request may go without sending anything (300 seconds). Raise the second for slow local models that think for minutes before the first token. See [the config file](@/files.md#config-file).

Encrypted connections are used wherever the address says https. Ashyo always connects to the server directly: it ignores the proxy environment variables, so it cannot reach a model through a proxy.

## Connection presets {#presets}

A connection you want to reuse is saved as a preset. With the tab filled in, press <kbd>Tab</kbd> on the **Preset** row for **Save** (into the selected preset), **Save as** (a new preset, named "Untitled" until you change it), **Rename** and **Delete**; the status bar confirms with "saved preset". Presets are also edited directly on the [Library](@/library.md#connection-presets)'s **Connection presets** tab, where a preset shows its **Route** plus its provider's field groups with unset fields showing their defaults.

A preset stores only the fields its provider uses, along with its name, provider, protocol, account and context settings. Changing a preset's provider clears its account. Choosing a preset or a provider in a chat clears that chat's connection overrides, and a chat's empty connection fields fall back to the provider's defaults. Renaming a preset follows through to every open chat using it; deleting one leaves those chats with no preset selected. A chat that is not open opens with no preset selected once its preset has been renamed or deleted. An exported preset leaves out its account, see [Ashyo item files](@/import-export.md#ashyo-items).
