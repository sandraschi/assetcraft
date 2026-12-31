#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! `assetcraft-app`: the AssetCraft window on the craft-biz-ui suite shell.
//! `assetcraft-app --classic` opens the earlier bookend window.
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
    let raw: Vec<String> = std::env::args().collect();
    if !raw.iter().any(|a| a == "--classic") {
        suite_window(raw);
        return Ok(());
    }
    let cli = Cli::parse_from(raw.iter().filter(|a| *a != "--classic"));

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

/// The standard craft window (suite shell).
fn suite_window(raw: Vec<String>) {
    use assetcraft_app::suite::{settings_file, AssetSuite};
    use craft_biz_ui::app::{self, Args, Shell};
    let args = match Args::parse_from(raw.into_iter().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(if e == app::HELP { 0 } else { 2 });
        }
    };
    let db = args.db.clone().unwrap_or_else(default_db);
    let suite = match AssetSuite::open(db) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("assetcraft: {e}");
            std::process::exit(1);
        }
    };
    let settings = settings_file();
    if let Some(parent) = settings.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut sh = Shell::new(suite, Some(settings)).with_args(&args);
    if args.smoke {
        match sh.smoke() {
            Ok(v) => {
                println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("smoke: {e}");
                std::process::exit(1);
            }
        }
    }
    if let Err(e) = sh.run(args.size.or(Some((1240.0, 800.0)))) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
