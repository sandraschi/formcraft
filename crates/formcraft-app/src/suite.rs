//! FormCraft on the craft-biz-ui suite shell: the four views sit in the rail;
//! menus, zoom, skins, language, the Help Center, the command palette, the
//! signals dock and the shared chat dock come from the shell, like in every
//! other back-office craft.
//!
//! The views are drawn by [`FormCraftApp`], the same code SMBCraft embeds.
//! `formcraft-app --classic` still opens the earlier bookend window.

use crate::{FormCraftApp, FormView};
use craft_biz::bus::Bus;
use craft_biz_ui::app::{AppMenus, Frame, NavEntry, SuiteApp, Wiring};
use craft_biz_ui::help::{AppInfo, Doc};
use craft_biz_ui::menu::Item;
use craft_biz_ui::Tone;
use eframe::egui::Ui;
use formcraft_core::{dispatch, Command};
use serde_json::{json, Value};
use std::path::PathBuf;

/// Rail order; a view's index is its place here.
pub const VIEWS: [FormView; 4] = [
    FormView::Forms,
    FormView::Responses,
    FormView::NpsAnalytics,
    FormView::BusSignals,
];

/// Tools that only read; the chat runs them without asking.
const READ_ONLY: &[&str] = &[
    "form_status",
    "form_validate",
    "form_list",
    "form_get",
    "form_responses_list",
    "form_nps",
    "form_report",
];

/// Where each tool is done in the window (craft_biz_ui::coverage).
pub const COVERAGE: &[(&str, &str)] = &[
    ("form_status", "status bar"),
    ("form_define", "Forms view: New form"),
    ("form_validate", "command palette (Ctrl+K)"),
    ("form_list", "Forms view: form picker"),
    ("form_get", "Forms view: selected form"),
    (
        "form_responses_import",
        "File > Load Northwind sample; command palette",
    ),
    ("form_responses_list", "Responses view"),
    ("form_nps", "NPS view"),
    ("form_report", "Responses view: CSV"),
    ("form_route_detractors", "NPS view: Route detractors"),
    ("form_route_leads", "NPS view: Leads to DealCraft"),
    ("form_inbox_drain", "Signals dock: Drain"),
];

fn index_of(view: FormView) -> usize {
    VIEWS.iter().position(|v| *v == view).unwrap_or(0)
}

pub struct FormSuite {
    app: FormCraftApp,
    /// The view drawn last frame: a different one this frame means the user
    /// navigated in the shell; the same means the app may have moved itself.
    last_view: usize,
}

impl FormSuite {
    pub fn new(mut app: FormCraftApp) -> FormSuite {
        app.suite = true;
        let last_view = index_of(app.view);
        FormSuite { app, last_view }
    }

    pub fn open(db: PathBuf) -> Result<FormSuite, String> {
        FormCraftApp::open(db).map(FormSuite::new)
    }
}

/// Settings file of the window (zoom, theme, skin, language, layout).
pub fn settings_file() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("formcraft").join("suite.json")
}

