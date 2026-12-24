//! formcraft-app: Native eframe/egui desktop studio for FormCraft.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_biz::bus::Bus;
use craft_biz_ui::bookend::{self, Bar, Spec};
use craft_biz_ui::menu::Item;
use craft_biz_ui::theme::{self, tokens};
use eframe::egui::{self, Color32, RichText};
use formcraft_core::{dispatch, Command, Confinement, Ctx, NewResponse};
use formcraft_store::Store;
use serde_json::{json, Value};
use std::path::PathBuf;

pub mod suite;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormView {
    Forms,
    Responses,
    NpsAnalytics,
    BusSignals,
}

type View = FormView;

pub struct FormCraftApp {
    ctx: Ctx,
    view: View,
    selected_form: Option<String>,
    forms_list: Vec<Value>,
    responses_list: Vec<Value>,
    nps_summary: Option<Value>,
    status_msg: String,
    bar: Bar,
    dark: bool,
    lang_de: bool,
    zoom: f32,
    form_id: String,
    form_title: String,
    form_desc: String,
    export_csv: Option<String>,
    /// On the suite shell: no own header row (the shell has the rail, the
    /// menus and the status bar).
    suite: bool,
}

pub fn default_db() -> PathBuf {
    if let Ok(p) = std::env::var("FORMCRAFT_DB") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("formcraft")
        .join("formcraft.db")
}

impl FormCraftApp {
    pub fn open(db_path: PathBuf) -> Result<Self, String> {
        if let Some(parent) = db_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let store = Store::open(&db_path)
            .map_err(|e| format!("Failed to open formcraft DB at {}: {e}", db_path.display()))?;
        let ctx = Ctx {
            store,
            confinement: Confinement(None),
            bus: Bus::new(Bus::default_root()),
            actor: "desktop".to_string(),
        };
        let mut app = Self::new(ctx);
        if app.forms_list.is_empty() {
            app.load_sample();
        }
        Ok(app)
    }

    pub fn open_default() -> Result<Self, String> {
        Self::open(default_db())
    }

    pub fn set_view(&mut self, view: FormView) {
        self.view = view;
    }

    pub fn set_lang_de(&mut self, de: bool) {
        self.lang_de = de;
    }

    pub fn render_embedded(&mut self, ui: &mut egui::Ui) {
        self.dark = ui.visuals().dark_mode;
        self.render_body(ui, false);
    }

    fn new(ctx: Ctx) -> Self {
        let mut app = Self {
            ctx,
            view: View::Forms,
            selected_form: None,
            forms_list: Vec::new(),
            responses_list: Vec::new(),
            nps_summary: None,
            status_msg: "Ready".to_string(),
            bar: Bar::new(),
            dark: true,
            lang_de: false,
            zoom: 1.0,
            form_id: String::new(),
            form_title: String::new(),
            form_desc: String::new(),
            export_csv: None,
            suite: false,
        };
        app.reload();
        app
    }

