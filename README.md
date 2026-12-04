# Coordinate

A household control room that runs on your own computer. Plan chores between the people you live with, keep track of what's in the fridge and the house, and let any AI agent (Claude, ChatGPT, Grok, or anything that speaks [MCP](https://modelcontextprotocol.io)) read and change it for you.

- **Chores**: who does what, when. A week grid per person, repeating chores, and a fair-share count.
- **Calendars**: every person gets a private calendar link to subscribe to from Apple Calendar, Outlook or Thunderbird on the same network. Google Calendar fetches links from its own servers, so it can't reach a computer at home yet (see the plan).
- **Fridge and house**: what you have, what to use soon, what's running low, and a shared shopping list.
- **Agents**: each person connects their own agent with their own key. Voice notes (from Wispr Flow or any dictation app) land in the inbox, and every change shows up with an undo.

Everything stays on your computer in one file (`~/.coordinate/household.db`). Nothing is sent anywhere.

## Install (one command)

macOS and Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/TimtamXD/coordinate/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/TimtamXD/coordinate/main/install.ps1 | iex
```

It downloads a ready-made build when there is one for your computer, and otherwise builds from source (it needs git and Node.js for that, and installs Rust if it's missing).

## Run (one command)

```sh
coordinate
```

Your browser opens at <http://localhost:7420>. Name your home, add your name, and you're in. Invite the people you live with from **People & agents**: each gets a key to paste when they open Coordinate and into their AI agent.

Options: `coordinate --port 8080`, `coordinate --no-open`, `coordinate --data <folder>`, and `coordinate --share` to let phones and laptops on your home network open it too (everyone still needs their own key).

## Connect an AI agent

Open **People & agents** in the dashboard to copy these with your own key filled in.

Claude Code:

```sh
claude mcp add --transport http coordinate http://localhost:7420/mcp --header "Authorization: Bearer <your key>"
```

Claude Desktop and other desktop apps (runs Coordinate over standard input, no server needed):

```json
{ "mcpServers": { "coordinate": { "command": "coordinate", "args": ["mcp", "--key", "<your key>"] } } }
```

The agent gets tools to list, add, move and tick off chores, see each person's fair share, manage the fridge, freezer, pantry and house, keep the shopping list, post conversation notes, and undo changes. To add something to your personal Todoist as well, connect your agent to the Todoist MCP too and ask it to do both.

## Work on it

```sh
cd web && npm ci && npm run dev        # dashboard on :5173, talking to the server below
cd server && cargo run -- --no-open     # server on :7420
./scripts/check.sh --e2e                # every check, side by side, with timings
```

The server is Rust (axum, SQLite). The dashboard is React and TypeScript, built into the server binary. See [docs/plan.md](docs/plan.md) for what's next.

## Licence

MIT
