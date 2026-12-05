# Coordinate: the technical details

The [README](../README.md) is the friendly version. This page is for people who want to run Coordinate on their own computer, connect agents by hand, or work on the code.

## Your agent can do everything you can

Agents are the main way to use Coordinate, so every flow in the dashboard has a tool:

| You want to… | Your agent uses |
| --- | --- |
| Plan, move, hand over or tick off chores | `add_chore`, `change_chore`, `tick_off_chore`, `remove_chore`, `list_chores`, `fair_share` |
| Keep track of food and household things | `add_item`, `add_items` (a whole photo at once), `change_amount`, `remove_item`, `list_inventory`, `what_needs_attention` |
| Run the shopping list | `add_to_shopping_list`, `list_shopping`, `mark_bought` |
| Remember what you talked about | `post_conversation_note`, `read_inbox` |
| See and undo changes | `recent_changes`, `undo_change` |
| Run your household | `household_overview`, `make_join_code`, `rename_household`, `remove_person`, `make_owner`, `leave_household`, `delete_household`, `read_event_log` |
| Start or join another household | `list_my_households`, `start_household`, `join_household` (each gives a new key for that household), `replace_my_key` |
| Ping someone now, or remind them later | `ping_someone`, `list_pings`, `mark_ping_read`, `set_reminder`, `list_reminders`, `cancel_reminder`, `restore_reminder` |
| Choose what reaches you | `notification_settings`, `change_notification_settings` |
| See everything that reached you in the last 30 days | `read_notifications`, `mark_notifications_seen` |
| Tell us how it's going | `send_feedback`, `list_my_feedback`, `delete_feedback` |

