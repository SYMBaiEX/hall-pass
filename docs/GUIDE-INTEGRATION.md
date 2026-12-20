# Guide chat on desktop

Open **Settings → Chat → ChatGPT via Codex** or click the provider in the composer. Hall Pass uses your installed Codex app server and checks for an existing ChatGPT session. If needed, select **Sign in with ChatGPT** and finish in the browser. A fresh profile starts on device. Switching back to **On device** closes the Guide connection and leaves your shared Codex login alone.

The first ChatGPT model is **GPT-6 Luna** (`gpt-6-luna`). Reasoning starts at the model’s advertised default. Choose another model or effort in Chat settings. When the selected model is unavailable, Hall Pass waits for a choice. Use **Refresh** to check the account and reload available models. The profile saves the provider, model and effort in `guide-provider.json`. The Codex client manages authentication.

Press Enter to send or Shift+Enter for another line. Stop interrupts generation. Failed requests offer Retry. The floating chat shares the Guide page’s current conversation. Each companion has a distinct teaching style and separate history. Try asking “Find a loop lesson and let me open it” or “How close am I to my weekly goal?”

## Choosing a provider on Mac

Open **Settings → Chat** to see detected installations. The provider menu includes **On device** and ChatGPT via Codex. When Hall Pass finds Ollama or LM Studio, it also offers that server. Reopen Chat settings after installing an app. Hall Pass can recognize Claude and OpenCode installations, but it has no chat connection for them.

Start the selected server and choose **Refresh** to query its model list. Choose a chat model in **Model**. The **Reasoning effort** menu appears only when a model advertises supported levels. Hall Pass connects to Ollama on `127.0.0.1:11434` and LM Studio on `127.0.0.1:1234`. Both use `/v1/models` and streaming `/v1/chat/completions`. Hall Pass never starts either server or downloads models.

The server receives your message and up to three recent exchanges from this conversation with the same provider. Its configuration determines where inference happens. Automatic lesson and progress tools require Codex. Choose **On device** for the built-in offline replies.

## Reading and revisiting a chat

Short conversations sit above the composer. Wisp follows incoming text until you scroll up. Use the down arrow beside Send to return to the latest reply. The transcript initially shows up to 50 exchanges. **Show earlier messages** loads the previous batch above the current exchanges.

A [recommended lesson](screens/guide-recommendation.png) opens directly from the reply. The card stays with that exchange when you switch chats. Hall Pass rechecks saved destinations against the installed catalog. A suggested follow-up or the pencil beside a reply adds text to your draft so you can edit it before sending. If you open a lesson and come back with a draft, the composer regains keyboard focus. The gear beside the conversation title changes the companion. The model control in the composer opens Chat settings.

## Context and access

- The [Codex adapter](../src/ui/wisp/chat/agent/codex.rs) uses the [Codex App Server](https://learn.chatgpt.com/docs/app-server) over stdio. It starts an ephemeral thread on the first request and reuses it while that conversation stays active. Follow-ups send the new message, nickname and location. The location is a page label or lesson ID. In Guide, a single recommended lesson can supply the conversation topic across restarts. An open lesson always takes priority in the floating chat. Codex manages the model’s running context and caching.
- After a restart or conversation change, the first request can include up to three completed AI exchanges from that chat. Excerpts are capped at 240 question characters and 480 answer characters each. Local scripted messages, stopped replies, editor contents, notes, solutions and unrelated threads are excluded. Text the learner types or pastes into chat is sent as written.
- [Hall Pass tools](../src/ui/wisp/chat/agent/tools.rs) fetch progress, recommended lessons, up to six search results, or a specific assignment and hint. The guide can offer navigation and study goal controls. The learner activates the controls. The model cannot submit work, grade an exercise or install a module through these tools.
- The adapter uses a temporary working directory, read-only sandbox and no execution environments. It disables shell, web search, plugins and external MCP integrations for the guide. It checks the effective MCP registrations before sending a turn. Unsupported server requests are rejected. A session requires a recent Codex build with experimental dynamic tools. Set `HALL_PASS_OFFLINE=1` to restrict the release app to scripted replies.
- Local deletion removes a conversation from Hall Pass. It does not delete information already shared with a provider.

## Adding a harness

Implement [Harness](../src/ui/wisp/chat/agent/engine.rs) and register a factory in [BACKENDS](../src/ui/wisp/chat/agent/mod.rs). The worker receives connection or message jobs. Its channel carries status, incremental or replacement text, tool requests and a final outcome. Reconcile final text by item and scope events to the active thread and turn. Observe cancellation and release the provider when the channel closes. Keep transport credentials and identifiers inside the adapter. [The test adapter](../src/ui/wisp/chat/agent/fixture.rs) exercises the same UI without network access.

## Verification

Run `HALL_PASS_CHAT_TEST=1 bash scripts/smoke.sh wisp` for the offline [composer and action test](screens/guide-agent.png). The screenshot uses a deterministic demo response. Run `bash scripts/smoke.sh wisp` for the standard companion suite.

The opt-in command `cargo test --release --locked --bin hall-pass live_codex_conversation -- --ignored --nocapture` uses an existing ChatGPT session and consumes account usage. It sends synthetic progress data, checks a tool result and follows up in the same thread. In one local run with Codex 0.178.0-alpha.5, Luna reported 5,023 input tokens on the first generation and 5,077 cached out of 5,134 input tokens on the follow-up. Totals include harness overhead and vary by version and request.

To verify a specific model, set `HP_TEST_GUIDE_MODEL=gpt-6.3-astra` for that command. The test requires the requested model to appear in the account's model list and the adapter checks the model returned by the server. This option only affects the test. In the app select GPT-6.3 Astra in Chat settings if your account offers it.

## Hall Pass inside ChatGPT or Codex

After installation, ChatGPT can select an enabled plugin for a relevant request. A learner can also mention it explicitly with @. A second ChatGPT login is unnecessary. The separate Sign in with ChatGPT beta shares basic identity details and requires separate permission for data access. See [Using plugins](https://learn.chatgpt.com/docs/plugins).

Keep the curriculum behind Hall Pass sign-in. The first tool should return a hint for a lesson the connected learner can access. Require Hall Pass authorization through [MCP OAuth with PKCE](https://developers.openai.com/plugins/build/auth), validate the learner and lesson entitlement on every call, and request additional permissions separately for progress updates. Local desktop progress and chat history remain private unless we build an explicit sync flow.

Reuse the lesson schema and return a focused, accessible HTML lesson card with a link back to Hall Pass. [MCP Apps UI](https://developers.openai.com/plugins/build/chatgpt-ui) runs in an iframe and communicates over a JSON-RPC bridge. Provide a text result for hosts without the card. Keep the native GPUI renderer in the desktop app.
