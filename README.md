# Coordinate

**Two lives, one plan. Just tell your AI.**

Coordinate is a shared home base for couples and housemates. You don't fill in forms: you talk to the AI you already use (Claude, ChatGPT, Grok, Gemini, or anything that speaks [MCP](https://modelcontextprotocol.io)), and it plans the chores, keeps the fridge list honest and notes what you agreed. The dashboard shows what changed, who did it, and lets you undo it.

> "We agreed I do the bins this week if Sam takes the bathroom. Oh, and we're out of oat milk."
>
> Your agent moves the chores, adds oat milk to the shopping list, and posts the note. Both of you see it on the dashboard, and in your own calendars.

![The home page: today's chores, food to use soon, the shopping list and notes from your agents](docs/screenshots/home.png)

## Why couples use it

- **Say it once, it's sorted.** Talk or type to your agent after a conversation, or let a dictation app like Wispr Flow send the transcript. The agent turns it into chores, shopping and notes.
- **Fair, and visible.** A week grid per person, repeating chores, and a fair-share count of chores and minutes, so nobody keeps score in their head.
- **The fridge remembers.** Snap a photo and Grok adds what it sees, with use-by dates. Coordinate tells you what to use soon and what's running low.
- **Everything has an undo.** Every change, by a person or an agent, shows who made it and can be undone.
- **In your calendar.** Each person gets a private calendar link for Apple Calendar, Outlook or Thunderbird.
- **Private by design.** Your data stays in your home's own database. The dashboard never contacts another website, each person has their own key, and feedback you send is visible only to you.

| Chores this week | Fridge & house | Connect your agent |
| --- | --- | --- |
| ![Chores week grid with fair share](docs/screenshots/chores.png) | ![Fridge, freezer, pantry and house with use-by dates](docs/screenshots/fridge.png) | ![People and the agent connection panel](docs/screenshots/agents.png) |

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
| Tell us how it's going | `send_feedback`, `list_my_feedback`, `delete_feedback` |

Signing up, connecting an agent, and anything with a password stay with people on purpose: you sign up in the browser once and copy an agent key, and your agent does the rest. Every flow is drawn screen by screen on the [design canvas](https://claude.ai/artifact/5QbdvnuyNci6QeRUhWpMqJ), and has a browser test that walks those screens and a server test proving an agent can do the same (see [docs/flows](docs/flows/README.md)).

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

## Run it in the cloud

[![Deploy with Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https%3A%2F%2Fgithub.com%2Ftimmytamz%2Fcoordinate&project-name=coordinate-home&repository-name=coordinate-home&stores=%5B%7B%22type%22%3A%22integration%22%2C%22integrationSlug%22%3A%22tursocloud%22%2C%22productSlug%22%3A%22database%22%2C%22protocol%22%3A%22storage%22%7D%5D)

Press the button, sign in to Vercel, and press **Deploy**. Vercel copies Coordinate to your GitHub, makes a free Turso database for it and connects it. You type in no settings. When it's live, open your new address, make your account and start your household.

Or, from a terminal, one command does the same:

```sh
curl -fsSL https://raw.githubusercontent.com/timmytamz/coordinate/main/scripts/deploy-vercel.sh | sh
```

Coordinate has no shared hosted service: in the cloud you run your own copy on your own Vercel and Turso accounts, and you pay for them if you outgrow their free tiers. Your agent's address is `https://<your-project>.vercel.app/mcp`, which also works for Grok without a tunnel. The Rust runtime on Vercel is in beta.

### Updates

Your copy gets the latest Coordinate by itself once a day, and Vercel deploys it. To update straight away, open your copy on GitHub, go to **Actions › Get Coordinate updates** and press **Run workflow**. Copies made before this job existed don't have it: copy [`.github/workflows/get-coordinate-updates.yml`](.github/workflows/get-coordinate-updates.yml) into yours once.

### Pings and reminders on your phone

Anyone in your household can ping someone else (a banner on their phone or computer) or set a reminder for later. Chores with a time remind the person doing them, 15 minutes before by default. Each person turns banners on per device under **Notifications** in the account menu. On iPhone (iOS 16.4 or later), first add Coordinate to your Home Screen from Safari's Share menu.

At home, Coordinate checks for due reminders every minute. Vercel's free plan only wakes a copy once a day, so in the cloud a GitHub job asks your copy every 5 minutes: on your copy on GitHub, open **Settings › Secrets and variables › Actions › Variables** and add `COORDINATE_ADDRESS` with your address (like `https://coordinate-home.vercel.app`). Without it, reminders wait until someone opens Coordinate's send-due address. Pings always go straight away.

## Privacy and security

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
./scripts/check.sh --e2e --containers   # also run the self-hosted copy in Docker
```

Every browser journey runs twice: against the home server, and against the real Vercel function behind a stand-in that follows `vercel.json`. Pull requests also run the cloud database tests against a real libSQL server.

The server is Rust (axum, libSQL). The dashboard is React and TypeScript, built into the server binary. See [docs/plan.md](docs/plan.md) for what's next.

## Licence

MIT
