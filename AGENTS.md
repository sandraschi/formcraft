# FormCraft - AGENTS.md

## Architecture

Pure-Rust ArtCraft 3-tier workspace:
- **L1 `crates/formcraft-core` & `crates/formcraft-store`**: SQLite WAL store, sentiment evaluation, NPS calculations, and bus integration.
- **L2 `crates/formcraft-mcp`**: Unified CLI + MCP 2026-07-28 server.
- **L3 `crates/formcraft-app`**: Native `eframe`/`egui 0.37` desktop workstation.

## Hard Rules

- `unwrap_used`, `expect_used`, `panic`, `unimplemented`, and `todo` are **denied** at workspace level.
- Commit with `-c user.name="Sandra Schipal (<tool>)"`.


## Documentation preservation and hooks

On 2026-11-20 a README "standardization" sweep across the fleet deleted project descriptions,
status sections and user warnings in nine repos. Full rules:
`mcp-central-docs/standards/CONTENT_PRESERVATION_STANDARD.md`.

- Applying any standard or template restructures; it never deletes. Move content (within the file
  or to `docs/` with a link), do not drop it. Never remove what the project is, what it is based on,
  its status (what works, what does not, what is not built) or warnings to users.
- Remove content only when Sandra explicitly asks for that removal, in this repo.
- Never add claims you have not verified (release downloads, versions, test counts, features).
- Only standards with `status: active` may be applied across repos. A change across several repos is
  done on one repo first and approved by Sandra; its commits name the tool and carry a `Sweep-Id:` line.
- `.githooks/commit-msg` blocks a commit that deletes a Markdown file, removes 20% of its lines
  (15 or more) or removes 3 or more headings. A removal Sandra asked for passes with
  `Docs-Removal-Approved: <who and why>` in the message. Enable once per clone:
  `git config core.hooksPath .githooks`. Never use `--no-verify`; if a hook blocks you, stop and ask.


## Fleet rules: line endings and branches

- Line endings are LF only (UTF-8, no BOM); only `.bat` and `.cmd` keep CRLF. The repo's
  `.gitattributes` (`* text=auto eol=lf`) and `.editorconfig` enforce this; do not remove or
  loosen them. If a tool wrote CRLF, convert your own files back to LF before committing, and
  never commit a whole-file line-ending diff.
- One trunk: work on the default branch. Do not leave `agent/*`, feature or WIP branches behind.
  If a risky change needs isolation, use a short-lived branch or worktree, rebase it onto the
  trunk, merge it and delete it before you finish.
- Before pushing, `git fetch` and rebase onto the remote trunk. Never force-push the trunk.
- Full rules: `mcp-central-docs/templates/agent_kit/AGENTS.md` and
  `mcp-central-docs/standards/GIT_AND_GITHUB.md`.