impl SuiteApp for FormSuite {
    fn name(&self) -> &'static str {
        "FormCraft"
    }

    fn id(&self) -> &'static str {
        "formcraft"
    }

    fn tone(&self) -> Tone {
        Tone::Info
    }

    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    fn tools(&self) -> Vec<Value> {
        formcraft_core::tools()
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
        let out = dispatch(&cmd, &mut self.app.ctx);
        self.app.reload();
        out
    }

    fn reload(&mut self) -> Result<(), String> {
        self.app.reload();
        Ok(())
    }

    fn nav(&self, f: &Frame) -> Vec<NavEntry> {
        vec![
            NavEntry::new("F", f.t("Formulare", "Forms"))
                .view(0)
                .group(f.t("Formulare", "Forms"))
                .badge(self.app.forms_list.len(), Tone::Neutral),
            NavEntry::new("A", f.t("Antworten", "Responses"))
                .view(1)
                .badge(self.app.responses_list.len(), Tone::Neutral),
            NavEntry::new("N", f.t("NPS-Auswertung", "NPS analytics")).view(2),
            NavEntry::new("B", f.t("Bus-Signale", "Bus signals"))
                .view(3)
                .group(f.t("Verbindungen", "Connections")),
        ]
    }

    fn view(&mut self, ui: &mut Ui, view: usize, f: &mut Frame) {
        if view != self.last_view {
            self.app.view = VIEWS.get(view).copied().unwrap_or(FormView::Forms);
        }
        self.app.lang_de = f.lang_de;
        self.app.dark = f.dark;
        self.app.render_body(ui, false);
        let now = index_of(self.app.view);
        if now != view {
            f.goto(now);
        }
        self.last_view = now;
    }

    fn bus(&self) -> &Bus {
        &self.app.ctx.bus
    }

    fn wiring(&self) -> Wiring {
        (
            Vec::new(),
            vec![
                (
                    "signal.negative",
                    "GainCraft: a detractor answer (NPS 0 to 6) for the account",
                ),
                ("form.submitted", "DealCraft: a lead from a form answer"),
            ],
        )
    }

    fn drain_tool(&self) -> Option<&'static str> {
        Some("form_inbox_drain")
    }

    fn status_info(&self) -> String {
        format!(
            "forms {} | responses {} | {}",
            self.app.forms_list.len(),
            self.app.responses_list.len(),
            self.app.status_msg
        )
    }

    fn smoke_tool(&self) -> &'static str {
        "form_status"
    }

    fn menus(&self, f: &Frame) -> AppMenus {
        AppMenus {
            file_new: vec![Item::action(
                f.t("Northwind-Beispiel laden", "Load Northwind sample"),
                "app.sample",
            )],
            ..AppMenus::default()
        }
    }

    fn menu_action(&mut self, id: &str, _f: &mut Frame) {
        if id == "app.sample" {
            self.app.load_sample();
        }
    }

    fn save(&mut self) -> Result<String, String> {
        Ok("FormCraft stores every change at once.".into())
    }

    fn close(&mut self) {
        self.app.view = FormView::Forms;
    }

    fn info(&self) -> AppInfo {
        AppInfo {
            name: self.name().into(),
            version: self.version().into(),
            license: "MIT OR Apache-2.0".into(),
            description: "Forms, responses, NPS and the loopback collector.".into(),
            repository: "https://github.com/sandraschi/formcraft".into(),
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
            Doc::embedded(
                "PRD",
                root.join("docs/PRD.md"),
                include_str!("../../../docs/PRD.md"),
            ),
            Doc::embedded(
                "Latest changes",
                root.join("CHANGELOG_LATEST.md"),
                include_str!("../../../CHANGELOG_LATEST.md"),
            ),
        ]
    }

    /// Shared chat dock (Window > Chat, Ctrl+J) over the form tools.
    fn chat(&self) -> bool {
        true
    }

    fn chat_selection(&mut self, view: usize) -> Option<Value> {
        Some(json!({
            "view": format!("{:?}", VIEWS.get(view).copied().unwrap_or(FormView::Forms)),
            "selected_form": self.app.selected_form,
        }))
    }

    fn chat_confirm_note(&self, tool: &str, _args: &Value) -> Option<String> {
        match craft_biz::mcp::normalize_tool_name(tool).as_str() {
            "form_route_detractors" => {
                Some("Sends one signal per detractor answer to GainCraft.".into())
            }
            "form_route_leads" => Some("Sends leads to DealCraft.".into()),
            _ => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use craft_biz_ui::app::Shell;

    fn suite(tag: &str) -> (PathBuf, FormSuite) {
        let dir =
            std::env::temp_dir().join(format!("formcraft-suite-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let s = FormSuite::open(dir.join("forms.db")).unwrap();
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
        assert_eq!(hint("form_nps"), Some(true));
        assert_eq!(hint("form_route_leads"), Some(false));
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn shell_smoke_passes_and_the_rail_has_every_view() {
        let (dir, s) = suite("smoke");
        assert_eq!(s.nav(&Frame::idle()).len(), VIEWS.len());
        let mut sh = Shell::new(s, None);
        let v = sh.smoke().unwrap();
        assert_eq!(v["app"], "formcraft");
        drop(sh);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tool_call_reaches_the_store_and_the_views() {
        let (dir, mut s) = suite("call");
        let before = s.app.forms_list.len();
        s.call(
            "form_define",
            &json!({"id": "mock_form", "title": "Mock form", "description": "", "schema": {"nps": {"type": "integer"}}}),
        )
        .unwrap();
        assert_eq!(s.app.forms_list.len(), before + 1);
        assert!(s.call("form_nope", &json!({})).is_err());
        drop(s);
        let _ = std::fs::remove_dir_all(dir);
    }
}