    fn reload(&mut self) {
        if let Ok(res) = dispatch(&Command::FormList, &mut self.ctx) {
            if let Some(arr) = res.get("forms").and_then(|v| v.as_array()) {
                self.forms_list = arr.clone();
                if self.selected_form.is_none() && !self.forms_list.is_empty() {
                    self.selected_form = self.forms_list[0]
                        .get("id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                }
            }
        }
        if let Some(ref fid) = self.selected_form {
            if let Ok(res) = dispatch(
                &Command::ResponsesList {
                    form_id: fid.clone(),
                },
                &mut self.ctx,
            ) {
                if let Some(arr) = res.get("responses").and_then(|v| v.as_array()) {
                    self.responses_list = arr.clone();
                }
            }
            if let Ok(res) = dispatch(
                &Command::FormNps {
                    form_id: fid.clone(),
                },
                &mut self.ctx,
            ) {
                self.nps_summary = res.get("nps_report").cloned();
            }
        }
    }
}

impl FormCraftApp {
    fn paint_menu(&mut self, ui: &mut egui::Ui) {
        let docs = bookend::repo_docs(env!("CARGO_MANIFEST_DIR"));
        let spec = Spec {
            name: "FormCraft",
            version: env!("CARGO_PKG_VERSION"),
            description: "Forms, responses, and the loopback collector.",
            repository: "https://github.com/sandraschi/formcraft",
            docs: &docs,
            dark: self.dark,
            zoom: self.zoom,
            lang_de: self.lang_de,
            file: vec![
                Item::action(
                    bookend::t(
                        self.lang_de,
                        "Northwind-Beispiel laden",
                        "Load Northwind sample",
                    ),
                    "app.sample",
                ),
                Item::action(
                    bookend::t(self.lang_de, "Aktualisieren", "Refresh"),
                    "app.refresh",
                ),
            ],
            view: vec![
                Item::action(bookend::t(self.lang_de, "Formulare", "Forms"), "view.forms")
                    .checked(self.view == View::Forms),
                Item::action(
                    bookend::t(self.lang_de, "Antworten", "Responses"),
                    "view.responses",
                )
                .checked(self.view == View::Responses),
                Item::action("NPS", "view.nps").checked(self.view == View::NpsAnalytics),
                Item::action(
                    bookend::t(self.lang_de, "Bus-Signale", "Bus signals"),
                    "view.bus",
                )
                .checked(self.view == View::BusSignals),
            ],
            middle: Vec::new(),
        };
        let change = self.bar.show(ui, &spec);
        if let Some(dark) = change.dark {
            self.dark = dark;
        }
        if let Some(zoom) = change.zoom {
            self.zoom = zoom;
        }
        if let Some(lang_de) = change.lang_de {
            self.lang_de = lang_de;
        }
        match change.action.as_deref() {
            Some("app.refresh") => self.reload(),
            Some("app.sample") => self.load_sample(),
            Some("view.forms") => self.view = View::Forms,
            Some("view.responses") => self.view = View::Responses,
            Some("view.nps") => self.view = View::NpsAnalytics,
            Some("view.bus") => self.view = View::BusSignals,
            _ => {}
        }
    }

    fn define_form(&mut self) {
        let id = self.form_id.trim().to_string();
        let title = self.form_title.trim().to_string();
        if id.is_empty() || title.is_empty() {
            self.status_msg = "Form id and title are required.".into();
            return;
        }
        let schema = json!({
            "nps": {"type": "integer", "minimum": 0, "maximum": 10},
            "comment": {"type": "string"}
        });
        match dispatch(
            &Command::FormDefine {
                id: id.clone(),
                title,
                description: self.form_desc.trim().to_string(),
                schema,
            },
            &mut self.ctx,
        ) {
            Ok(_) => {
                self.status_msg = format!("Form {id} saved.");
                self.selected_form = Some(id);
                self.form_id.clear();
                self.form_title.clear();
                self.form_desc.clear();
                self.reload();
            }
            Err(e) => self.status_msg = e,
        }
    }

    fn load_sample(&mut self) {
        if self.forms_list.is_empty() {
            let schema = json!({
                "nps": {"type": "integer", "minimum": 0, "maximum": 10},
                "comment": {"type": "string"}
            });
            if let Err(e) = dispatch(
                &Command::FormDefine {
                    id: "NW-NPS".into(),
                    title: "Northwind customer pulse (DEMO)".into(),
                    description: "DEMO. Northwind Traders sample. Not a real survey.".into(),
                    schema,
                },
                &mut self.ctx,
            ) {
                self.status_msg = e;
                return;
            }
            self.selected_form = Some("NW-NPS".into());
            self.reload();
        }
        let Some(fid) = self.selected_form.clone() else {
            self.status_msg = "Select a form first.".into();
            return;
        };
        if !self.responses_list.is_empty() {
            self.status_msg = "Sample load only fills a form that has no responses yet.".into();
            return;
        }
        let responses = vec![
            sample("DEMO-ALFKI", 9, "DEMO. Alfreds Futterkiste. Fast delivery."),
            sample(
                "DEMO-ANATR",
                7,
                "DEMO. Ana Trujillo. Fine, nothing special.",
            ),
            sample(
                "DEMO-CENTC",
                3,
                "DEMO. Centro comercial. The crate arrived damaged.",
            ),
        ];
        match dispatch(
            &Command::ResponsesImport {
                form_id: fid.clone(),
                responses,
            },
            &mut self.ctx,
        ) {
            Ok(_) => {
                self.status_msg = format!("Loaded 3 labelled DEMO responses into {fid}.");
                self.reload();
            }
            Err(e) => self.status_msg = e,
        }
    }

    fn export_responses(&mut self) {
        let Some(fid) = self.selected_form.clone() else {
            self.status_msg = "Select a form first.".into();
            return;
        };
        let mut csv = String::from("id,account,nps,sentiment,submitted_at,answers\n");
        for r in &self.responses_list {
            let id = r.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
            let account = csv_cell(r.get("account_id").and_then(|v| v.as_str()).unwrap_or(""));
            let nps = r
                .get("nps_score")
                .and_then(|v| v.as_i64())
                .map(|n| n.to_string())
                .unwrap_or_default();
            let sent = r
                .get("sentiment")
                .and_then(|v| v.as_f64())
                .map(|n| format!("{n:.2}"))
                .unwrap_or_default();
            let when = csv_cell(r.get("submitted_at").and_then(|v| v.as_str()).unwrap_or(""));
            let answers = csv_cell(&r.get("answers").map(|v| v.to_string()).unwrap_or_default());
            csv.push_str(&format!("{id},{account},{nps},{sent},{when},{answers}\n"));
        }
        self.status_msg = format!("CSV for {fid} is below. Nothing was uploaded.");
        self.export_csv = Some(csv);
    }
}

fn csv_cell(value: &str) -> String {
    if value.contains([',', '"', '\n']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_string()
    }
}

fn sample(account: &str, nps: i64, comment: &str) -> NewResponse {
    NewResponse {
        account_id: Some(account.to_string()),
        answers: json!({ "comment": comment }),
        nps_score: Some(nps),
    }
}

impl eframe::App for FormCraftApp {
    /// This window has no central panel, so the clear colour is its background.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        theme::apply(ui.ctx(), self.dark);
        self.paint_menu(ui);
        self.render_body(ui, true);
    }
}

impl FormCraftApp {
    fn render_body(&mut self, ui: &mut egui::Ui, standalone: bool) {
        if !self.suite {
            ui.horizontal(|ui| {
                ui.heading(
                    RichText::new("FormCraft Studio")
                        .color(Color32::from_rgb(56, 189, 248))
                        .strong(),
                );
                ui.separator();
                if ui
                    .selectable_label(
                        self.view == View::Forms,
                        bookend::t(self.lang_de, "Formulare", "Forms"),
                    )
                    .clicked()
                {
                    self.view = View::Forms;
                }
                if ui
                    .selectable_label(
                        self.view == View::Responses,
                        bookend::t(self.lang_de, "Antworten", "Responses"),
                    )
                    .clicked()
                {
                    self.view = View::Responses;
                }
                if ui
                    .selectable_label(
                        self.view == View::NpsAnalytics,
                        bookend::t(self.lang_de, "NPS-Auswertung", "NPS Analytics"),
                    )
                    .clicked()
                {
                    self.view = View::NpsAnalytics;
                }
                if ui
                    .selectable_label(
                        self.view == View::BusSignals,
                        bookend::t(self.lang_de, "Bus-Signale", "Bus Signals"),
                    )
                    .clicked()
                {
                    self.view = View::BusSignals;
                }
                ui.separator();
                if ui
                    .button(bookend::t(self.lang_de, "Aktualisieren", "Refresh"))
                    .clicked()
                {
                    self.reload();
                }
                if standalone {
                    let theme_label = if self.dark {
                        bookend::t(self.lang_de, "Helles Thema", "Light theme")
                    } else {
                        bookend::t(self.lang_de, "Dunkles Thema", "Dark theme")
                    };
                    if ui.button(theme_label).clicked() {
                        self.dark = !self.dark;
                        theme::apply(ui.ctx(), self.dark);
                    }
                }
                ui.label(
                    RichText::new(&self.status_msg)
                        .monospace()
                        .color(Color32::from_rgb(52, 211, 153)),
                );
            });

            ui.separator();
        }

        match self.view {
            View::Forms => {
                let mut switch_to = None;
                ui.horizontal(|ui| {
                    ui.label("Selected Form:");
                    for f in &self.forms_list {
                        let id = f.get("id").and_then(|v| v.as_str()).unwrap_or("");
                        let title = f.get("title").and_then(|v| v.as_str()).unwrap_or(id);
                        let is_sel = self.selected_form.as_deref() == Some(id);
                        if ui.selectable_label(is_sel, title).clicked() {
                            switch_to = Some(id.to_string());
                        }
                    }
                });
                if let Some(new_id) = switch_to {
                    self.selected_form = Some(new_id);
                    self.reload();
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let id_l = ui.label("Id");
                    ui.add(egui::TextEdit::singleline(&mut self.form_id).desired_width(90.0))
                        .labelled_by(id_l.id);
                    let title_l = ui.label("Title");
                    ui.add(egui::TextEdit::singleline(&mut self.form_title).desired_width(180.0))
                        .labelled_by(title_l.id);
                    let desc_l = ui.label("Description");
                    ui.add(egui::TextEdit::singleline(&mut self.form_desc).desired_width(220.0))
                        .labelled_by(desc_l.id);
                    if ui.button("Create form").clicked() {
                        self.define_form();
                    }
                    if ui.button("Load Northwind sample").clicked() {
                        self.load_sample();
                    }
                });
                ui.label(RichText::new("An NPS form stores a 0-10 score and a comment. Sample answers are labelled DEMO.").color(tokens(self.dark).text_weak));
                ui.add_space(8.0);
                egui::Grid::new("forms_table")
                    .striped(true)
                    .spacing([16.0, 8.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("ID").strong());
                        ui.label(RichText::new("Title").strong());
                        ui.label(RichText::new("Description").strong());
                        ui.end_row();

                        for f in &self.forms_list {
                            let id = f.get("id").and_then(|v| v.as_str()).unwrap_or("");
                            let title = f.get("title").and_then(|v| v.as_str()).unwrap_or("");
                            let desc = f.get("description").and_then(|v| v.as_str()).unwrap_or("");
                            ui.monospace(id);
                            ui.label(title);
                            ui.label(desc);
                            ui.end_row();
                        }
                    });
            }
            View::Responses => {
                ui.heading(format!(
                    "{} {}",
                    bookend::t(self.lang_de, "Antworten für", "Responses for"),
                    self.selected_form.as_deref().unwrap_or(bookend::t(
                        self.lang_de,
                        "keines",
                        "none"
                    ))
                ));
                if ui
                    .button(bookend::t(
                        self.lang_de,
                        "Antworten als CSV exportieren",
                        "Export responses CSV",
                    ))
                    .clicked()
                {
                    self.export_responses();
                }
                if let Some(csv) = &self.export_csv {
                    egui::ScrollArea::vertical()
                        .max_height(120.0)
                        .show(ui, |ui| {
                            ui.code(csv);
                        });
                }
                egui::Grid::new("responses_grid")
                    .striped(true)
                    .spacing([14.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new("ID").strong());
                        ui.label(RichText::new("Account").strong());
                        ui.label(RichText::new("NPS").strong());
                        ui.label(RichText::new("Sentiment").strong());
                        ui.label(RichText::new("Submitted At").strong());
                        ui.end_row();

                        for r in &self.responses_list {
                            let id = r.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
                            let acc = r.get("account_id").and_then(|v| v.as_str()).unwrap_or("-");
                            let nps = r
                                .get("nps_score")
                                .and_then(|v| v.as_i64())
                                .map(|s| s.to_string())
                                .unwrap_or_else(|| "-".to_string());
                            let sent = r.get("sentiment").and_then(|v| v.as_f64()).unwrap_or(0.0);
                            let sub = r.get("submitted_at").and_then(|v| v.as_str()).unwrap_or("");

                            ui.monospace(id.to_string());
                            ui.monospace(acc);
                            ui.label(nps);
                            ui.label(format!("{sent:.2}"));
                            ui.label(sub);
                            ui.end_row();
                        }
                    });
            }
            View::NpsAnalytics => {
                ui.heading(format!(
                    "{} {}",
                    bookend::t(
                        self.lang_de,
                        "NPS-Auswertung:",
                        "NPS & Sentiment Scorecard:"
                    ),
                    self.selected_form.as_deref().unwrap_or(bookend::t(
                        self.lang_de,
                        "keines",
                        "none"
                    ))
                ));
                if let Some(ref report) = self.nps_summary {
                    let total = report
                        .get("total_responses")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    let nps = report.get("nps").and_then(|v| v.as_f64()).unwrap_or(0.0);
                    let sent = report
                        .get("avg_sentiment")
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0);
                    let p = report
                        .get("promoters")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);
                    let pass = report.get("passives").and_then(|v| v.as_u64()).unwrap_or(0);
                    let d = report
                        .get("detractors")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0);

                    ui.group(|ui| {
                        ui.label(format!("Total Responses: {total}"));
                        ui.label(RichText::new(format!("Net Promoter Score: {nps:.1}")).size(18.0).color(Color32::from_rgb(56, 189, 248)).strong());
                        ui.label(format!("Average Sentiment: {sent:.2}"));
                        ui.label(format!("Breakdown: {p} Promoters (9-10) · {pass} Passives (7-8) · {d} Detractors (0-6)"));
                    });

                    if ui.button("Route Detractors to GainCraft").clicked() {
                        if let Some(ref fid) = self.selected_form {
                            if let Ok(res) = dispatch(
                                &Command::RouteDetractors {
                                    form_id: fid.clone(),
                                },
                                &mut self.ctx,
                            ) {
                                let routed = res
                                    .get("routed_detractors")
                                    .and_then(|v| v.as_u64())
                                    .unwrap_or(0);
                                self.status_msg =
                                    format!("Routed {routed} detractors to GainCraft bus inbox");
                            }
                        }
                    }
                    if ui
                        .button(bookend::t(
                            self.lang_de,
                            "Anfragen als Leads an DealCraft",
                            "Send enquiries to DealCraft as leads",
                        ))
                        .on_hover_text("responses with an e-mail answer, each once")
                        .clicked()
                    {
                        if let Some(ref fid) = self.selected_form {
                            self.status_msg = match dispatch(
                                &Command::RouteLeads {
                                    form_id: fid.clone(),
                                },
                                &mut self.ctx,
                            ) {
                                Ok(res) => format!(
                                    "Sent {} leads to DealCraft ({} without e-mail skipped)",
                                    res["routed_leads"].as_u64().unwrap_or(0),
                                    res["skipped_without_email"].as_u64().unwrap_or(0)
                                ),
                                Err(e) => e,
                            };
                        }
                    }
                } else {
                    ui.label(bookend::t(
                        self.lang_de,
                        "Keine Antworten für dieses Formular.",
                        "No responses available for this form.",
                    ));
                }
            }
            View::BusSignals => {
                ui.heading(bookend::t(
                    self.lang_de,
                    "FormCraft Bus-Dock",
                    "FormCraft Bus Dock",
                ));
                ui.label(bookend::t(
                    self.lang_de,
                    "Ereignisse: `signal.negative` -> `gaincraft`, `form.submitted` -> `dealcraft`",
                    "Events emitted: `signal.negative` -> `gaincraft`, `form.submitted` -> `dealcraft`",
                ));
                if ui
                    .button(bookend::t(
                        self.lang_de,
                        "FormCraft-Eingang abholen",
                        "Drain FormCraft Inbox",
                    ))
                    .clicked()
                {
                    let _ = dispatch(&Command::InboxDrain, &mut self.ctx);
                    self.status_msg = "Inbox drained".to_string();
                }
            }
        }
    }
}
