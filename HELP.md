# FormCraft Help

## Get Started

FormCraft defines surveys and feedback forms, stores the responses locally and computes the Net
Promoter Score (NPS) with a German and English sentiment check. It replaces Typeform, Google
Forms and Qualtrics for small teams.

### First steps

1. **Start the window** with `start.bat` (or `cargo run -p formcraft-app`).
2. **Define a form** with an id, a title, a description and its fields
   (`formcraft define onboarding "Customer Onboarding Survey" ...`).
3. **Get responses in**: import a JSON file (`formcraft import-responses`), or let the local
   collector accept them (`collect-token`, then `serve`).
4. **Read the NPS** (`formcraft nps onboarding`) and the full report (`formcraft report`).
5. **Hand on what needs action**: detractors to GainCraft, e-mail answers to DealCraft as leads.

## Functions

- **Forms** with typed fields, defined and updated by id.
- **Responses**: import inline JSON or a file; a local collector on 127.0.0.1:14133.
- **NPS**: promoters (9-10), passives (7-8), detractors (0-6).
- **Sentiment** of free-text answers from a German and English word list.
- **Reports**: a rollup per form, CSV export of responses in the window.
- **Routing**: detractors and negative answers to GainCraft, e-mail answers to DealCraft.

## Usage (GUI, CLI & MCP)

### In the window

`formcraft-app` shows the forms, their responses and the NPS summary, and exports responses as
CSV.

### CLI

```powershell
formcraft list
formcraft nps onboarding
formcraft route-detractors onboarding
```

Add `--json` for machine-readable output; `formcraft --help` lists every command.

### MCP

`formcraft mcp` serves tools such as `form_define`, `form_responses_import`, `form_nps`,
`form_report`, `form_route_detractors` and `form_route_leads`.

## Tips & Tricks

- Ask the NPS question as a 0-10 score so the breakdown works.
- Run `report` for the whole picture before you read single answers.
- Route detractors right after an import so GainCraft sees unhappy customers the same day.
- Use one collect token per form; the token is stored and not printed back.
- Use `--db` to keep a test database apart from the real one.

## Common Pitfalls & Safety

- **Responses are personal data** when they name people or contain e-mail addresses; keep them
  as long as you need them and no longer.
- **The collector listens on 127.0.0.1 only.** Putting it on the internet needs a reverse proxy
  you set up and secure yourself.
- **Keep collect tokens secret**; anyone with a token can post responses to that form.
- **Sentiment is a word list**, not an understanding of the text; read the answers it flags.
- **One database file**: `%LOCALAPPDATA%\formcraft\formcraft.db` (or `FORMCRAFT_DB`).

## Planned Extensions

Open items in `docs/TIERED_PLAN.md` (as of 2026-12-13):

- The full eight-menu bar and the five-dialog Help suite.
- Navigation that follows the fleet pattern (View and Window control the panels).
- A glyph check with no missing-font boxes, and `--smoke` parity.
- A standalone release binary and NSIS installer.

## Other Crafts

- **GainCraft** receives detractors and negative answers as `signal.negative` events.
- **DealCraft** receives responses with an e-mail answer as leads (`form.submitted`).
- **SMBCraft** embeds FormCraft.
- `formcraft inbox-drain` applies events sent to FormCraft.

## Reference

The quick reference that follows was the whole of this file before 2026-12-13 and is kept as it
was.

# FormCraft Quick Reference

`formcraft` is a local-first survey engine, response store, and Net Promoter Score (NPS) analytics studio with bi-directional bus signal routing to GainCraft.

## Quick Start (CLI)

```bash
# Check status
formcraft status

# Define a survey
formcraft define onboarding "Customer Onboarding Survey" "First 30 days experience" '{"rating": "integer", "feedback": "string"}'

# List defined forms
formcraft list

# Get form details
formcraft get onboarding

# Calculate NPS and sentiment metrics
formcraft nps onboarding

# Comprehensive rollup report
formcraft report onboarding

# Route detractors (score <= 6 or negative sentiment) to GainCraft inbox
formcraft route-detractors onboarding

# Drain incoming bus signals
formcraft inbox-drain
```

## MCP Integration

Run as an MCP stdio server:
```bash
formcraft mcp
```

## Native Workstation

Run the native egui desktop app:
```bash
cargo run -p formcraft-app
```
Or with `--smoke` test:
```bash
cargo run -p formcraft-app -- --smoke
```
