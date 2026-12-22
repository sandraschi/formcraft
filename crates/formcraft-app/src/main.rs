//! formcraft-app: Standalone binary entrypoint for FormCraft Studio.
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
