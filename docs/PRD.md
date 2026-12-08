# assetcraft PRD

## Part 1: What AssetCraft Is (For Founders & Friends)

Every small business accumulates gear and subscriptions faster than expected: laptops, monitors, cameras, test hardware, software licenses, and domain renewals. A year later, nobody remembers who has the spare MacBook, when the warranty expires, or how much depreciation your accountant needs to book at year-end.

**AssetCraft** is a tidy, local register for everything your company owns or licenses. It records each piece of hardware and software, who it is assigned to, its serial number, purchase price, warranty or license expiry date, and calculates standard Austrian annual depreciation automatically so your books stay accurate without spreadsheet gymnastics.

**What AssetCraft deliberately does not do:** It does not install spyware or remote-management agents on employee laptops, and it does not auto-renew subscriptions on your credit card.

---

## Part 2: Engineering & Acceptance Specification

## What it is

Fixed assets with Austrian AfA, software licences and expiry dates for a small business. Pure Rust, ArtCraft pattern. Suite plan: `BACKOFFICE_CRAFT_SUITE.md`, section 4.4.

## Users

- The owner who has to know what the business owns, what it is worth and what expires.
- Agents over MCP: register purchases, run the year-end AfA, watch expiries and licence seats.
- buchcraft (via the bus) and, through it, the Steuerberater.

## Jobs

1. Register assets once and get a correct AfA plan.
2. Post year-end AfA to the books without retyping.
3. Not overpay or under-license software.
4. Never miss a warranty, certificate, domain, insurance or inspection date.

## Today (v0.1.1)

- Desktop window `assetcraft-app` (egui) with File/Edit/View/Window/Help menu bar switching Assets, Depreciation, Licenses, and Labels, `--smoke` menu verification, and embeddable library surface for SMBCraft.
- Shipped release `v0.1.1` on GitHub with NSIS installer, portable zip, plain binaries, `.mcpb` bundle, and `SHA256SUMS.txt`.
- Assets with categories (default and minimum life, EKR account), maintenance log, disposal with gain/loss.
- AfA engine in cents: Halbjahres-AfA, GWG with configurable limit, remainder to the final year.
- `afa --emit` -> buchcraft drafts -> approved -> booked (verified end to end); posted AfA basis frozen by trigger.
- Licences with seats, assignment guard, audit; keys never stored.
- Expiries across warranties, renewals and deadlines; QR SVG labels; all-or-nothing CSV import.
- 25 MCP tools ([TOOLS.md](TOOLS.md), generated and test-checked). `asset_drain_inbox` records an equipment reminder from a hire (`candidate.hired` via shared `craft-biz` bus). It does not invent an asset or a cost.

## Boundaries

- Calendar fiscal year, straight-line AfA only.
- No direct booking: buchcraft receives drafts that a human approves.
- Not tax advice; categories and lives are defaults to check with the Steuerberater.

## Gaps (honest)

- Degressive AfA, Luxustangente (car cost cap), IFB and non-calendar fiscal years not modelled.
- Disposal sends no event (residual value booked by hand).
- No direct import from rust-devices-mcp or winops inventory (CSV only).
- SVG labels only, no label-printer driver; synthetic data only.

## Next

1. egui app: register table, asset detail with schedule chart, expiry board, label print.
2. Steuerberater review; degressive AfA as an option.
3. Real inventory import from the fleet (Goliath, robots, plugs).

## UI/UX Architecture & Menu Bar Standard

In accordance with [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md):
- **Pattern 2 (Viewport-Centric Craft Workstation):** Persistent asset register table and depreciation schedule canvas with dockable detail inspector. Top quick button row acts as accelerators into the `View` menu. To add a new asset view or depreciation schedule:
  1. Register a visibility toggle in the `View` or `Window` menu.
  2. Add an entry in the sidebar Category / Filter toolbox.
  3. Wire the action directly into the universal `Command::dispatch` bus.
- **Top Menu Bar Hierarchy:**
  - `File`: New Inventory (`Ctrl+N`), Open Register (`Ctrl+O`), Open Recent ▸, Save (`Ctrl+S`), Export AfA / CSV / SVG Labels (`Ctrl+E`), Close Register (`Ctrl+W`), Quit (`Ctrl+Q`).
  - `Edit`: Undo (`Ctrl+Z`), Redo (`Ctrl+Y`), Cut, Copy, Paste, Select All, Preferences (`Ctrl+,`).
  - `View`: Asset Register Table, Depreciation Schedule Chart, Expiry & Warranty Board, QR Label Grid, Theme (`Dark`/`Light`).
  - `Insert`: Add Asset, Add Software Licence, Add Maintenance Log, Add Warranty / Expiry Deadline.
  - `Modify`: Edit Asset Details, Reassign Licence Seat, Record Disposal / Salvage, Adjust AfA Parameters.
  - `Commands`: Calculate AfA Run, Emit BuchCraft Drafts, Run Licence Audit, Generate QR Label Sheets.
  - `Window`: Reset Layout, Asset Viewport, Schedule Inspector, Bus Signals Dock.
  - `Help` (Mandatory 5-Dialog Suite): `Command Palette...` (`Ctrl+K`), `Keyboard Shortcuts...` (`F1`), `Project Files & Docs...`, `Licenses & Notices...`, `About AssetCraft`.
- **Behavioral Mechanics:** Smooth `switch_on_hover` between top-level menus, zero-unsafe immediate-mode rendering, and headless `--smoke` parity.
