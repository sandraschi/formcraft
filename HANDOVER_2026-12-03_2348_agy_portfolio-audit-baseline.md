---
created: 2026-12-03T23:48:00+01:00
agent: agy
model: gemini-4
status: done
tags: [formcraft, rust, handover, craft-biz, portfolio-audit]
pinned_head: 5059470
pinned_dirty: 0
---

## What's happening right now
FormCraft is at v0.1.0 (published on GitHub Releases) with a 4-crate pure-Rust workspace (`formcraft-store`, `formcraft-core`, `formcraft-mcp`, `formcraft-app`), 11 MCP tools, SQLite WAL storage for forms and responses, automated NPS breakdown, DE/EN sentiment lexicon scoring, opt-in localhost-only HTTP collector on port 14133 (`formcraft serve --port 14133`) with per-form token, honeypot discard, and /24 or /64 IP prefix truncation, egui desktop window with File/Edit/View/Window/Help menu bar, and Windows packaging (NSIS setup, portable zip, plain binaries, `.mcpb`, SHA256SUMS). README.md and docs/PRD.md are current.

## Last concrete action
- Audited `Cargo.toml` (v0.1.0), `docs/TOOLS.md` (11 tools), `README.md`, `docs/PRD.md`, `installer/`, and `mcpb/`.
- Verified README.md and docs/PRD.md accurately describe shipped state and honest gaps; no doc edits were required.

## Next step
Wire `signal.positive` emission to `gaincraft` for high-NPS/positive survey responses (GainCraft already consumes `signal.positive`), and enable the currently disabled File New/Open/Save/Export menu items in `formcraft-app`.

## Blockers
None.

## Open items from earlier handovers
None (first dated handover in this repository).

## Context the next agent needs
- **Replaces:** Typeform, Google Forms, SurveyMonkey, and Qualtrics for small teams needing air-gapped GDPR compliance.
- **Deliberate boundaries (not missing features):** Collector binds `127.0.0.1:14133` only (not a public web app, never binds `0.0.0.0`); full client IP addresses are never stored (truncated to `/24` IPv4 or `/64` IPv6); per-form collector tokens are never exposed as MCP tools or echoed in replies; routing detractors to GainCraft stays an explicit command.
- **Known honest gaps:** In `formcraft-app`, menu items for New/Open/Save/Export and Undo/Cut/canvas items are present on the menu bar as disabled targets; `signal.positive` emission to GainCraft is not wired yet.
- **Cross-app bus:** Emits `signal.negative` for detractors to `gaincraft`.
