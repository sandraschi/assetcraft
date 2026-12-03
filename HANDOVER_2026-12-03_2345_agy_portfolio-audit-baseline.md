---
created: 2026-12-03T23:45:00+01:00
agent: agy
model: gemini-4
status: done
tags: [assetcraft, rust, handover, craft-biz, portfolio-audit]
pinned_head: 620720b
pinned_dirty: 1
---

## What's happening right now
AssetCraft is at v0.1.1 (published on GitHub Releases 2026-11-13) with a 4-crate pure-Rust workspace (`assetcraft-store`, `assetcraft-core`, `assetcraft-mcp`, `assetcraft-app`), 25 MCP tools, Austrian AfA/GWG depreciation engine in integer cents, software licence seat tracking, QR SVG labels, egui desktop window with File/Edit/View/Window/Help menu bar and SMBCraft embedding, shared `craft-biz` bus integration, and Windows packaging (NSIS setup, portable zip, plain binaries, `.mcpb`, SHA256SUMS). README.md and docs/PRD.md have been updated to remove the stale "no desktop window yet" statements.

## Last concrete action
- Audited `Cargo.toml` (v0.1.1), `docs/TOOLS.md` (25 tools), `CHANGELOG.md`, `crates/assetcraft-app/`, and GitHub release `v0.1.1`.
- Synced `README.md` and `docs/PRD.md` in commit `620720b` to reflect `assetcraft-app`, SMBCraft embedding, and shipped release assets. Pre-existing dirty `Cargo.lock` was left untouched (`pinned_dirty: 1`).

## Next step
Get Steuerberater review of default AfA categories/lives, or add degressive AfA (EStG section 7(1a)) as an opt-in profile.

## Blockers
None.

## Open items from earlier handovers
None (first dated handover in this repository).

## Context the next agent needs
- **Replaces:** Snipe-IT / Lansweeper / fixed-asset Excel / licence spreadsheets / expiry calendars for a small Austrian business.
- **Deliberate boundaries (not missing features):** Calendar fiscal year and straight-line AfA only; never books directly into `buchcraft` (emits `asset.depreciation_due` drafts for human approval); licence keys are never stored (pasted keys are refused); not tax advice.
- **Known honest gaps:** Degressive AfA, Luxustangente (40.000 EUR car cap), IFB, and non-calendar fiscal years not modelled; disposal emits no bus event; no direct fleet inventory import (CSV only); SVG labels only (no label-printer driver); synthetic data only.
- **Cross-app bus:** Emits `asset.depreciation_due` to `buchcraft` (verified end-to-end); consumes `candidate.hired` from `hirecraft` via `asset_drain_inbox` as an equipment reminder.
