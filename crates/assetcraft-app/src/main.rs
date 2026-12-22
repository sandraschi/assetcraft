//! `assetcraft-app`: Standalone binary entrypoint for AssetCraft.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use assetcraft_app::{default_db, AssetCraftApp};
use assetcraft_store::Registry;
use clap::Parser;
use craft_biz_ui::bookend;
use eframe::egui;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "assetcraft-app",
    version,
    about = "Desktop workstation for Asset Registry & AfA Depreciation"
)]
struct Cli {
    /// Database file path.
    #[arg(long)]
    db: Option<PathBuf>,
    /// Smoke test: open DB, verify schemas, and exit immediately.
    #[arg(long)]
    smoke: bool,
}

fn main() -> eframe::Result<()> {
    let cli = Cli::parse();

    if cli.smoke {
        let db_path = cli.db.unwrap_or_else(default_db);
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match Registry::open(&db_path) {
            Ok(reg) => {
                let _ = reg.assets(None, true, None);
                if let Err(e) = bookend::smoke("AssetCraft", env!("CARGO_PKG_VERSION"), "assets") {
                    eprintln!("smoke: menu: {e}");
                    std::process::exit(1);
                }
                println!("smoke: ok (assetcraft-app)");
                return Ok(());
            }
            Err(e) => {
                eprintln!("smoke: failed: {e}");
                std::process::exit(1);
            }
        }
    }

    let db_path = cli.db.unwrap_or_else(default_db);
    let state = match AssetCraftApp::open(db_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("assetcraft: {e}");
            std::process::exit(1);
        }
    };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("assetcraft - Asset Inventory & AfA Depreciation Workstation")
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([880.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "assetcraft-app",
        native_options,
        Box::new(|cc| {
            craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(state))
        }),
    )
}
