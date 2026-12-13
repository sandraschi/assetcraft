# AssetCraft Help

## Get Started

AssetCraft is the register of what a small business owns and licenses: fixed assets with
Austrian AfA, software licences with seats, and every date that must not be missed.

### First steps

1. **Start it** with `start.bat` (or `.\start.ps1`). The window opens on the Asset Registry.
2. **Try it with demo data**: `assetcraft demo-seed` fills a demo register.
3. **Register an asset** with its tag, category, in-service date and net cost.
4. **Look at the AfA plan** in the AfA Depreciation Cockpit (or `assetcraft schedule <tag>`).
5. **Check what expires** under Expiries (or `assetcraft expiries --days 60`).

## Functions

- **Asset Registry**: tag, category, in-service date, cost, holder, location, serial, warranty,
  supplier, invoice reference and a maintenance log.
- **AfA**: straight-line, calendar year, half-year rule, GWG write-off at or below the limit
  (default 1.000,00), all in cents.
- **Categories** with default and minimum life and the EKR asset account.
- **BuchCraft link**: year-end AfA sent as drafts a person approves.
- **Disposal**: disposal-year AfA, book value, gain or loss.
- **Software Licenses & Seats**: seats, assignments, renewals, audit. Keys are never stored.
- **Expiries**: warranties, licence renewals and deadlines, overdue first.
- **QR Labels & Barcodes**: 60 x 25 mm SVG labels with a QR code.
- **CSV import**, all or nothing.

## Usage (GUI, CLI & MCP)

### In the window

The tabs are Asset Registry, AfA Depreciation Cockpit, Software Licenses & Seats, Expiries and
QR Labels & Barcodes. Pick an asset by its tag to see and edit it.

### CLI

```powershell
assetcraft add GOL-002 "Mini PC" --category it --in-service 09.11.2026 --cost "689,00"
assetcraft afa 2026
assetcraft license audit
assetcraft expiries --days 60
```

Add `--json` for machine-readable output; `assetcraft <command> --help` lists all options. The
Reference below has a worked example for every task.

### MCP

`assetcraft mcp` serves every command as a tool (`asset_add`, `asset_afa_year`,
`asset_expiries` and the rest; full list in `docs/TOOLS.md`).

## Tips & Tricks

- Enter the **net** cost when you can deduct the VAT; it is the AfA base.
- Run `assetcraft afa <year>` as a preview before you add `--emit`.
- Use `--no-gwg` when an asset under the limit should be depreciated normally.
- Import with `--dry-run` first; one bad row stores nothing.
- Store where a licence key lives ("Bitwarden: office admin"), not the key.

## Common Pitfalls & Safety

- **`afa --emit` freezes the asset.** After AfA has been sent to BuchCraft, cost, in-service
  date, life and GWG flag cannot change; corrections need a Storno in BuchCraft.
- **Emitted AfA is only a draft** until it is approved in BuchCraft (`buchcraft inbox-drain`).
- **Disposed assets become read-only**; book the residual value and proceeds in BuchCraft
  yourself.
- **Cars need at least 8 years** of life (EStG section 8(6)).
- **The MCP server only writes labels and reads CSV files** in folders allowed with
  `--allow-path`.
- **The register is one file**: `%LOCALAPPDATA%\assetcraft\assetcraft.db` (or `ASSETCRAFT_DB`).
  Back it up.
- This is a bookkeeping aid, not tax advice; check AfA questions with your Steuerberater.

## Planned Extensions

Open items in `docs/TIERED_PLAN.md` (as of 2026-12-13):

- The full eight-menu bar and the five-dialog Help suite.
- Navigation that follows the fleet pattern (View and Window control the panels).
- A glyph check with no missing-font boxes, and `--smoke` parity.
- A standalone release binary and NSIS installer.

## Other Crafts

- **BuchCraft** receives the year-end AfA as draft bookings over the craft-biz bus
  (`asset.depreciation_due`).
