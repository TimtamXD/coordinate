<img src="web/public/logo.svg" alt="Coordinate logo" width="96" />

# Coordinate

**Two lives, one plan. Just tell your AI.**

Coordinate is a shared home base for couples and housemates: chores, the fridge, the shopping list and the things you agreed, in one place. You don't have to fill in forms. Tell the AI you already use (Claude, ChatGPT, Grok or Gemini) and it keeps Coordinate up to date for you. Everyone at home sees the same page on their phone or computer.

> "We agreed I do the bins this week if Sam takes the bathroom. Oh, and we're out of oat milk."
>
> Your AI moves the chores, adds oat milk to the shopping list and saves the note. You both see it straight away.

![Today: chores, food to use soon, the shopping list and notes from your AI](docs/screenshots/home.png)

## Get started in 3 steps

You need a free [GitHub](https://github.com/signup) account. Everything else is made for you. It takes about 5 minutes and costs nothing.

### 1. Get your own Coordinate

[![Deploy with Vercel](https://vercel.com/button)](https://vercel.com/new/clone?repository-url=https%3A%2F%2Fgithub.com%2Ftimmytamz%2Fcoordinate&project-name=coordinate-home&repository-name=coordinate-home&stores=%5B%7B%22type%22%3A%22integration%22%2C%22integrationSlug%22%3A%22tursocloud%22%2C%22productSlug%22%3A%22database%22%2C%22protocol%22%3A%22storage%22%7D%5D)

Press the button, choose **Continue with GitHub**, then press **Deploy**. Wait about 3 minutes. Vercel gives you your own web address, like `https://coordinate-home.vercel.app`. Save it as a bookmark.

You don't type in any settings. Vercel makes your own private database and connects it for you.

### 2. Make your account and your household

Open your new address and tap **Make an account**. Type your name, email, a password and a name for your household (like "Our place"), then tap **Create account**.

<img src="docs/screenshots/sign-up.png" alt="The Set up Coordinate screen: your name, email, password and household name" width="520">

### 3. Invite the people you live with

Tap **Invite someone** and send the link by text or WhatsApp. When they open it, they make an account and they're in. That's it.

## Use it every day

| Today | Chores | Fridge |
| --- | --- | --- |
| <img src="docs/screenshots/phone-today.png" alt="Today on a phone" width="240"> | <img src="docs/screenshots/phone-chores.png" alt="This week's chores on a phone" width="240"> | <img src="docs/screenshots/phone-fridge.png" alt="The fridge on a phone" width="240"> |

- **Put it on your phone.** On iPhone, open your address in Safari, tap Share, then **Add to Home Screen**. On Android, open it in Chrome, tap the menu, then **Add to Home screen**.
- **Talk to your AI.** In Claude, ChatGPT or Grok, add a connector and paste your address with `/mcp` on the end (like `https://coordinate-home.vercel.app/mcp`). Sign in when it asks. Then just talk: "Sam does the bins on Thursdays", "Here's a photo of the fridge, add what you see", "We're out of eggs".
- **Get reminders.** Turn on notifications when Coordinate asks. You'll get a nudge before your chores, and anyone at home can ping you when it's urgent.
- **Change your mind.** Every change, by a person or an AI, shows who made it and has an **Undo** button.

| Chores this week | Fridge & house | People & AI apps |
| --- | --- | --- |
| ![The week's chores and each person's fair share](docs/screenshots/chores.png) | ![Fridge, freezer, pantry and house with use-by dates](docs/screenshots/fridge.png) | ![The people in your household and the AI apps connected to it](docs/screenshots/agents.png) |

## Updates arrive by themselves

You never have to update anything. Within half an hour of each new version of Coordinate, your copy gets it and Vercel puts it live.

Want it straight away? Open your copy on GitHub (it's called `coordinate-home`), tap **Actions**, then **Keep Coordinate running**, then **Run workflow**.

Every version has a number like `1.4.2` (big change . new feature . bug fix). See what changed on the [Releases page](https://github.com/timmytamz/coordinate/releases).

## Questions

**What's `coordinate-home` on my GitHub?** It's your own copy of Coordinate. Vercel builds your site from it, and it keeps itself up to date, so you can leave it alone. `timmytamz/coordinate` is where Coordinate is made. Your copy follows it.

**Does it cost anything?** No, for a household. Vercel, Turso (the database) and GitHub all have free plans that are plenty. Coordinate has no paid version and no shared service: you run your own.

**Who can see our stuff?** Only the people in your household, and the AI apps you connect. Your data lives in your own database, not with us. Passwords are never stored as plain text, and the site loads nothing from other websites.

**Can I run it on my own computer instead?** Yes. See [the technical details](docs/technical.md), which also cover connecting AI apps by hand, everything your AI can do, privacy in detail, and working on the code.

## Licence

MIT
