# FormCraft v0.2.0

**Pre-release**, because it has 6 automated tests, below our floor of 20, and the README has no Implemented / Partial / Planned feature matrix yet.

Changes since v0.1.0.

## What is new

- Fixed: headings in the standalone window showed as empty boxes, because the window never loaded the shared fonts.
- Fixed: the standalone window never painted its background, so light mode showed dark text on black.
- Create a form, load a labelled sample and show the responses as CSV, all from the window.
- Enquiries can go to dealcraft as leads (`form.submitted`).
- The window follows the English / Deutsch switch.
- Shared window library updated to craft-biz v0.3.7.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `formcraft-0.2.0-setup.exe`: installer for your user account, no admin rights needed.
- `formcraft-app.exe`: the desktop window.
- `formcraft.exe`: command line and MCP server.
- `formcraft-v0.2.0.mcpb`: extension for Claude Desktop.
- `formcraft-0.2.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