- **SMBCraft** embeds AssetCraft as its asset page.
- No other data is exchanged (as of 2026-12-13).

## Reference

The task guide that follows was the whole of this file before 2026-12-13 and is kept as it was.

# assetcraft help

Task-oriented guide. Every command also exists as an MCP tool ([docs/TOOLS.md](docs/TOOLS.md)); add `--json` for machine-readable output; `assetcraft <command> --help` lists all options.

## Registering assets

```powershell
assetcraft add GOL-002 "Mini PC" --category it --in-service 09.11.2026 --cost "689,00" --holder "Joe Mocky" --warranty 09.11.2029
assetcraft add CAR-002 "Lieferwagen" --category car --in-service 01.03.2026 --cost "28.500,00"
assetcraft add MON-003 "Monitor" --category it --in-service 02.11.2026 --cost "349,00"             # GWG: written off at once
assetcraft add MON-004 "Monitor" --category it --in-service 02.11.2026 --cost "349,00" --no-gwg    # normal AfA instead
assetcraft list
assetcraft list --text joe --all
assetcraft show GOL-002
assetcraft update GOL-002 --holder "Anna Mockova" --location "Büro 2"
```

The cost is the AfA base: enter the **net** amount if you can deduct the VAT. Categories set the default useful life and the EKR account (`assetcraft categories`; cars need at least 8 years).

## Depreciation (AfA)

```powershell
assetcraft schedule GOL-002          # full plan
assetcraft afa 2026                  # all assets, totals per account (preview)
assetcraft afa 2026 --emit           # send to buchcraft as drafts
```

Rules: straight-line, calendar year, half a year's AfA when the asset is used six months or less in a year (first and disposal year), GWG at or below the limit (`assetcraft gwg`, default 1.000,00) in full in the first year. Remainder cents go to the final year.

After `--emit`, run `buchcraft inbox-drain` and approve the drafts there. Each asset and year is sent once. From then on cost, in-service date, life and GWG flag of that asset are frozen.

## Disposal

```powershell
assetcraft dispose LAP-001 --date 30.04.2026 --proceeds "150,00" --note "an Anna verkauft"
```

Shows the disposal-year AfA, the book value and the gain or loss. The disposal-year AfA comes through `afa --emit` as usual; book the residual value and the proceeds in buchcraft yourself.

## Licences

```powershell
assetcraft license add "Office suite" --seats 5 --cost "660,00" --renews 01.03.2027 --key-location "Bitwarden: office admin"
assetcraft license assign "Office suite" "Joe Mocky"
assetcraft license unassign "Office suite" "Joe Mocky"
assetcraft license seats "Office suite" 6
assetcraft license audit             # over-allocated, unused, renewals due
```

Never store the licence key itself; assetcraft refuses something that looks like a key.

## Deadlines and expiries

```powershell
assetcraft deadline add "TLS mockfirma.at" --due 28.11.2026 --kind certificate
assetcraft deadline add "Pickerl" --due 05.11.2027 --kind inspection --tag CAR-001
assetcraft expiries --days 60        # warranties, licence renewals, deadlines; overdue first
assetcraft deadline done 3
```

## Maintenance, labels, import

```powershell
assetcraft maintenance CAR-001 service --cost "384,00" --note "Jahresservice"
assetcraft label GOL-002 D:\Temp\gol-002.svg          # 60 x 25 mm, QR code ASSET:GOL-002
assetcraft import D:\Temp\inventory.csv --dry-run      # tag;name;category;in_service;cost[;serial;location;holder]
assetcraft import D:\Temp\inventory.csv
```

The import is all-or-nothing: one bad row and nothing is stored.

## Troubleshooting

- **"AfA basis is frozen"**: AfA for that asset was already sent to buchcraft; correct it there with a Storno and register a corrected asset.
- **"needs at least 8 years"**: cars (EStG section 8(6)).
- **"looks like a licence key"**: store where the key lives, not the key.
- **MCP cannot write the label or read the CSV**: start the server with `--allow-path <folder>`.
