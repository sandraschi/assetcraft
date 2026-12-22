# AssetCraft v0.2.0

**Pre-release**, because the README has no Implemented / Partial / Planned feature matrix yet.

Changes since v0.1.1.

## What is new

- Fixed: headings in the standalone window showed as empty boxes, because the window never loaded the shared fonts.
- Fixed: the standalone window never painted its background, so light mode showed dark text on black.
- Register assets, licences, maintenance and expiries from the window.
- A `candidate.hired` event from hirecraft records an equipment reminder. It does not invent a purchase.
- Asset list layout adapts to the window width, so the right pane no longer overlaps.
- Menu bar: File, Edit, View, Window, Help.
- The window follows the English / Deutsch switch.
- Shared window library updated to craft-biz v0.3.7.
- Uses the shared craft bus folder, so events from the other crafts arrive.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `assetcraft-0.2.0-setup.exe`: installer for your user account, no admin rights needed.
- `assetcraft-app.exe`: the desktop window.
- `assetcraft.exe`: command line and MCP server.
- `assetcraft-v0.2.0.mcpb`: extension for Claude Desktop.
- `assetcraft-0.2.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
