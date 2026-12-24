//! AssetCraft on the craft-biz-ui suite shell: the five tabs sit in the rail;
//! menus, zoom, skins, language, the Help Center, the command palette, the
//! signals dock and the shared chat dock come from the shell, like in every
//! other back-office craft.
//!
//! The tabs are drawn by [`AssetCraftApp`], the same code SMBCraft embeds.
//! `assetcraft-app --classic` still opens the earlier bookend window.

use crate::{AssetCraftApp, AssetTab};
use assetcraft_core::{dispatch, Command, Confinement, Ctx};
use assetcraft_store::Registry;
use craft_biz::bus::Bus;
use craft_biz_ui::app::{AppMenus, Frame, NavEntry, SuiteApp, Wiring};
use craft_biz_ui::help::{AppInfo, Doc};
use craft_biz_ui::menu::Item;
use craft_biz_ui::Tone;
use eframe::egui::Ui;
use serde_json::{json, Value};
use std::path::PathBuf;

/// Rail order; a tab's index is its place here.
pub const VIEWS: [AssetTab; 5] = [
    AssetTab::Assets,
    AssetTab::AfaDepreciation,
    AssetTab::Licenses,
    AssetTab::Expiries,
    AssetTab::Labels,
];

/// Tools that only read; the chat runs them without asking.
const READ_ONLY: &[&str] = &[
    "asset_status",
    "asset_list",
    "asset_show",
    "asset_afa_schedule",
    "asset_afa_year",
    "asset_category_list",
    "asset_license_list",
    "asset_license_seats",
    "asset_license_audit",
    "asset_expiries",
];

const PALETTE: &str = "command palette (Ctrl+K)";

/// Where each tool is done in the window (craft_biz_ui::coverage).
pub const COVERAGE: &[(&str, &str)] = &[
    ("asset_status", "status bar and the figures above the tabs"),
    ("asset_add", "Assets: new asset row"),
    ("asset_list", "Assets: registry table"),
    ("asset_show", "Assets: selected asset"),
    ("asset_update", PALETTE),
    ("asset_dispose", PALETTE),
    (
        "asset_afa_schedule",
        "Depreciation: schedule of the selected asset",
    ),
    ("asset_afa_year", "Depreciation: year"),
    (
        "asset_maintenance_add",
        "Assets: maintenance of the selected asset",
    ),
    ("asset_category_list", "Assets: category filter"),
    ("asset_category_set", PALETTE),
    ("asset_gwg_limit", PALETTE),
    ("asset_license_add", "Licenses: new license"),
    ("asset_license_list", "Licenses: table"),
    ("asset_license_assign", "Licenses: assign a seat"),
    ("asset_license_unassign", "Licenses: unassign"),
    ("asset_license_seats", "Licenses: seats column"),
    ("asset_license_audit", PALETTE),
    ("asset_deadline_add", "Expiries: new deadline"),
    ("asset_deadline_done", "Expiries: done"),
    ("asset_expiries", "Expiries: list"),
    ("asset_label", "Labels: QR label of an asset"),
    ("asset_import_csv", PALETTE),
    ("asset_drain_inbox", "Signals dock: Drain"),
    ("asset_demo_seed", "File > Load demo inventory"),
];

fn index_of(tab: AssetTab) -> usize {
    VIEWS.iter().position(|v| *v == tab).unwrap_or(0)
}

pub struct AssetSuite {
    app: AssetCraftApp,
    /// A second connection to the same database for tool calls (palette,
    /// chat, signals dock); the window reloads after each call.
    ctx: Ctx,
    last_view: usize,
    last_search: String,
}

impl AssetSuite {
    pub fn open(db: PathBuf) -> Result<AssetSuite, String> {
        let mut app = AssetCraftApp::open(db.clone())?;
        app.suite = true;
        let reg = Registry::open(&db)
            .map_err(|e| format!("Failed to open assetcraft DB at {}: {e}", db.display()))?;
        let ctx = Ctx {
            reg,
            confinement: Confinement(None),
            bus: Bus::new(Bus::default_root()),
        };
        let last_view = index_of(app.current_tab);
        Ok(AssetSuite {
            app,
            ctx,
            last_view,
            last_search: String::new(),
        })
    }
}

/// Settings file of the window (zoom, theme, skin, language, layout).
pub fn settings_file() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("assetcraft").join("suite.json")
}

