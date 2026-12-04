# Plan

## Milestone 1: MVP (this release)

- Rust server with one SQLite file, per-person keys, and an activity log with undo for every change.
- Chores with people, times and repeats; week grid; fair share; private calendar link per person.
- Fridge, freezer, pantry and house inventory with use-by and running-low warnings; shared shopping list.
- MCP over HTTP (`/mcp`) and over standard input (`coordinate mcp --key`), with 17 household tools.
- Dashboard in the hilos-inspired design: Home, Chores, Fridge & house, People & agents.
- One-command install (`install.sh`, `install.ps1`) and run (`coordinate`); release workflow for prebuilt binaries.

## Milestone 2: talk to other apps

- Link Todoist per person, so chores assigned to them also appear in their Todoist.
- Google Calendar: push chores into each person's Google Calendar (its servers can't fetch a link from a home computer).
- Two-way Google Calendar: find free times for both people before suggesting a chore time.
- "Tell Coordinate…" box on every page that hands the sentence to the person's agent.

## Milestone 3: more of the house

- Barcode and receipt photo import for groceries.
- Meal ideas from what needs using soon.
- Phone layout polish and an installable web app for the other people in the home over the local network.