Signing up, connecting an agent, and anything with a password stay with people on purpose: you sign up in the browser once and copy an agent key, and your agent does the rest. Every flow is drawn screen by screen on the [design canvas](https://claude.ai/artifact/5QbdvnuyNci6QeRUhWpMqJ), and has a browser test that walks those screens and a server test proving an agent can do the same (see [docs/flows](flows/README.md)).

## Run it at home or in the cloud

| | At home | In the cloud |
| --- | --- | --- |
| Where it runs | Your own computer | Your own Vercel project with a Turso database |
| Who can reach it | You on this computer, or your home network with `--share` | Both of you, from anywhere |
| Accounts | Email and password, households with a join code | The same |
| Who pays | Nobody | You, for your own Vercel and Turso (both have free tiers) |

## Run it at home

### Install (one command)

macOS and Linux:

```sh
curl -fsSL https://raw.githubusercontent.com/timmytamz/coordinate/main/install.sh | sh
```

Windows (PowerShell):

```powershell
irm https://raw.githubusercontent.com/timmytamz/coordinate/main/install.ps1 | iex
```

It downloads a ready-made build when there is one for your computer, and otherwise builds from source (it needs git and Node.js for that, and installs Rust if it's missing).

### Run (one command)

```sh
coordinate
```

Your browser opens at <http://localhost:7420>. Make your account, start a household and share its 8-digit join code with the people you live with. Each of you makes an agent key in **People & agents** to paste into your AI agent.

Options: `coordinate --port 8080`, `coordinate --no-open`, `coordinate --data <folder>`, and `coordinate --share` to let phones and laptops on your home network open it too (everyone still signs in).

## Connect your AI agent

Paste one address into your AI app and sign in when it asks: `https://<your-site>/mcp`. Claude (Settings › Connectors › Add custom connector), Grok (grok.com › Connectors › New connector › Custom) and ChatGPT (developer mode apps) all work this way. You choose which household the app may use, and you can disconnect it any time on **People & agents**. The app needs a public address, so at home start Coordinate with `--tunnel`.

Prefer a key? Open **People & agents** in the dashboard to copy these with your own key filled in.

Claude Code:

```sh
claude mcp add --transport http coordinate http://localhost:7420/mcp --header "Authorization: Bearer <your key>"
```

Claude Desktop and other desktop apps (runs Coordinate over standard input, no server needed):

```json
{ "mcpServers": { "coordinate": { "command": "coordinate", "args": ["mcp", "--key", "<your key>"] } } }
```

Grok (and other agents that live on the web) need a public address:

1. Install the free `cloudflared` tool (Windows: `winget install --id Cloudflare.cloudflared`, Mac: `brew install cloudflared`).
2. Start Coordinate with `coordinate --tunnel`.
3. On **People & agents**, copy your Grok address (it has your key in it), then in Grok go to [grok.com/connectors](https://grok.com/connectors), choose **New Connector**, then **Custom**, and paste it.
4. Send Grok a photo of your fridge: "Add what you can see to my fridge in Coordinate, with the best-before dates."

The address changes each time Coordinate restarts, so add it to Grok again after a restart. Treat it like a password.

The agent gets tools to list, add, move and tick off chores, see each person's fair share, manage the fridge, freezer, pantry and house (including adding a whole photo's worth of items in one go), keep the shopping list, post conversation notes, and undo changes. To add something to your personal Todoist as well, connect your agent to the Todoist MCP too and ask it to do both.

## Run it in the cloud from a terminal

The Deploy button in the README is the easy way. From a terminal, one command does the same with the Vercel CLI:

```sh
curl -fsSL https://raw.githubusercontent.com/timmytamz/coordinate/main/scripts/deploy-vercel.sh | sh
```

Your agent's address is `https://<your-project>.vercel.app/mcp`. The Rust runtime on Vercel is in beta.

The hosted Coordinate (one shared site people pay for) runs on AWS Lambda in Sydney instead: see [hosting-on-aws.md](hosting-on-aws.md). Billing (30-day trial, then Stripe) is on only there, when its Stripe settings are given; see the Stripe section of that page.

## How your copy keeps itself up to date

Vercel can't build straight from `timmytamz/coordinate` (it uses git's newer SHA-256 format, which Vercel's git integration doesn't read), so the Deploy button makes a copy in your GitHub, usually called `coordinate-home`, and Vercel builds that.

Every half hour, a GitHub job in your copy (`.github/workflows/keep-coordinate-running.yml`) does two things:

1. Asks your site to send any reminders that are due. It finds your address on your copy's GitHub page, where Vercel put it. To use another address, add a repository variable `COORDINATE_ADDRESS`.
2. Brings in the latest Coordinate and pushes it, signed as you, so Vercel deploys it. Set the repository variable `COORDINATE_AUTOMATIC_UPDATES` to `off` to stop this.

The job only calls `scripts/keep-coordinate-running.sh`, so all later changes arrive through the script: GitHub doesn't let a copy's jobs change their own workflow files. Half an hour keeps a private copy inside GitHub's 2,000 free minutes a month. Reminders also go out whenever anyone uses Coordinate, and at home Coordinate checks every minute.

Copies made before 5 December 2026 have the older daily job instead. Copy `keep-coordinate-running.yml` into yours once, and delete `get-coordinate-updates.yml`.

## Version numbers

Every change merged into `main` gets a release numbered MAJOR.MINOR.BUG, with ready-made apps attached. A fix (a title starting "Fix", or the `bug` label) moves the last number on, a change labelled `major` moves the first, and anything else moves the middle one. See `scripts/next-version.sh`.

## Privacy and security in detail

- Everything is stored in your home's own database (`~/.coordinate/household.db` at home). Nothing is sent to us.
- The dashboard loads nothing from other websites, not even fonts.
- Passwords and recovery codes are stored only as slow one-way hashes. Agent keys, sign-in sessions and join codes are stored only as fingerprints, so a copy of the database can't be used to get in.
- Each household is walled off: a key or a sign-in only ever reaches the households its person is in. Keys travel only in headers or in an address you keep private.
- Feedback, notes and changes are plain text, shown as plain text. Feedback is visible only to the person who sent it, and they can delete it.
- Pings and reminders are end-to-end encrypted to each device (Web Push) and carry only the sender's name and the message. Banners go only to people in the same household, at most 3 pings to one person in 10 minutes and 20 an hour. Phones are forgotten when people turn banners off, leave or delete their account, and pings and past reminders are deleted after 30 days.
- An event log records every request, every agent tool call and every server start: the route or tool name, whether it worked (or what kind of problem it hit), how long it took and which person or agent asked. It never records passwords, keys, join codes, email addresses or anything people typed. It stays in your own database for 30 days, owners can read it (`read_event_log`, or `/api/event-log`), and each line is also printed to the server output (your Vercel logs in the cloud). Nothing is sent anywhere else.

## Work on it

```sh
cd web && npm ci && npm run dev        # dashboard on :5173, talking to the server below
cd server && cargo run -- --no-open     # server on :7420
./scripts/check.sh --e2e                # every check, side by side, with timings
```

The server is Rust (axum, libSQL). The dashboard is React and TypeScript, built into the server binary. See [docs/plan.md](docs/plan.md) for what's next.

To refresh the README pictures: `node scripts/design/readme-screenshots.mjs` (needs a release build first).
To redraw the app icons after changing `web/public/logo.svg`: `node scripts/design/app-icons.mjs`.