impl SuiteApp for AssetSuite {
    fn name(&self) -> &'static str {
        "AssetCraft"
    }

    fn id(&self) -> &'static str {
        "assetcraft"
    }

    fn tone(&self) -> Tone {
        Tone::Accent
    }

    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    fn tools(&self) -> Vec<Value> {
        assetcraft_core::tools()
            .into_iter()
            .map(|mut t| {
                let name = t["name"].as_str().unwrap_or_default().to_string();
                if READ_ONLY.contains(&name.as_str()) {
                    t["annotations"] = json!({ "readOnlyHint": true });
                }
                t
            })
            .collect()
    }

    fn call(&mut self, tool: &str, args: &Value) -> Result<Value, String> {
        let name = craft_biz::mcp::normalize_tool_name(tool);
        let cmd = Command::from_tool(&name, args)?;
        let out = dispatch(&mut self.ctx, cmd);
        self.app.reload_data();
        out
    }

    fn reload(&mut self) -> Result<(), String> {
        self.app.reload_data();
        Ok(())
    }

    fn nav(&self, f: &Frame) -> Vec<NavEntry> {
        vec![
            NavEntry::new("A", f.t("Anlagen", "Assets"))
                .view(0)
                .group(f.t("Inventar", "Inventory"))
                .badge(self.app.assets.len(), Tone::Neutral),
            NavEntry::new("D", f.t("Abschreibung (AfA)", "Depreciation")).view(1),
            NavEntry::new("L", f.t("Lizenzen", "Licenses"))
                .view(2)
                .badge(self.app.licenses.len(), Tone::Neutral),
            NavEntry::new("F", f.t("Fristen", "Expiries"))
                .view(3)
                .badge(self.app.deadlines.len(), Tone::Warn),
            NavEntry::new("Q", f.t("Etiketten", "Labels")).view(4),
        ]
    }

    fn view(&mut self, ui: &mut Ui, view: usize, f: &mut Frame) {
        if view != self.last_view {
            self.app.current_tab = VIEWS.get(view).copied().unwrap_or(AssetTab::Assets);
        }
        self.app.lang_de = f.lang_de;
        self.app.dark = f.dark;
        if f.search != self.last_search {
            self.last_search.clone_from(&f.search);
            self.app.set_search(&f.search);
        }
        self.app.render_body(ui, false);
        let now = index_of(self.app.current_tab);
        if now != view {
            f.goto(now);
        }
        self.last_view = now;
    }

    fn bus(&self) -> &Bus {
        &self.ctx.bus
    }

    fn wiring(&self) -> Wiring {
        (
            vec![(
                "candidate.hired",
                "HireCraft: a new hire needs equipment (one reminder each)",
            )],
            vec![(
                "asset.depreciation_due",
                "BuchCraft: the year's depreciation to book",
            )],
        )
    }

    fn drain_tool(&self) -> Option<&'static str> {
        Some("asset_drain_inbox")
    }

    fn status_info(&self) -> String {
        format!(
            "assets {} | licenses {} | {}",
            self.app.assets.len(),
            self.app.licenses.len(),
            self.app.status_msg.as_deref().unwrap_or("Ready")
        )
    }

    fn smoke_tool(&self) -> &'static str {
        "asset_status"
    }

    fn menus(&self, f: &Frame) -> AppMenus {
        AppMenus {
            file_new: vec![Item::action(
                f.t("Demo-Inventar laden", "Load demo inventory"),
                "app.demo",
            )],
            ..AppMenus::default()
        }
    }

    fn menu_action(&mut self, id: &str, _f: &mut Frame) {
        if id == "app.demo" {
            self.app.load_demo();
        }
    }

    fn save(&mut self) -> Result<String, String> {
        Ok("AssetCraft stores every change at once.".into())
    }

    fn close(&mut self) {
        self.app.current_tab = AssetTab::Assets;
    }

    fn info(&self) -> AppInfo {
        AppInfo {
            name: self.name().into(),
            version: self.version().into(),
            license: "MIT OR Apache-2.0".into(),
            description: "Assets, depreciation (AfA), software licenses, deadlines and QR labels."
                .into(),
            repository: "https://github.com/sandraschi/assetcraft".into(),
            ..AppInfo::default()
        }
    }

    fn help_md(&self) -> Option<&'static str> {
        Some(include_str!("../../../HELP.md"))
    }

    fn docs(&self) -> Vec<Doc> {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        vec![
            Doc::embedded(
                "README",
                root.join("README.md"),
                include_str!("../../../README.md"),
            ),
            Doc::embedded(
                "HELP",
                root.join("HELP.md"),
                include_str!("../../../HELP.md"),
            ),
        ]
    }

    /// Shared chat dock (Window > Chat, Ctrl+J) over the asset tools.
    fn chat(&self) -> bool {
        true
    }

    fn chat_selection(&mut self, view: usize) -> Option<Value> {
        Some(json!({
            "tab": format!("{:?}", VIEWS.get(view).copied().unwrap_or(AssetTab::Assets)),
            "selected_asset": self.app.selected_asset.as_ref().map(|a| a.tag.clone()),
        }))
    }

    fn chat_confirm_note(&self, tool: &str, _args: &Value) -> Option<String> {
        match craft_biz::mcp::normalize_tool_name(tool).as_str() {
            "asset_dispose" => {
                Some("Marks the asset as disposed and ends its depreciation.".into())
            }
            "asset_import_csv" => Some("Adds every row of the CSV file as an asset.".into()),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use craft_biz_ui::app::Shell;

    fn suite(tag: &str) -> (PathBuf, AssetSuite) {
        let dir =
            std::env::temp_dir().join(format!("assetcraft-suite-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = AssetSuite::open(dir.join("assets.db")).unwrap();
        (dir, s)
    }

    #[test]
    fn every_tool_has_a_place_in_the_window() {
        let (dir, s) = suite("coverage");
        craft_biz_ui::coverage::check(&s.tools(), COVERAGE).unwrap();
        let hint = |name: &str| {
            s.tools()
                .iter()
                .find(|t| t["name"] == name)
                .map(|t| t["annotations"]["readOnlyHint"] == json!(true))
        };
        assert_eq!(hint("asset_list"), Some(true));
        assert_eq!(hint("asset_dispose"), Some(false));
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn shell_smoke_passes_and_the_rail_has_every_tab() {
        let (dir, s) = suite("smoke");
        assert_eq!(s.nav(&Frame::idle()).len(), VIEWS.len());
        let mut sh = Shell::new(s, None);
        let v = sh.smoke().unwrap();
        assert_eq!(v["app"], "assetcraft");
        drop(sh);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tool_call_shows_up_in_the_window_at_once() {
        let (dir, mut s) = suite("call");
        let before = s.app.licenses.len();
        s.call(
            "asset_license_add",
            &json!({"name": "Mock Suite (mock)", "vendor": "Mockinger GmbH (mock)", "seats": 3}),
        )
        .unwrap();
        assert_eq!(s.app.licenses.len(), before + 1);
        assert!(s.call("asset_nope", &json!({})).is_err());
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
