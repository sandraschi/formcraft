#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! formcraft-app: the FormCraft window on the craft-biz-ui suite shell.
//! `formcraft-app --classic` opens the earlier bookend window.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_biz::bus::Bus;
use craft_biz_ui::bookend;
use eframe::egui;
use formcraft_app::FormCraftApp;
use formcraft_core::{dispatch, Command, Confinement, Ctx};
use formcraft_store::Store;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if !args.iter().any(|a| a == "--classic") {
        suite_window(args);
        return;
    }
    classic_window(args);
}

/// The standard craft window (suite shell).
fn suite_window(raw: Vec<String>) {
    use craft_biz_ui::app::{self, Args, Shell};
    use formcraft_app::suite::{settings_file, FormSuite};
    let args = match Args::parse_from(raw.into_iter().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(if e == app::HELP { 0 } else { 2 });
        }
    };
    let db = args.db.clone().unwrap_or_else(formcraft_app::default_db);
    let suite = match FormSuite::open(db) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("formcraft-app: {e}");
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
    if let Err(e) = sh.run(args.size.or(Some((1200.0, 780.0)))) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn classic_window(args: Vec<String>) {
    if args.iter().any(|a| a == "--smoke") {
        let store = match Store::in_memory() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("smoke failed: {e}");
                std::process::exit(1);
            }
        };
        let mut ctx = Ctx {
            store,
            confinement: Confinement(None),
            bus: Bus::new(PathBuf::from("target/smoke_bus")),
            actor: "smoke".to_string(),
        };
        if dispatch(&Command::Status, &mut ctx).is_ok()
            && bookend::smoke("FormCraft", env!("CARGO_PKG_VERSION"), "forms").is_ok()
        {
            println!("smoke: ok (formcraft-app)");
            std::process::exit(0);
        } else {
            std::process::exit(1);
        }
    }

    let app = match FormCraftApp::open_default() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("formcraft-app: {e}");
            std::process::exit(1);
        }
    };

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("FormCraft - Survey, Response & NPS Studio")
            .with_inner_size([1100.0, 720.0]),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "formcraft-app",
        native_options,
        Box::new(|cc| {
            craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    );
}
