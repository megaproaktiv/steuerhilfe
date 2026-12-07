use crate::model::*;
use crate::seed;
use eframe::egui::{self, Align, Color32, Layout, Margin, RichText, Sense, Stroke, TextEdit, TextStyle, Vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use std::collections::HashMap;
use std::path::PathBuf;

const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);
const CALC: Color32 = Color32::from_rgb(124, 58, 237);
const OK: Color32 = Color32::from_rgb(22, 140, 70);
const ERR: Color32 = Color32::from_rgb(210, 38, 38);
const CARD: Color32 = Color32::from_rgb(255, 255, 255);
const CARD_SEL: Color32 = Color32::from_rgb(230, 238, 254);
const ROW_HEAD: Color32 = Color32::from_rgb(226, 232, 242);
const BORDER: Color32 = Color32::from_rgb(215, 220, 230);
const MARK: Color32 = Color32::from_rgb(222, 120, 0);
const MARK_BG: Color32 = Color32::from_rgb(255, 244, 228);

#[derive(Clone, Copy, PartialEq)]
enum View {
    Sheet(u64),
    Attachment(u64),
    Search,
    Marked,
}

#[derive(Clone, Copy, PartialEq)]
enum SheetTab {
    Fields,
    Template,
}

#[derive(Clone)]
struct FieldRef {
    id: Fid,
    name: String,
    desc: String,
    sheet: String,
    line: String,
}

pub struct App {
    data: Data,
    year: i32,
    view: View,
    tab: SheetTab,
    selected: Option<Fid>,
    stamm: bool,
    search: String,
    queries: HashMap<String, String>,
    mapping_open: Option<u64>,
    confirm: Option<String>,
    dirty: bool,
    last_edit: f64,
    now: f64,
    save_path: Option<PathBuf>,
    status: String,
    md_cache: CommonMarkCache,
    shot: Option<String>,
    frames: u32,
    new_year: String,
    copy_texts: bool,
    edit_template: bool,
    scroll_to: Option<Fid>,
    /// A field of the open sheet to move: (row, field, -1 up / +1 down).
    pending_move: Option<(usize, usize, i32)>,
    /// Field whose detailed explanation ("i") is open, and whether it is being edited.
    help_open: Option<Fid>,
    help_edit: bool,
}

/// The round "i" button that opens a field's detailed explanation.
fn info_button(ui: &mut egui::Ui, has_help: bool) -> egui::Response {
    let col = if has_help { ACCENT } else { Color32::from_gray(170) };
    ui.add(
        egui::Button::new(RichText::new("i").strong().italics().color(col))
            .small()
            .corner_radius(9.0)
            .stroke(Stroke::new(1.0, col)),
    )
    .on_hover_text(if has_help { "Ausführliche Erklärung zu diesem Feld" } else { "Noch keine ausführliche Erklärung" })
}

fn data_path() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support/Steuerhilfe/steuerhilfe.json"))
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|h| PathBuf::from(h).join("Steuerhilfe").join("steuerhilfe.json"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .map(|p| p.join("steuerhilfe").join("steuerhilfe.json"))
    }
}

fn load() -> (Data, Option<PathBuf>, String) {
    let Some(path) = data_path() else {
        return (seed::build(), None, "Kein Speicherort gefunden – nichts wird gespeichert".into());
    };
    if !path.exists() {
        return (seed::build(), Some(path), "Neue Steuerakte angelegt".into());
    }
    match std::fs::read_to_string(&path)
        .map_err(|e| e.to_string())
        .and_then(|s| serde_json::from_str::<Data>(&s).map_err(|e| e.to_string()))
    {
        Ok(mut d) => {
            if seed::migrate(&mut d) {
                // keep the file as it was before the form update
                let _ = std::fs::copy(&path, path.with_extension("vor-update.json"));
                (d, Some(path), "Steuerakte geladen · Formulare aktualisiert".into())
            } else {
                (d, Some(path), "Steuerakte geladen".into())
            }
        }
        Err(e) => {
            // keep a copy of the unreadable file, then start fresh
            let backup = path.with_extension("defekt.json");
            let _ = std::fs::copy(&path, &backup);
            (
                seed::build(),
                Some(path),
                format!("Gespeicherte Datei war nicht lesbar ({e}); Kopie liegt unter {}", backup.display()),
            )
        }
    }
}

fn open_external(p: &str) {
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(p).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd").args(["/C", "start", "", p]).spawn();
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.all_styles_mut(|s| {
        use egui::FontId;
        s.text_styles.insert(TextStyle::Body, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Button, FontId::proportional(14.0));
        s.text_styles.insert(TextStyle::Small, FontId::proportional(11.5));
        s.text_styles.insert(TextStyle::Heading, FontId::proportional(21.0));
        s.text_styles.insert(TextStyle::Monospace, FontId::monospace(13.0));
        s.spacing.item_spacing = Vec2::new(8.0, 6.0);
        s.spacing.button_padding = Vec2::new(8.0, 4.0);
        s.visuals.panel_fill = Color32::from_rgb(244, 246, 250);
        s.visuals.window_fill = Color32::WHITE;
        s.visuals.extreme_bg_color = Color32::from_rgb(248, 250, 253);
        s.visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_rgb(200, 207, 220));
        s.visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        s.visuals.selection.bg_fill = Color32::from_rgb(196, 214, 252);
        s.visuals.selection.stroke = Stroke::new(1.5, ACCENT);
        s.visuals.hyperlink_color = ACCENT;
    });
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(title.to_uppercase()).small().strong().color(Color32::from_rgb(90, 100, 120)));
}

/// Tick boxes for an Ankreuzfeld; the value keeps the ticked options as "A; B".
fn check_boxes(ui: &mut egui::Ui, options: &[String], value: &mut String) -> bool {
    let mut sel = checked_list(value);
    let mut changed = false;
    for o in options {
        let mut on = sel.iter().any(|s| s == o);
        if ui.checkbox(&mut on, o.as_str()).changed() {
            if on {
                sel.push(o.clone());
            } else {
                sel.retain(|s| s != o);
            }
            changed = true;
        }
    }
    if options.is_empty() {
        ui.weak("Keine Auswahlmöglichkeiten – unter „Stammdaten bearbeiten“ anlegen.");
    }
    if changed {
        // keep the form's order; keep ticks for options that were renamed away
        let mut out: Vec<String> = options.iter().filter(|o| sel.contains(o)).cloned().collect();
        out.extend(sel.into_iter().filter(|s| !options.contains(s)));
        *value = out.join("; ");
    }
    changed
}

fn field_kinds() -> [(&'static str, FieldKind); 6] {
    [
        ("Text", FieldKind::Input(InputType::Text)),
        ("Datum", FieldKind::Input(InputType::Date)),
        ("Zahl", FieldKind::Input(InputType::Number)),
        ("Ankreuzfeld", FieldKind::Input(InputType::Check)),
        ("Summe", FieldKind::Calc(Calc::Sum(vec![]))),
        ("Prozentsatz", FieldKind::Calc(Calc::Percent { of: None, percent: 20.0, max: None })),
    ]
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, shot: Option<String>) -> Self {
        setup_style(&cc.egui_ctx);
        let (data, save_path, status) = if shot.is_some() {
            (seed::build(), None, "Vorschau".to_string())
        } else {
            load()
        };
        let year = data
            .ui_year
            .filter(|y| data.years.contains_key(y))
            .or(data.years.keys().last().copied())
            .unwrap_or(2025);
        let mut app = App {
            view: data.sheets.first().map(|s| View::Sheet(s.id)).unwrap_or(View::Search),
            data,
            year,
            tab: SheetTab::Fields,
            selected: None,
            stamm: false,
            search: String::new(),
            queries: HashMap::new(),
            mapping_open: None,
            confirm: None,
            dirty: false,
            last_edit: 0.0,
            now: 0.0,
            save_path,
            status,
            md_cache: CommonMarkCache::default(),
            shot,
            frames: 0,
            new_year: String::new(),
            copy_texts: true,
            edit_template: false,
            scroll_to: None,
            pending_move: None,
            help_open: None,
            help_edit: false,
        };
        app.data.years.entry(year).or_default();
        if app.status.contains("aktualisiert") {
            app.dirty = true; // write the updated forms back
        }
        if app.shot.is_some() {
            // show a typical working state in the preview picture
            if let Some(s) = app.data.sheets.iter().find(|s| s.short == "Anlage N") {
                app.view = View::Sheet(s.id);
            }
            let idx = app.data.index();
            app.selected = app
                .data
                .all_field_ids()
                .into_iter()
                .find(|id| app.data.field(&idx, *id).map(|f| f.name == "N_Bruttoarbeitslohn").unwrap_or(false));
            // developer check of other screens (preview only, never saved)
            if let Ok(view) = std::env::var("STEUERHILFE_DEMO") {
                app.fill_demo();
                match view.as_str() {
                    "template" => app.tab = SheetTab::Template,
                    "edit" => {
                        app.tab = SheetTab::Template;
                        app.edit_template = true;
                    }
                    "stamm" => app.stamm = true,
                    "marked" => app.view = View::Marked,
                    "help" | "helpedit" => {
                        let idx = app.data.index();
                        app.help_open = app.data.all_field_ids().into_iter().find(|id| app.data.field(&idx, *id).unwrap().name == "N_Homeoffice");
                        app.selected = app.help_open;
                        if view == "helpedit" {
                            app.stamm = true;
                            app.help_edit = true;
                        }
                    }
                    "hv" => {
                        let idx = app.data.index();
                        let v = app.data.all_field_ids().into_iter().find(|id| app.data.field(&idx, *id).unwrap().name == "HV_Veranlagung");
                        if let Some(v) = v {
                            app.data.years.get_mut(&app.year).unwrap().values.insert(v, "Zusammenveranlagung; Gütergemeinschaft".into());
                            app.jump(v, &idx);
                        }
                    }
                    "attachment" => {
                        if let Some(a) = app.data.years[&app.year].attachments.first() {
                            app.view = View::Attachment(a.id);
                        }
                    }
                    _ => {}
                }
            }
        }
        app
    }

    fn fill_demo(&mut self) {
        let idx = self.data.index();
        let byname: HashMap<String, Fid> = self
            .data
            .all_field_ids()
            .into_iter()
            .filter_map(|id| self.data.field(&idx, id).map(|f| (f.name.clone(), id)))
            .collect();
        let yd = self.data.years.entry(self.year).or_default();
        for (n, v) in [("N_Steuerklasse", "1"), ("N_Arbeitsmittel", "312,50"), ("N_Homeoffice", "720"), ("N_Weitere_WK", "16")] {
            yd.values.insert(byname[n], v.into());
        }
        yd.notes.insert(byname["N_Bruttoarbeitslohn"], "Wert aus der Lohnsteuerbescheinigung übernommen.".into());
        yd.done.insert(byname["N_Steuerklasse"]);
        yd.marked.insert(byname["N_Homeoffice"]);
        yd.notes.insert(byname["N_Homeoffice"], "Tage nochmal mit Kalender abgleichen.".into());
        if let Some(pi) = self.data.presets.iter().position(|p| p.name == "Lohnsteuerbescheinigung") {
            self.attachment_from_preset(pi);
            let yd = self.data.years.get_mut(&self.year).unwrap();
            let a = yd.attachments.last_mut().unwrap();
            for (f, v) in a.fields.iter_mut().zip(["Beispiel GmbH", "48.250,00", "6.912,00", "0", "553,00", "4.486,00", "4.486,00", "3.918,00", "820,00", "627,00"]) {
                f.value = v.into();
            }
        }
        self.view = self.data.sheets.iter().find(|s| s.short == "Anlage N").map(|s| View::Sheet(s.id)).unwrap_or(self.view);
        self.dirty = false;
    }

    fn touch(&mut self) {
        self.dirty = true;
        self.last_edit = self.now;
    }

    fn save(&mut self) {
        self.dirty = false;
        let Some(path) = self.save_path.clone() else { return };
        self.data.ui_year = Some(self.year);
        let res = (|| -> Result<(), String> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            let json = serde_json::to_string_pretty(&self.data).map_err(|e| e.to_string())?;
            let tmp = path.with_extension("tmp");
            std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
            Ok(())
        })();
        self.status = match res {
            Ok(()) => "✔ Gespeichert".into(),
            Err(e) => format!("⚠ Speichern fehlgeschlagen: {e}"),
        };
    }

    fn jump(&mut self, fid: Fid, idx: &Index) {
        if let Some((si, _, _)) = idx.get(&fid) {
            self.view = View::Sheet(self.data.sheets[*si].id);
            self.tab = SheetTab::Fields;
            self.selected = Some(fid);
            self.scroll_to = Some(fid);
            self.search.clear();
        }
    }

    fn year_data(&mut self) -> &mut YearData {
        self.data.years.entry(self.year).or_default()
    }

    fn new_attachment(&mut self, name: String, pdf: String, fields: Vec<AttField>) -> u64 {
        let id = self.data.new_id();
        self.year_data().attachments.push(Attachment {
            id,
            name,
            pdf_path: pdf,
            notes: String::new(),
            fields,
        });
        self.view = View::Attachment(id);
        self.touch();
        id
    }

    fn attachment_from_preset(&mut self, pi: usize) {
        let preset = self.data.presets[pi].clone();
        let fields = preset
            .fields
            .iter()
            .map(|pf| AttField {
                id: self.data.new_id(),
                name: pf.name.clone(),
                kind: pf.kind,
                value: String::new(),
                target: pf.target,
            })
            .collect();
        self.new_attachment(preset.name, String::new(), fields);
    }

    fn create_year(&mut self, y: i32) {
        if !self.data.years.contains_key(&y) {
            let mut yd = YearData::default();
            if self.copy_texts {
                let idx = self.data.index();
                if let Some((_, prev)) = self.data.years.range(..y).next_back() {
                    for (fid, v) in &prev.values {
                        if let Some(f) = self.data.field(&idx, *fid) {
                            if matches!(f.kind, FieldKind::Input(InputType::Text | InputType::Date | InputType::Check)) {
                                yd.values.insert(*fid, v.clone());
                            }
                        }
                    }
                }
            }
            self.data.years.insert(y, yd);
        }
        self.year = y;
        self.touch();
    }

    /// Search box that offers fields to pick. Returns the picked field.
    fn field_search(&mut self, ui: &mut egui::Ui, key: &str, all: &[FieldRef], exclude: &[Fid], hint: &str) -> Option<Fid> {
        let q = self.queries.entry(key.to_string()).or_default();
        ui.add(TextEdit::singleline(q).hint_text(hint).desired_width(f32::INFINITY));
        let q = q.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }
        let mut res = None;
        let mut shown = 0;
        for f in all.iter().filter(|f| {
            !exclude.contains(&f.id)
                && (f.name.to_lowercase().contains(&q) || f.desc.to_lowercase().contains(&q) || f.sheet.to_lowercase().contains(&q))
        }) {
            if shown >= 8 {
                ui.weak("… weitere Treffer, Suche verfeinern");
                break;
            }
            shown += 1;
            let r = ui
                .add(egui::Button::new(RichText::new(format!("+ {}", f.name)).monospace()).wrap())
                .on_hover_text(format!("{} · Zeile {}\n{}", f.sheet, f.line, f.desc));
            if r.clicked() {
                res = Some(f.id);
            }
        }
        if shown == 0 {
            ui.weak("Kein passendes Feld gefunden.");
        }
        if res.is_some() {
            self.queries.insert(key.to_string(), String::new());
        }
        res
    }

    // ------------------------------------------------------------------ panels

    fn top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top")
            .frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(Margin::symmetric(14, 8)).stroke(Stroke::new(1.0, BORDER)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("§ Steuerhilfe").size(20.0).strong().color(ACCENT));
                    ui.separator();
                    ui.label("Steuerjahr");
                    let years: Vec<i32> = self.data.years.keys().copied().collect();
                    let mut new_sel = None;
                    egui::ComboBox::from_id_salt("year")
                        .selected_text(RichText::new(self.year.to_string()).strong())
                        .width(80.0)
                        .show_ui(ui, |ui| {
                            for y in years {
                                if ui.selectable_label(y == self.year, y.to_string()).clicked() {
                                    new_sel = Some(y);
                                }
                            }
                        });
                    if let Some(y) = new_sel {
                        self.year = y;
                        if let View::Attachment(_) = self.view {
                            if let Some(s) = self.data.sheets.first() {
                                self.view = View::Sheet(s.id);
                            }
                        }
                        self.touch();
                    }
                    ui.menu_button("+ Jahr", |ui| {
                        ui.set_min_width(280.0);
                        ui.label("Neues Steuerjahr anlegen");
                        if self.new_year.is_empty() {
                            self.new_year = (self.data.years.keys().last().copied().unwrap_or(2024) + 1).to_string();
                        }
                        ui.add(TextEdit::singleline(&mut self.new_year).desired_width(80.0));
                        ui.checkbox(&mut self.copy_texts, "Texte und Daten (Name, Anschrift …) aus dem Vorjahr übernehmen");
                        if ui.button("Anlegen").clicked() {
                            if let Ok(y) = self.new_year.trim().parse::<i32>() {
                                if (1990..=2100).contains(&y) {
                                    self.create_year(y);
                                    self.new_year.clear();
                                    ui.close();
                                }
                            }
                        }
                        if self.data.years.len() > 1 {
                            ui.separator();
                            let key = format!("year-{}", self.year);
                            if self.confirm.as_deref() == Some(key.as_str()) {
                                ui.colored_label(ERR, format!("Jahr {} mit allen Werten, Notizen und Anlagen löschen?", self.year));
                                ui.horizontal(|ui| {
                                    if ui.button(RichText::new("Ja, löschen").color(ERR)).clicked() {
                                        self.data.years.remove(&self.year);
                                        self.year = *self.data.years.keys().last().unwrap();
                                        self.confirm = None;
                                        if let Some(s) = self.data.sheets.first() {
                                            self.view = View::Sheet(s.id);
                                        }
                                        self.touch();
                                    }
                                    if ui.button("Abbrechen").clicked() {
                                        self.confirm = None;
                                    }
                                });
                            } else if ui.button(format!("🗑 Jahr {} löschen …", self.year)).clicked() {
                                self.confirm = Some(key);
                            }
                        }
                    });
                    ui.separator();
                    ui.toggle_value(&mut self.stamm, "✏ Stammdaten bearbeiten").on_hover_text(
                        "Blätter, Zeilen, Felder, Beschreibungen und Berechnungen ändern. Stammdaten gelten für alle Jahre.",
                    );
                    ui.separator();
                    let r = ui.add(TextEdit::singleline(&mut self.search).hint_text("🔍 Feld suchen …").desired_width(200.0));
                    if r.changed() {
                        self.view = View::Search;
                    }
                    let nmarked = self.data.years.get(&self.year).map(|y| y.marked.len()).unwrap_or(0);
                    let mtxt = RichText::new(format!("🚩 Gemerkt ({nmarked})")).color(if nmarked > 0 { MARK } else { Color32::GRAY });
                    if ui
                        .selectable_label(self.view == View::Marked, mtxt)
                        .on_hover_text("Alle Felder, die du dir zum nochmal Anschauen gemerkt hast")
                        .clicked()
                    {
                        self.view = View::Marked;
                        self.search.clear();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.button("📂 Laden …").on_hover_text("Eine gesicherte Steuerakte (JSON) laden").clicked() {
                            if let Some(p) = rfd::FileDialog::new().add_filter("Steuerakte", &["json"]).pick_file() {
                                match std::fs::read_to_string(&p)
                                    .map_err(|e| e.to_string())
                                    .and_then(|s| serde_json::from_str::<Data>(&s).map_err(|e| e.to_string()))
                                {
                                    Ok(mut d) => {
                                        seed::migrate(&mut d);
                                        self.data = d;
                                        self.year = self
                                            .data
                                            .ui_year
                                            .filter(|y| self.data.years.contains_key(y))
                                            .or(self.data.years.keys().last().copied())
                                            .unwrap_or(2025);
                                        self.data.years.entry(self.year).or_default();
                                        self.view = self.data.sheets.first().map(|s| View::Sheet(s.id)).unwrap_or(View::Search);
                                        self.selected = None;
                                        self.touch();
                                        self.status = "Steuerakte geladen".into();
                                    }
                                    Err(e) => self.status = format!("⚠ Nicht lesbar: {e}"),
                                }
                            }
                        }
                        if ui.button("💾 Sichern …").on_hover_text("Die ganze Steuerakte als Datei sichern").clicked() {
                            if let Some(p) = rfd::FileDialog::new().set_file_name("steuerhilfe.json").add_filter("Steuerakte", &["json"]).save_file() {
                                self.status = match serde_json::to_string_pretty(&self.data)
                                    .map_err(|e| e.to_string())
                                    .and_then(|j| std::fs::write(&p, j).map_err(|e| e.to_string()))
                                {
                                    Ok(()) => "✔ Gesichert".into(),
                                    Err(e) => format!("⚠ {e}"),
                                };
                            }
                        }
                        ui.label(RichText::new(&self.status).small().color(Color32::GRAY));
                    });
                });
            });
    }

    fn left_panel(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("left").resizable(true).default_width(305.0).min_width(220.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                section(ui, "Blätter");
                let year = self.year;
                let empty = YearData::default();
                let mut go = None;
                {
                    let yd = self.data.years.get(&year).unwrap_or(&empty);
                    for s in &self.data.sheets {
                        let total: usize = s.rows.iter().map(|r| r.fields.len()).sum();
                        let done = s.rows.iter().flat_map(|r| &r.fields).filter(|f| yd.done.contains(&f.id)).count();
                        let marked = s.rows.iter().flat_map(|r| &r.fields).filter(|f| yd.marked.contains(&f.id)).count();
                        let sel = self.view == View::Sheet(s.id);
                        ui.horizontal(|ui| {
                            let r = ui.selectable_label(sel, RichText::new(&s.short).strong()).on_hover_text(&s.title);
                            if r.clicked() {
                                go = Some(s.id);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let c = if done == total && total > 0 { OK } else { Color32::GRAY };
                                ui.label(RichText::new(format!("{done}/{total}")).small().color(c)).on_hover_text("erledigte Felder");
                                if marked > 0 {
                                    ui.label(RichText::new(format!("🚩{marked}")).small().color(MARK)).on_hover_text("gemerkte Felder");
                                }
                            });
                        });
                    }
                }
                if let Some(id) = go {
                    self.view = View::Sheet(id);
                    self.search.clear();
                }
                if self.stamm && ui.button("+ Neues Blatt").clicked() {
                    let sid = self.data.new_id();
                    let rid = self.data.new_id();
                    self.data.sheets.push(Sheet {
                        id: sid,
                        short: "Neues Blatt".into(),
                        title: "Beschreibung des Blatts".into(),
                        template: "# Neues Blatt – {{Jahr}}\n".into(),
                        rows: vec![Row { id: rid, line: "1".into(), title: "Neue Zeile".into(), fields: vec![] }],
                    });
                    self.view = View::Sheet(sid);
                    self.touch();
                }

                section(ui, &format!("Anlagen (PDF) {}", year));
                let mut open = None;
                {
                    let yd = self.data.years.get(&year).unwrap_or(&empty);
                    if yd.attachments.is_empty() {
                        ui.weak("Noch keine Anlagen.");
                    }
                    for a in &yd.attachments {
                        let mapped = a.fields.iter().filter(|f| f.target.is_some()).count();
                        let sel = self.view == View::Attachment(a.id);
                        ui.horizontal(|ui| {
                            let icon = if a.pdf_path.is_empty() { "📄" } else { "📕" };
                            if ui.selectable_label(sel, format!("{icon} {}", a.name)).clicked() {
                                open = Some(a.id);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(format!("{mapped}/{}", a.fields.len())).small().color(Color32::GRAY))
                                    .on_hover_text("zugeordnete Felder / Felder");
                            });
                        });
                    }
                }
                if let Some(id) = open {
                    self.view = View::Attachment(id);
                    self.mapping_open = None;
                }
                ui.add_space(4.0);
                let mut pick = None;
                ui.horizontal_wrapped(|ui| {
                    if ui.button("+ Anlage").clicked() {
                        self.new_attachment("Neue Anlage".into(), String::new(), vec![]);
                    }
                    if ui.button("📂 PDF …").on_hover_text("PDF-Datei wählen und als Anlage anlegen").clicked() {
                        if let Some(p) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file() {
                            let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Anlage".into());
                            self.new_attachment(name, p.to_string_lossy().to_string(), vec![]);
                        }
                    }
                    ui.menu_button("⭐ Aus Vorlage", |ui| {
                        for (i, p) in self.data.presets.iter().enumerate() {
                            if ui.button(&p.name).clicked() {
                                pick = Some(i);
                                ui.close();
                            }
                        }
                    });
                });
                if let Some(i) = pick {
                    self.attachment_from_preset(i);
                }
                ui.add_space(4.0);
                ui.label(RichText::new("Tipp: PDF-Dateien ins Fenster ziehen, um Anlagen anzulegen.").small().weak());
            });
        });
    }

    fn detail_panel(&mut self, ctx: &egui::Context, idx: &Index, vals: &HashMap<Fid, Val>, all: &[FieldRef], names: &HashMap<Fid, String>) {
        let Some(fid) = self.selected else { return };
        let Some(&(si, ri, fi)) = idx.get(&fid) else { return };
        let mut changed = false;
        let mut jump = None;
        let mut open_att = None;
        let mut delete = false;
        let mut close = false;
        let mut new_att_for_field = false;
        let mut att_unlink: Option<(u64, u64)> = None;
        let mut att_delete: Option<u64> = None;
        let mut att_ask: Option<String> = None;
        let mut att_cancel = false;
        egui::SidePanel::right("detail")
            .resizable(true)
            .default_width(390.0)
            .min_width(300.0)
            .frame(egui::Frame::new().fill(Color32::WHITE).inner_margin(Margin::same(14)).stroke(Stroke::new(1.0, BORDER)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let sheet_short = self.data.sheets[si].short.clone();
                    let line = self.data.sheets[si].rows[ri].line.clone();
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{sheet_short} · Zeile {line}")).small().color(Color32::GRAY));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("✖").on_hover_text("Details schließen").clicked() {
                                close = true;
                            }
                        });
                    });
                    let field = self.data.sheets[si].rows[ri].fields[fi].clone();
                    let stamm = self.stamm;
                    // ---- name & description (master data)
                    {
                        let f = &mut self.data.sheets[si].rows[ri].fields[fi];
                        if stamm {
                            ui.label("Name (Variable in Vorlagen: {{Name}})");
                            changed |= ui
                                .add(TextEdit::singleline(&mut f.name).font(TextStyle::Monospace).desired_width(f32::INFINITY))
                                .changed();
                            let dup = names.iter().filter(|(id, n)| **id != fid && **n == f.name).count() > 0;
                            if dup {
                                ui.colored_label(ERR, "Dieser Name ist schon vergeben.");
                            }
                        } else {
                            ui.label(RichText::new(&f.name).monospace().size(16.0).strong().color(ACCENT));
                        }
                        section(ui, "Beschreibung (Stammdaten)");
                        if stamm {
                            changed |= ui
                                .add(TextEdit::multiline(&mut f.description).desired_rows(3).desired_width(f32::INFINITY))
                                .changed();
                        } else {
                            ui.add(egui::Label::new(RichText::new(&f.description).size(15.0)).wrap());
                        }
                        let has_help = !f.help.trim().is_empty();
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            let open = info_button(ui, has_help).clicked()
                                | ui
                                    .link(match (has_help, stamm) {
                                        (_, true) => "Ausführliche Erklärung bearbeiten",
                                        (true, false) => "Ausführliche Erklärung lesen",
                                        (false, false) => "Noch keine ausführliche Erklärung",
                                    })
                                    .clicked();
                            if open {
                                self.help_open = Some(fid);
                                self.help_edit = stamm && !has_help;
                            }
                        });
                    }

                    // ---- kind and calculation
                    section(ui, "Art");
                    let kname = kind_name(&field.kind);
                    if stamm {
                        let f = &mut self.data.sheets[si].rows[ri].fields[fi];
                        egui::ComboBox::from_id_salt("kind").selected_text(kname).show_ui(ui, |ui| {
                            for (label, k) in field_kinds() {
                                if ui.selectable_label(kname == label, label).clicked() && kname != label {
                                    if matches!(k, FieldKind::Input(InputType::Check)) && f.options.is_empty() {
                                        f.options = vec!["Ja".into()];
                                    }
                                    f.kind = k;
                                    changed = true;
                                }
                            }
                        });
                        if matches!(f.kind, FieldKind::Input(InputType::Check)) {
                            ui.label(RichText::new("Auswahlmöglichkeiten (eine pro Zeile):").small());
                            let mut text = f.options.join("\n");
                            if ui.add(TextEdit::multiline(&mut text).desired_rows(3).desired_width(f32::INFINITY)).changed() {
                                f.options = text.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
                                changed = true;
                            }
                        }
                    } else {
                        let txt = match &field.kind {
                            FieldKind::Input(_) => format!("Eingabe · {kname}"),
                            FieldKind::Calc(_) => format!("Berechnet · {kname}"),
                        };
                        ui.label(txt);
                    }
                    let kind_now = self.data.sheets[si].rows[ri].fields[fi].kind.clone();
                    match &kind_now {
                        FieldKind::Calc(Calc::Sum(ids)) => {
                            ui.label(RichText::new("Summe aus:").strong());
                            let mut remove = None;
                            for id in ids {
                                ui.horizontal(|ui| {
                                    ui.label("+");
                                    if ui.link(RichText::new(names.get(id).cloned().unwrap_or("?".into())).monospace()).clicked() {
                                        jump = Some(*id);
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if stamm && ui.small_button("✖").clicked() {
                                            remove = Some(*id);
                                        }
                                        ui.label(RichText::new(fmt_val(vals.get(id).unwrap_or(&Val::Empty))).monospace());
                                    });
                                });
                            }
                            if ids.is_empty() {
                                ui.weak("Noch keine Felder in der Summe.");
                            }
                            let mut add = None;
                            if stamm {
                                let mut ex = ids.clone();
                                ex.push(fid);
                                add = self.field_search(ui, "sum", all, &ex, "Feld zur Summe hinzufügen …");
                            }
                            if let FieldKind::Calc(Calc::Sum(list)) = &mut self.data.sheets[si].rows[ri].fields[fi].kind {
                                if let Some(r) = remove {
                                    list.retain(|x| *x != r);
                                    changed = true;
                                }
                                if let Some(a) = add {
                                    list.push(a);
                                    changed = true;
                                }
                            }
                        }
                        FieldKind::Calc(Calc::Percent { of, percent, max }) => {
                            let base = of.and_then(|b| names.get(&b).cloned()).unwrap_or("– kein Feld –".into());
                            ui.horizontal_wrapped(|ui| {
                                ui.label(format!("{} % von", fmt_num(*percent)));
                                if ui.link(RichText::new(&base).monospace()).clicked() {
                                    if let Some(b) = of {
                                        jump = Some(*b);
                                    }
                                }
                                if let Some(b) = of {
                                    ui.weak(format!("({})", fmt_val(vals.get(b).unwrap_or(&Val::Empty))));
                                }
                                if let Some(m) = max {
                                    ui.label(format!("höchstens {} €", fmt_money(*m)));
                                }
                            });
                            if stamm {
                                let new_of = self.field_search(ui, "pct", all, &[fid], "Basisfeld wählen …");
                                if let FieldKind::Calc(Calc::Percent { of, percent, max }) = &mut self.data.sheets[si].rows[ri].fields[fi].kind {
                                    if let Some(n) = new_of {
                                        *of = Some(n);
                                        changed = true;
                                    }
                                    ui.horizontal(|ui| {
                                        ui.label("Prozentsatz");
                                        changed |= ui
                                            .add(egui::DragValue::new(percent).speed(0.5).range(0.0..=1000.0).suffix(" %"))
                                            .changed();
                                    });
                                    ui.horizontal(|ui| {
                                        let mut has = max.is_some();
                                        if ui.checkbox(&mut has, "Höchstbetrag").changed() {
                                            *max = if has { Some(1000.0) } else { None };
                                            changed = true;
                                        }
                                        if let Some(m) = max {
                                            changed |= ui.add(egui::DragValue::new(m).speed(10.0).range(0.0..=1.0e9).suffix(" €")).changed();
                                        }
                                    });
                                }
                            }
                        }
                        FieldKind::Input(_) => {}
                    }

                    // ---- value
                    section(ui, &format!("Wert {}", self.year));
                    match &kind_now {
                        FieldKind::Input(InputType::Check) => {
                            let options = self.data.sheets[si].rows[ri].fields[fi].options.clone();
                            let yd = self.data.years.entry(self.year).or_default();
                            let v = yd.values.entry(fid).or_default();
                            changed |= check_boxes(ui, &options, v);
                        }
                        FieldKind::Input(t) => {
                            let t = *t;
                            let yd = self.data.years.entry(self.year).or_default();
                            let from_att = attachment_val(yd, fid, t);
                            let v = yd.values.entry(fid).or_default();
                            let hint = match (&from_att, t) {
                                (Val::Empty, InputType::Date) => "TT.MM.JJJJ".to_string(),
                                (Val::Empty, _) => "Wert eingeben".to_string(),
                                (a, _) => format!("aus Anlagen: {}", fmt_val(a)),
                            };
                            let bad = !v.trim().is_empty() && matches!(input_val(t, v.trim()), Val::Err(_));
                            let mut te = TextEdit::singleline(v).hint_text(hint).desired_width(f32::INFINITY).font(TextStyle::Monospace);
                            if bad {
                                te = te.text_color(ERR);
                            }
                            changed |= ui.add(te).changed();
                            if let Some(Val::Err(e)) = vals.get(&fid) {
                                ui.colored_label(ERR, e);
                            } else if !matches!(from_att, Val::Empty) {
                                ui.label(
                                    RichText::new("Leer lassen, um den Wert aus den zugeordneten Anlagen zu übernehmen.").small().weak(),
                                );
                            }
                        }
                        FieldKind::Calc(_) => {
                            let v = vals.get(&fid).cloned().unwrap_or(Val::Empty);
                            let txt = match &v {
                                Val::Num(n) => fmt_money(*n),
                                other => fmt_val(other),
                            };
                            let col = if matches!(v, Val::Err(_)) { ERR } else { CALC };
                            ui.label(RichText::new(format!("= {txt}")).size(20.0).strong().color(col));
                        }
                    }

                    // ---- dependencies
                    section(ui, "Abhängig von");
                    let deps = field.depends_on.clone();
                    let mut dep_remove = None;
                    if deps.is_empty() {
                        ui.weak("Keine Abhängigkeiten eingetragen.");
                    }
                    for d in &deps {
                        ui.horizontal(|ui| {
                            ui.label("•");
                            if ui.link(RichText::new(names.get(d).cloned().unwrap_or("?".into())).monospace()).clicked() {
                                jump = Some(*d);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("✖").on_hover_text("Abhängigkeit entfernen").clicked() {
                                    dep_remove = Some(*d);
                                }
                                ui.label(RichText::new(fmt_val(vals.get(d).unwrap_or(&Val::Empty))).monospace().weak());
                            });
                        });
                    }
                    let mut ex = deps.clone();
                    ex.push(fid);
                    let dep_add = self.field_search(ui, "dep", all, &ex, "Abhängiges Feld hinzufügen …");
                    {
                        let f = &mut self.data.sheets[si].rows[ri].fields[fi];
                        if let Some(r) = dep_remove {
                            f.depends_on.retain(|x| *x != r);
                            changed = true;
                        }
                        if let Some(a) = dep_add {
                            f.depends_on.push(a);
                            changed = true;
                        }
                    }

                    // reverse references
                    let mut used_by: Vec<(Fid, &'static str)> = Vec::new();
                    for s in &self.data.sheets {
                        for r in &s.rows {
                            for f in &r.fields {
                                if f.depends_on.contains(&fid) {
                                    used_by.push((f.id, "abhängig"));
                                }
                                match &f.kind {
                                    FieldKind::Calc(Calc::Sum(ids)) if ids.contains(&fid) => used_by.push((f.id, "in Summe")),
                                    FieldKind::Calc(Calc::Percent { of: Some(o), .. }) if *o == fid => used_by.push((f.id, "Prozentbasis")),
                                    _ => {}
                                }
                            }
                        }
                    }
                    if !used_by.is_empty() {
                        section(ui, "Wird verwendet in");
                        for (id, how) in used_by {
                            ui.horizontal(|ui| {
                                if ui.link(RichText::new(names.get(&id).cloned().unwrap_or("?".into())).monospace()).clicked() {
                                    jump = Some(id);
                                }
                                ui.weak(how);
                            });
                        }
                    }

                    // ---- notes
                    section(ui, &format!("Notizen {}", self.year));
                    {
                        let yd = self.data.years.entry(self.year).or_default();
                        let note = yd.notes.entry(fid).or_default();
                        changed |= ui
                            .add(
                                TextEdit::multiline(note)
                                    .desired_rows(5)
                                    .desired_width(f32::INFINITY)
                                    .hint_text("Gedanken, offene Fragen, wo der Beleg liegt …"),
                            )
                            .changed();
                        let mut done = yd.done.contains(&fid);
                        if ui.checkbox(&mut done, "Erledigt – Feld ist durchgesehen").changed() {
                            if done {
                                yd.done.insert(fid);
                            } else {
                                yd.done.remove(&fid);
                            }
                            changed = true;
                        }
                        let mut marked = yd.marked.contains(&fid);
                        if ui
                            .checkbox(&mut marked, RichText::new("🚩 Merken – hier nochmal hinschauen").color(MARK))
                            .changed()
                        {
                            if marked {
                                yd.marked.insert(fid);
                            } else {
                                yd.marked.remove(&fid);
                            }
                            changed = true;
                        }
                    }

                    // ---- attachments mapped to this field
                    section(ui, "Zugeordnete Anlagen");
                    {
                        let confirm = self.confirm.clone();
                        let yd = self.data.years.entry(self.year).or_default();
                        let mut any = false;
                        for a in &yd.attachments {
                            for af in a.fields.iter().filter(|af| af.target == Some(fid)) {
                                any = true;
                                egui::Frame::new()
                                    .fill(Color32::from_rgb(248, 250, 253))
                                    .stroke(Stroke::new(1.0, BORDER))
                                    .corner_radius(5.0)
                                    .inner_margin(Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            if ui.link(format!("📄 {} › {}", a.name, af.name)).on_hover_text("Anlage öffnen").clicked() {
                                                open_att = Some(a.id);
                                            }
                                            ui.label(
                                                RichText::new(format!("= {}", if af.value.is_empty() { "–" } else { af.value.as_str() }))
                                                    .monospace()
                                                    .strong(),
                                            );
                                        });
                                        let key = format!("att-{}", a.id);
                                        if confirm.as_deref() == Some(key.as_str()) {
                                            ui.colored_label(ERR, format!("Anlage „{}“ mit allen {} Feldern löschen?", a.name, a.fields.len()));
                                            ui.horizontal(|ui| {
                                                if ui.button(RichText::new("Ja, löschen").color(ERR)).clicked() {
                                                    att_delete = Some(a.id);
                                                }
                                                if ui.button("Abbrechen").clicked() {
                                                    att_cancel = true;
                                                }
                                            });
                                        } else {
                                            ui.horizontal(|ui| {
                                                if ui
                                                    .small_button("✖ Zuordnung lösen")
                                                    .on_hover_text("Die Anlage bleibt erhalten, nur dieses Feld wird nicht mehr übernommen")
                                                    .clicked()
                                                {
                                                    att_unlink = Some((a.id, af.id));
                                                }
                                                if ui
                                                    .small_button(RichText::new("🗑 Anlage löschen").color(ERR))
                                                    .on_hover_text("Die ganze Anlage mit allen Feldern löschen")
                                                    .clicked()
                                                {
                                                    att_ask = Some(key.clone());
                                                }
                                            });
                                        }
                                    });
                                ui.add_space(2.0);
                            }
                        }
                        if !any {
                            ui.weak("Noch keine. In einer Anlage kann jedes Feld diesem Feld zugeordnet werden.");
                        }
                    }
                    if ui.button("+ Neue Anlage für dieses Feld").clicked() {
                        new_att_for_field = true;
                    }

                    if stamm {
                        ui.add_space(16.0);
                        ui.separator();
                        if ui.button(RichText::new("🗑 Feld löschen").color(ERR)).clicked() {
                            delete = true;
                        }
                    }
                });
            });
        if new_att_for_field {
            if let Some(field) = self.data.field(idx, fid).cloned() {
                let kind = match field.kind {
                    FieldKind::Input(InputType::Number) | FieldKind::Calc(_) => AttKind::Number,
                    FieldKind::Input(InputType::Date) => AttKind::Date,
                    _ => AttKind::Text,
                };
                let afid = self.data.new_id();
                let mut short_desc: String = field.description.chars().take(48).collect();
                if field.description.chars().count() > 48 {
                    short_desc.push('…');
                }
                self.new_attachment(
                    format!("Beleg zu {}", field.name),
                    String::new(),
                    vec![AttField { id: afid, name: short_desc, kind, value: String::new(), target: Some(fid) }],
                );
            }
        }
        if let Some(j) = jump {
            self.jump(j, idx);
        }
        if let Some(a) = open_att {
            self.view = View::Attachment(a);
        }
        if let Some((aid, afid)) = att_unlink {
            let yd = self.year_data();
            if let Some(af) = yd.attachments.iter_mut().filter(|a| a.id == aid).flat_map(|a| a.fields.iter_mut()).find(|f| f.id == afid) {
                af.target = None;
            }
            self.status = "Zuordnung gelöst".into();
            changed = true;
        }
        if let Some(key) = att_ask {
            self.confirm = Some(key);
        }
        if att_cancel {
            self.confirm = None;
        }
        if let Some(aid) = att_delete {
            self.year_data().attachments.retain(|a| a.id != aid);
            self.confirm = None;
            if self.view == View::Attachment(aid) {
                self.view = self.data.sheets.first().map(|s| View::Sheet(s.id)).unwrap_or(View::Search);
            }
            self.status = "Anlage gelöscht".into();
            changed = true;
        }
        if delete {
            self.data.remove_field(fid);
            self.selected = None;
            changed = true;
        }
        if close {
            self.selected = None;
        }
        if changed {
            self.touch();
        }
    }

    // ------------------------------------------------------------------ sheet

    fn sheet_view(&mut self, ui: &mut egui::Ui, si: usize, vals: &HashMap<Fid, Val>, names: &HashMap<Fid, String>) {
        let mut changed = false;
        let mut delete_sheet = false;
        let mut ask_delete = false;
        {
            let year = self.year;
            let key = format!("sheet-{}", self.data.sheets[si].id);
            let stamm = self.stamm;
            let confirming = self.confirm.as_deref() == Some(key.as_str());
            let s = &mut self.data.sheets[si];
            ui.horizontal(|ui| {
                if stamm {
                    changed |= ui.add(TextEdit::singleline(&mut s.short).font(TextStyle::Heading).desired_width(260.0)).changed();
                    changed |= ui.add(TextEdit::singleline(&mut s.title).desired_width(360.0)).changed();
                    if confirming {
                        if ui.button(RichText::new("Blatt wirklich löschen").color(ERR)).clicked() {
                            delete_sheet = true;
                        }
                    } else if ui.button("🗑").on_hover_text("Blatt löschen").clicked() {
                        ask_delete = true;
                    }
                } else {
                    ui.heading(RichText::new(&s.short).strong());
                    ui.label(RichText::new(&s.title).color(Color32::from_rgb(90, 100, 120)));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("Steuerjahr {year}")).strong().color(ACCENT));
                    });
                }
            });
            if ask_delete {
                self.confirm = Some(key);
            }
        }
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tab, SheetTab::Fields, "☰ Felder");
            ui.selectable_value(&mut self.tab, SheetTab::Template, "📝 Vorlage & Ausgabe");
        });
        ui.separator();
        if delete_sheet {
            let ids: Vec<Fid> = self.data.sheets[si].rows.iter().flat_map(|r| r.fields.iter().map(|f| f.id)).collect();
            for id in ids {
                self.data.remove_field(id);
            }
            self.data.sheets.remove(si);
            self.view = self.data.sheets.first().map(|s| View::Sheet(s.id)).unwrap_or(View::Search);
            self.confirm = None;
            self.selected = None;
            self.touch();
            return;
        }
        match self.tab {
            SheetTab::Fields => self.fields_list(ui, si, vals, names),
            SheetTab::Template => self.template_view(ui, si, vals),
        }
        if changed {
            self.touch();
        }
    }

    fn fields_list(&mut self, ui: &mut egui::Ui, si: usize, vals: &HashMap<Fid, Val>, names: &HashMap<Fid, String>) {
        let mut changed = false;
        let mut add_field: Option<(usize, FieldKind)> = None;
        let mut remove_row = None;
        let mut move_row: Option<(usize, i32)> = None;
        let mut add_row = false;
        egui::ScrollArea::vertical().id_salt(("fields", si)).auto_shrink([false, false]).show(ui, |ui| {
            let nrows = self.data.sheets[si].rows.len();
            for ri in 0..nrows {
                let stamm = self.stamm;
                egui::Frame::new().fill(ROW_HEAD).corner_radius(5.0).inner_margin(Margin::symmetric(10, 5)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let row = &mut self.data.sheets[si].rows[ri];
                    ui.horizontal(|ui| {
                        if stamm {
                            ui.label("Zeile");
                            changed |= ui.add(TextEdit::singleline(&mut row.line).desired_width(60.0)).changed();
                            changed |= ui.add(TextEdit::singleline(&mut row.title).desired_width(320.0)).changed();
                            ui.menu_button("+ Feld", |ui| {
                                for (label, k) in field_kinds() {
                                    if ui.button(label).clicked() {
                                        add_field = Some((ri, k));
                                        ui.close();
                                    }
                                }
                            });
                            if ui.small_button("🗑").on_hover_text("Zeile mit allen Feldern löschen").clicked() {
                                remove_row = Some(ri);
                            }
                            if ui.add_enabled(ri > 0, egui::Button::new("⬆").small()).on_hover_text("Zeile nach oben").clicked() {
                                move_row = Some((ri, -1));
                            }
                            if ui.add_enabled(ri + 1 < nrows, egui::Button::new("⬇").small()).on_hover_text("Zeile nach unten").clicked() {
                                move_row = Some((ri, 1));
                            }
                        } else {
                            ui.label(RichText::new(format!("Zeile {}", row.line)).strong().color(ACCENT));
                            ui.label(RichText::new(&row.title).strong());
                        }
                    });
                });
                ui.add_space(3.0);
                let nf = self.data.sheets[si].rows[ri].fields.len();
                for fi in 0..nf {
                    self.field_card(ui, si, ri, fi, vals, names);
                }
                if nf == 0 {
                    ui.weak("   Keine Felder in dieser Zeile.");
                }
                ui.add_space(10.0);
            }
            if self.stamm && ui.button("+ Zeile hinzufügen").clicked() {
                add_row = true;
            }
            ui.add_space(30.0);
        });
        if let Some((ri, kind)) = add_field {
            let id = self.data.new_id();
            let prefix: String = self.data.sheets[si]
                .short
                .split_whitespace()
                .last()
                .unwrap_or("F")
                .chars()
                .filter(|c| c.is_alphanumeric())
                .collect();
            self.data.sheets[si].rows[ri].fields.push(Field {
                id,
                name: format!("{prefix}_Feld{id}"),
                description: "Neue Beschreibung".into(),
                options: if matches!(kind, FieldKind::Input(InputType::Check)) { vec!["Ja".into()] } else { vec![] },
                kind,
                depends_on: vec![],
                help: String::new(),
            });
            self.selected = Some(id);
            changed = true;
        }
        if let Some((ri, dir)) = move_row {
            let other = (ri as i64 + dir as i64) as usize;
            self.data.sheets[si].rows.swap(ri, other);
            changed = true;
        }
        if let Some((ri, fi, dir)) = self.pending_move.take() {
            let rows = &mut self.data.sheets[si].rows;
            if ri < rows.len() && fi < rows[ri].fields.len() {
                let moved = rows[ri].fields[fi].id;
                if dir < 0 {
                    if fi > 0 {
                        rows[ri].fields.swap(fi, fi - 1);
                    } else if ri > 0 {
                        // first field of a line moves to the end of the line above
                        let f = rows[ri].fields.remove(0);
                        rows[ri - 1].fields.push(f);
                    }
                } else if fi + 1 < rows[ri].fields.len() {
                    rows[ri].fields.swap(fi, fi + 1);
                } else if ri + 1 < rows.len() {
                    // last field of a line moves to the start of the line below
                    let f = rows[ri].fields.remove(fi);
                    rows[ri + 1].fields.insert(0, f);
                }
                self.scroll_to = Some(moved);
                changed = true;
            }
        }
        if let Some(ri) = remove_row {
            let ids: Vec<Fid> = self.data.sheets[si].rows[ri].fields.iter().map(|f| f.id).collect();
            for id in ids {
                self.data.remove_field(id);
            }
            self.data.sheets[si].rows.remove(ri);
            changed = true;
        }
        if add_row {
            let id = self.data.new_id();
            self.data.sheets[si].rows.push(Row { id, line: "?".into(), title: "Neue Zeile".into(), fields: vec![] });
            changed = true;
        }
        if changed {
            self.touch();
        }
    }

    fn field_card(&mut self, ui: &mut egui::Ui, si: usize, ri: usize, fi: usize, vals: &HashMap<Fid, Val>, names: &HashMap<Fid, String>) {
        let f = self.data.sheets[si].rows[ri].fields[fi].clone();
        let fid = f.id;
        let selected = self.selected == Some(fid);
        let mut changed = false;
        let mut select = false;
        let stamm = self.stamm;
        let nrows = self.data.sheets[si].rows.len();
        let is_first = ri == 0 && fi == 0;
        let is_last = ri + 1 == nrows && fi + 1 == self.data.sheets[si].rows[ri].fields.len();
        let mut move_dir: Option<i32> = None;
        let yd = self.data.years.entry(self.year).or_default();
        let has_note = yd.notes.get(&fid).is_some_and(|n| !n.trim().is_empty());
        let mut mapped: Vec<String> = Vec::new();
        for a in &yd.attachments {
            for af in &a.fields {
                if af.target == Some(fid) && !mapped.contains(&a.name) {
                    mapped.push(a.name.clone());
                }
            }
        }
        let mut done = yd.done.contains(&fid);
        let mut toggle = None;
        let marked = yd.marked.contains(&fid);
        let mut toggle_mark = false;
        let mut open_help = false;
        let resp = egui::Frame::new()
            .fill(if selected {
                CARD_SEL
            } else if marked {
                MARK_BG
            } else {
                CARD
            })
            .stroke(Stroke::new(
                if marked && !selected { 1.5 } else { 1.0 },
                if selected {
                    ACCENT
                } else if marked {
                    MARK
                } else {
                    BORDER
                },
            ))
            .corner_radius(6.0)
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        if ui.checkbox(&mut done, "").on_hover_text("Erledigt").changed() {
                            toggle = Some(done);
                        }
                        let flag = RichText::new("🚩").color(if marked { MARK } else { Color32::from_gray(200) });
                        let tip = if marked { "Gemerkt – klicken zum Entfernen" } else { "Merken: hier nochmal hinschauen" };
                        if ui.add(egui::Button::new(flag).small().frame(false)).on_hover_text(tip).clicked() {
                            toggle_mark = true;
                        }
                    });
                    let w = (ui.available_width() - if stamm { 415.0 } else { 320.0 }).max(160.0);
                    ui.allocate_ui_with_layout(Vec2::new(w, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(w);
                        ui.horizontal(|ui| {
                            let name_color = if matches!(f.kind, FieldKind::Calc(_)) { CALC } else { ACCENT };
                            if ui
                                .add(egui::Label::new(RichText::new(&f.name).monospace().small().color(name_color)).sense(Sense::click()))
                                .clicked()
                            {
                                select = true;
                            }
                            ui.label(RichText::new(kind_name(&f.kind)).small().color(Color32::GRAY));
                            if has_note {
                                ui.label(RichText::new("📝").small()).on_hover_text("Hat Notizen");
                            }
                            if !mapped.is_empty() {
                                ui.label(RichText::new(format!("📎 {}", mapped.len())).small())
                                    .on_hover_text(format!("Anlagen: {}", mapped.join(", ")));
                            }
                        });
                        let desc_color = if done { Color32::GRAY } else { Color32::from_rgb(25, 30, 40) };
                        if ui
                            .add(egui::Label::new(RichText::new(&f.description).color(desc_color)).wrap().sense(Sense::click()))
                            .clicked()
                        {
                            select = true;
                        }
                        if !f.depends_on.is_empty() {
                            let list: Vec<String> = f.depends_on.iter().map(|d| names.get(d).cloned().unwrap_or("?".into())).collect();
                            ui.label(
                                RichText::new(format!("abhängig von: {}", list.join(", ")))
                                    .small()
                                    .color(Color32::from_rgb(140, 110, 30)),
                            );
                        }
                    });
                    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                        if stamm {
                            // right-to-left: added in reverse visual order
                            if ui.add_enabled(!is_last, egui::Button::new("⬇").small()).on_hover_text("Feld nach unten").clicked() {
                                move_dir = Some(1);
                            }
                            if ui.add_enabled(!is_first, egui::Button::new("⬆").small()).on_hover_text("Feld nach oben").clicked() {
                                move_dir = Some(-1);
                            }
                        }
                        if ui.small_button("›").on_hover_text("Details, Notizen, Abhängigkeiten").clicked() {
                            select = true;
                        }
                        if info_button(ui, !f.help.trim().is_empty()).clicked() {
                            open_help = true;
                        }
                        ui.vertical(|ui| {
                            ui.set_width(250.0);
                            match &f.kind {
                                FieldKind::Input(InputType::Check) => {
                                    let v = yd.values.entry(fid).or_default();
                                    changed |= check_boxes(ui, &f.options, v);
                                }
                                FieldKind::Input(t) => {
                                    let from_att = attachment_val(yd, fid, *t);
                                    let v = yd.values.entry(fid).or_default();
                                    let hint = match (&from_att, t) {
                                        (Val::Empty, InputType::Date) => "TT.MM.JJJJ".to_string(),
                                        (Val::Empty, InputType::Number) => "0,00".to_string(),
                                        (Val::Empty, _) => String::new(),
                                        (a, _) => format!("📎 {}", fmt_val(a)),
                                    };
                                    let bad = !v.trim().is_empty() && matches!(input_val(*t, v.trim()), Val::Err(_));
                                    let mut te = TextEdit::singleline(v).hint_text(hint).desired_width(250.0).font(TextStyle::Monospace);
                                    if bad {
                                        te = te.text_color(ERR);
                                    }
                                    let r = ui.add(te);
                                    changed |= r.changed();
                                    if r.gained_focus() {
                                        select = true;
                                    }
                                    if let Some(Val::Err(e)) = vals.get(&fid) {
                                        ui.label(RichText::new(e).small().color(ERR));
                                    } else if !matches!(from_att, Val::Empty) && v.trim().is_empty() {
                                        ui.label(RichText::new(format!("aus Anlage: {}", mapped.join(", "))).small().color(ACCENT));
                                    }
                                }
                                FieldKind::Calc(c) => {
                                    let v = vals.get(&fid).cloned().unwrap_or(Val::Empty);
                                    let txt = match &v {
                                        Val::Num(n) => fmt_money(*n),
                                        other => fmt_val(other),
                                    };
                                    let col = if matches!(v, Val::Err(_)) { ERR } else { CALC };
                                    egui::Frame::new()
                                        .fill(Color32::from_rgb(243, 238, 255))
                                        .corner_radius(4.0)
                                        .inner_margin(Margin::symmetric(8, 3))
                                        .show(ui, |ui| {
                                            ui.set_width(234.0);
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                ui.label(RichText::new(txt).monospace().strong().color(col));
                                                ui.label(RichText::new("=").color(CALC));
                                            });
                                        });
                                    let how = match c {
                                        Calc::Sum(ids) => format!("Summe aus {} Feldern", ids.len()),
                                        Calc::Percent { of, percent, max } => {
                                            let b = of.and_then(|o| names.get(&o).cloned()).unwrap_or("?".into());
                                            match max {
                                                Some(m) => format!("{} % von {b}, max. {}", fmt_num(*percent), fmt_num(*m)),
                                                None => format!("{} % von {b}", fmt_num(*percent)),
                                            }
                                        }
                                    };
                                    ui.label(RichText::new(how).small().color(Color32::GRAY));
                                }
                            }
                        });
                    });
                });
            });
        if let Some(d) = toggle {
            if d {
                yd.done.insert(fid);
            } else {
                yd.done.remove(&fid);
            }
            changed = true;
        }
        if toggle_mark {
            if marked {
                yd.marked.remove(&fid);
            } else {
                yd.marked.insert(fid);
            }
            changed = true;
        }
        if self.scroll_to == Some(fid) {
            resp.response.scroll_to_me(Some(Align::Center));
            self.scroll_to = None;
        }
        ui.add_space(4.0);
        if select {
            self.selected = Some(fid);
        }
        if open_help {
            self.selected = Some(fid);
            self.help_open = Some(fid);
            self.help_edit = stamm && f.help.trim().is_empty();
        }
        if let Some(d) = move_dir {
            self.pending_move = Some((ri, fi, d));
        }
        if changed {
            self.touch();
        }
    }

    // ------------------------------------------------------------------ template

    fn template_view(&mut self, ui: &mut egui::Ui, si: usize, vals: &HashMap<Fid, Val>) {
        let rendered = render_template(&self.data, self.year, si, vals);
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.toggle_value(&mut self.edit_template, "✏ Vorlage bearbeiten");
            if self.edit_template
                && ui
                    .button("↺ Standard-Vorlage erzeugen")
                    .on_hover_text("Ersetzt die Vorlage durch eine Tabelle aller Felder")
                    .clicked()
            {
                let t = default_template(&self.data.sheets[si]);
                self.data.sheets[si].template = t;
                changed = true;
            }
            if ui.button("💾 Als Markdown speichern …").clicked() {
                let name = format!("{}_{}.md", self.data.sheets[si].short.replace(' ', "_"), self.year);
                if let Some(p) = rfd::FileDialog::new().set_file_name(name).add_filter("Markdown", &["md"]).save_file() {
                    self.status = match std::fs::write(&p, &rendered) {
                        Ok(()) => "✔ Markdown gespeichert".into(),
                        Err(e) => format!("⚠ {e}"),
                    };
                }
            }
            if ui.button("📋 Kopieren").on_hover_text("Ausgabe als Markdown in die Zwischenablage").clicked() {
                ui.ctx().copy_text(rendered.clone());
                self.status = "In die Zwischenablage kopiert".into();
            }
        });
        ui.label(
            RichText::new(
                "Variablen: {{Feldname}} = Wert · {{Feldname:beschreibung}} · {{Feldname:notiz}} · {{Feldname:zeile}} · {{Feldname:erklaerung}} · {{Jahr}} · {{Notizen}}",
            )
            .small()
            .color(Color32::GRAY),
        );
        ui.add_space(4.0);
        if self.edit_template {
            let field_names: Vec<String> = self.data.sheets[si].rows.iter().flat_map(|r| r.fields.iter().map(|f| f.name.clone())).collect();
            let data = &mut self.data;
            let cache = &mut self.md_cache;
            ui.columns(2, |cols| {
                let h = (cols[0].available_height() - 120.0).max(200.0);
                egui::ScrollArea::vertical().id_salt("tpl_edit").auto_shrink([false, false]).max_height(h).show(&mut cols[0], |ui| {
                    changed |= ui
                        .add(
                            TextEdit::multiline(&mut data.sheets[si].template)
                                .code_editor()
                                .desired_width(f32::INFINITY)
                                .desired_rows(28),
                        )
                        .changed();
                });
                cols[0].label(RichText::new("Variable anhängen:").small().strong());
                egui::ScrollArea::vertical().id_salt("tpl_vars").max_height(90.0).show(&mut cols[0], |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for n in &field_names {
                            if ui.small_button(RichText::new(n).monospace()).clicked() {
                                data.sheets[si].template.push_str(&format!("{{{{{n}}}}}"));
                                changed = true;
                            }
                        }
                    });
                });
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(6.0)
                    .inner_margin(Margin::same(14))
                    .show(&mut cols[1], |ui| {
                        egui::ScrollArea::vertical().id_salt("tpl_prev").auto_shrink([false, false]).show(ui, |ui| {
                            CommonMarkViewer::new().show(ui, cache, &rendered);
                        });
                    });
            });
        } else {
            egui::Frame::new()
                .fill(Color32::WHITE)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(6.0)
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical().id_salt("tpl_view").auto_shrink([false, false]).show(ui, |ui| {
                        CommonMarkViewer::new().show(ui, &mut self.md_cache, &rendered);
                    });
                });
        }
        if changed {
            self.touch();
        }
    }

    // ------------------------------------------------------------------ attachment

    fn attachment_view(&mut self, ui: &mut egui::Ui, aid: u64, idx: &Index, vals: &HashMap<Fid, Val>, all: &[FieldRef], names: &HashMap<Fid, String>) {
        let year = self.year;
        let Some(ai) = self.data.years.get(&year).and_then(|y| y.attachments.iter().position(|a| a.id == aid)) else {
            ui.weak("Diese Anlage gibt es in diesem Jahr nicht.");
            return;
        };
        let mut changed = false;
        let mut jump = None;
        let mut delete = false;
        let mut save_preset = false;
        let mut remove_field = None;
        let mut move_field: Option<(usize, i32)> = None;
        let mut sort_fields = false;
        let mut add_field = None;
        let mut toggle_map: Option<u64> = None;
        let mut ask_delete = false;
        let mut cancel_delete = false;
        let confirm_key = format!("att-{aid}");
        let confirming = self.confirm.as_deref() == Some(confirm_key.as_str());
        egui::ScrollArea::vertical().id_salt(("att", aid)).auto_shrink([false, false]).show(ui, |ui| {
            {
                let att = &mut self.data.years.get_mut(&year).unwrap().attachments[ai];
                ui.horizontal(|ui| {
                    ui.label(RichText::new("📄").size(24.0));
                    changed |= ui.add(TextEdit::singleline(&mut att.name).font(TextStyle::Heading).desired_width(420.0)).changed();
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(RichText::new(format!("Anlage · Steuerjahr {year}")).color(Color32::GRAY));
                    });
                });
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(6.0)
                    .inner_margin(Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("PDF-Datei:").strong());
                            if att.pdf_path.is_empty() {
                                ui.weak("keine Datei zugeordnet");
                            } else {
                                let p = std::path::Path::new(&att.pdf_path);
                                let file = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(att.pdf_path.clone());
                                let exists = p.exists();
                                ui.label(RichText::new(file).monospace()).on_hover_text(&att.pdf_path);
                                if !exists {
                                    ui.colored_label(ERR, "(nicht gefunden)");
                                }
                            }
                            if ui.button("📂 PDF wählen …").clicked() {
                                if let Some(p) = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).pick_file() {
                                    att.pdf_path = p.to_string_lossy().to_string();
                                    changed = true;
                                }
                            }
                            if !att.pdf_path.is_empty() {
                                if ui.button("↗ Öffnen").clicked() {
                                    open_external(&att.pdf_path);
                                }
                                if ui.small_button("✖").on_hover_text("Zuordnung der Datei entfernen").clicked() {
                                    att.pdf_path.clear();
                                    changed = true;
                                }
                            }
                        });
                        ui.add_space(4.0);
                        changed |= ui
                            .add(
                                TextEdit::multiline(&mut att.notes)
                                    .desired_rows(2)
                                    .desired_width(f32::INFINITY)
                                    .hint_text("Notizen zu dieser Anlage …"),
                            )
                            .changed();
                    });
            }

            section(ui, "Felder der Anlage");
            ui.label(
                RichText::new(
                    "Jedes Feld kann einem Feld der Steuererklärung zugeordnet werden. Zahlen aus mehreren Anlagen werden dort addiert; ein selbst eingetragener Wert hat Vorrang.",
                )
                .small()
                .color(Color32::GRAY),
            );
            ui.add_space(4.0);
            let nf = self.data.years[&year].attachments[ai].fields.len();
            for k in 0..nf {
                let (af_id, af_target) = {
                    let af = &self.data.years[&year].attachments[ai].fields[k];
                    (af.id, af.target)
                };
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(6.0)
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let af = &mut self.data.years.get_mut(&year).unwrap().attachments[ai].fields[k];
                            changed |= ui.add(TextEdit::singleline(&mut af.name).hint_text("Feldname").desired_width(240.0)).changed();
                            egui::ComboBox::from_id_salt(("akind", af_id))
                                .width(100.0)
                                .selected_text(af.kind.label())
                                .show_ui(ui, |ui| {
                                    for k in AttKind::ALL {
                                        changed |= ui.selectable_value(&mut af.kind, k, k.label()).changed();
                                    }
                                });
                            let bad = !af.kind.accepts(&af.value);
                            let hint = match af.kind {
                                AttKind::Text => "Wert",
                                AttKind::Number => "0,00",
                                AttKind::Date => "TT.MM.JJJJ",
                            };
                            let mut te = TextEdit::singleline(&mut af.value).hint_text(hint).desired_width(130.0).font(TextStyle::Monospace);
                            if bad {
                                te = te.text_color(ERR);
                            }
                            let r = ui.add(te);
                            changed |= r.changed();
                            if af.kind == AttKind::Number {
                                ui.label(RichText::new("€").strong());
                            }
                            if bad {
                                r.on_hover_text(match af.kind {
                                    AttKind::Date => "Datum als TT.MM.JJJJ eingeben",
                                    _ => "Betrag als Zahl eingeben, z. B. 1.234,56",
                                });
                            }
                            ui.label(RichText::new("»").strong());
                            match af_target {
                                Some(t) => {
                                    if ui
                                        .link(RichText::new(names.get(&t).cloned().unwrap_or("?".into())).monospace())
                                        .on_hover_text("Zum Feld springen")
                                        .clicked()
                                    {
                                        jump = Some(t);
                                    }
                                    ui.label(RichText::new(format!("= {}", fmt_val(vals.get(&t).unwrap_or(&Val::Empty)))).small().color(Color32::GRAY));
                                }
                                None => {
                                    ui.weak("nicht zugeordnet");
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("🗑").on_hover_text("Feld entfernen").clicked() {
                                    remove_field = Some(k);
                                }
                                if ui.add_enabled(k + 1 < nf, egui::Button::new("⬇").small()).on_hover_text("Feld nach unten").clicked() {
                                    move_field = Some((k, 1));
                                }
                                if ui.add_enabled(k > 0, egui::Button::new("⬆").small()).on_hover_text("Feld nach oben").clicked() {
                                    move_field = Some((k, -1));
                                }
                                if af_target.is_some() && ui.small_button("✖").on_hover_text("Zuordnung lösen").clicked() {
                                    af.target = None;
                                    changed = true;
                                }
                                if ui.button("Zuordnen …").clicked() {
                                    toggle_map = Some(af_id);
                                }
                            });
                        });
                        if self.mapping_open == Some(af_id) {
                            if let Some(t) = self.field_search(
                                ui,
                                &format!("map{af_id}"),
                                all,
                                &[],
                                "Feld der Steuererklärung suchen (Name oder Beschreibung) …",
                            ) {
                                self.data.years.get_mut(&year).unwrap().attachments[ai].fields[k].target = Some(t);
                                self.mapping_open = None;
                                changed = true;
                            }
                        }
                    });
                ui.add_space(3.0);
            }
            if nf == 0 {
                ui.weak("Noch keine Felder. Lege Felder an, z. B. „Bruttoarbeitslohn“ oder „Betrag“.");
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("+ Textfeld").clicked() {
                    add_field = Some(AttKind::Text);
                }
                if ui.button("+ Betrag (€)").clicked() {
                    add_field = Some(AttKind::Number);
                }
                if ui.button("+ Datum").clicked() {
                    add_field = Some(AttKind::Date);
                }
                ui.separator();
                if ui
                    .add_enabled(nf > 1, egui::Button::new("Nach Steuererklärung ordnen"))
                    .on_hover_text("Felder in der Reihenfolge der zugeordneten Formularfelder sortieren; nicht zugeordnete ans Ende")
                    .clicked()
                {
                    sort_fields = true;
                }
                ui.separator();
                if ui
                    .button("⭐ Als Vorlage merken")
                    .on_hover_text("Felder und Zuordnungen als Vorlage für neue Anlagen speichern")
                    .clicked()
                {
                    save_preset = true;
                }
                ui.separator();
                if confirming {
                    ui.colored_label(ERR, "Anlage löschen?");
                    if ui.button(RichText::new("Ja, löschen").color(ERR)).clicked() {
                        delete = true;
                    }
                    if ui.button("Abbrechen").clicked() {
                        cancel_delete = true;
                    }
                } else if ui.button("🗑 Anlage löschen").clicked() {
                    ask_delete = true;
                }
            });
        });
        if ask_delete {
            self.confirm = Some(confirm_key);
        }
        if cancel_delete {
            self.confirm = None;
        }
        if let Some(m) = toggle_map {
            self.mapping_open = if self.mapping_open == Some(m) { None } else { Some(m) };
        }
        if let Some(k) = add_field {
            let id = self.data.new_id();
            self.data.years.get_mut(&year).unwrap().attachments[ai].fields.push(AttField {
                id,
                name: String::new(),
                kind: k,
                value: String::new(),
                target: None,
            });
            changed = true;
        }
        if let Some(k) = remove_field {
            self.data.years.get_mut(&year).unwrap().attachments[ai].fields.remove(k);
            changed = true;
        }
        if let Some((k, dir)) = move_field {
            let fields = &mut self.data.years.get_mut(&year).unwrap().attachments[ai].fields;
            let other = (k as i64 + dir as i64) as usize;
            if other < fields.len() {
                fields.swap(k, other);
                changed = true;
            }
        }
        if sort_fields {
            // order like the tax return: by sheet and position of the assigned field, unassigned last
            let pos: HashMap<Fid, (usize, usize, usize)> = idx.clone();
            let fields = &mut self.data.years.get_mut(&year).unwrap().attachments[ai].fields;
            fields.sort_by_key(|f| f.target.and_then(|t| pos.get(&t).copied()).unwrap_or((usize::MAX, 0, 0)));
            changed = true;
        }
        if save_preset {
            let att = &self.data.years[&year].attachments[ai];
            let preset = Preset {
                name: att.name.clone(),
                fields: att.fields.iter().map(|f| PresetField { name: f.name.clone(), kind: f.kind, target: f.target }).collect(),
            };
            if let Some(p) = self.data.presets.iter_mut().find(|p| p.name == preset.name) {
                *p = preset;
            } else {
                self.data.presets.push(preset);
            }
            self.status = "⭐ Vorlage gespeichert".into();
            changed = true;
        }
        if delete {
            self.data.years.get_mut(&year).unwrap().attachments.remove(ai);
            self.confirm = None;
            self.view = self.data.sheets.first().map(|s| View::Sheet(s.id)).unwrap_or(View::Search);
            changed = true;
        }
        if let Some(j) = jump {
            self.jump(j, idx);
        }
        if changed {
            self.touch();
        }
    }

    // ------------------------------------------------------------------ search

    fn search_view(&mut self, ui: &mut egui::Ui, idx: &Index, vals: &HashMap<Fid, Val>, all: &[FieldRef]) {
        let q = self.search.trim().to_lowercase();
        ui.heading("Suche");
        if q.is_empty() {
            ui.weak("Suchbegriff oben eingeben, z. B. „Kirchensteuer“ oder „Handwerker“.");
            return;
        }
        let hits: Vec<&FieldRef> = all
            .iter()
            .filter(|f| f.name.to_lowercase().contains(&q) || f.desc.to_lowercase().contains(&q))
            .collect();
        ui.weak(format!("{} Treffer", hits.len()));
        let mut jump = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for f in hits {
                egui::Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(6.0)
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{} · Zeile {}", f.sheet, f.line)).small().color(Color32::GRAY));
                            if ui.link(RichText::new(&f.name).monospace()).clicked() {
                                jump = Some(f.id);
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(RichText::new(fmt_val(vals.get(&f.id).unwrap_or(&Val::Empty))).monospace().strong());
                            });
                        });
                        if ui.add(egui::Label::new(&f.desc).wrap().sense(Sense::click())).clicked() {
                            jump = Some(f.id);
                        }
                    });
                ui.add_space(3.0);
            }
        });
        if let Some(j) = jump {
            self.jump(j, idx);
        }
    }

    fn marked_view(&mut self, ui: &mut egui::Ui, idx: &Index, vals: &HashMap<Fid, Val>, all: &[FieldRef]) {
        ui.heading(RichText::new(format!("🚩 Gemerkte Felder {}", self.year)));
        let yd = self.data.years.entry(self.year).or_default();
        let hits: Vec<&FieldRef> = all.iter().filter(|f| yd.marked.contains(&f.id)).collect();
        if hits.is_empty() {
            ui.weak("Noch nichts gemerkt. Klicke bei einem Feld auf das Fähnchen 🚩 unter dem Häkchen, wenn du dort nochmal hinschauen willst.");
            return;
        }
        let n = if hits.len() == 1 { "1 Feld".to_string() } else { format!("{} Felder", hits.len()) };
        ui.weak(format!("{n} zum nochmal Anschauen – gemerkt bleibt ein Feld, bis du das Fähnchen wieder entfernst."));
        ui.add_space(4.0);
        let mut jump = None;
        let mut unmark = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for f in hits {
                let note = yd.notes.get(&f.id).map(|n| n.trim()).filter(|n| !n.is_empty());
                egui::Frame::new()
                    .fill(MARK_BG)
                    .stroke(Stroke::new(1.0, MARK))
                    .corner_radius(6.0)
                    .inner_margin(Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(format!("{} · Zeile {}", f.sheet, f.line)).small().color(Color32::GRAY));
                            if ui.link(RichText::new(&f.name).monospace()).clicked() {
                                jump = Some(f.id);
                            }
                            if yd.done.contains(&f.id) {
                                ui.label(RichText::new("erledigt").small().color(OK));
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("✖ nicht mehr merken").clicked() {
                                    unmark = Some(f.id);
                                }
                                ui.label(RichText::new(fmt_val(vals.get(&f.id).unwrap_or(&Val::Empty))).monospace().strong());
                            });
                        });
                        if ui.add(egui::Label::new(&f.desc).wrap().sense(Sense::click())).clicked() {
                            jump = Some(f.id);
                        }
                        if let Some(n) = note {
                            ui.label(RichText::new(format!("📝 {n}")).small().color(Color32::from_rgb(90, 90, 90)));
                        }
                    });
                ui.add_space(3.0);
            }
        });
        if let Some(u) = unmark {
            yd.marked.remove(&u);
            self.touch();
        }
        if let Some(j) = jump {
            self.jump(j, idx);
        }
    }

    /// The detailed explanation of one field ("i"): rendered Markdown, editable in Stammdaten mode.
    fn help_window(&mut self, ctx: &egui::Context, idx: &Index) {
        let Some(fid) = self.help_open else { return };
        let Some(&(si, ri, fi)) = idx.get(&fid) else {
            self.help_open = None;
            return;
        };
        let stamm = self.stamm;
        if !stamm {
            self.help_edit = false;
        }
        let sheet = self.data.sheets[si].short.clone();
        let line = self.data.sheets[si].rows[ri].line.clone();
        let mut open = true;
        let mut changed = false;
        let mut edit = self.help_edit;
        let screen = ctx.screen_rect();
        let data = &mut self.data;
        let cache = &mut self.md_cache;
        egui::Window::new(RichText::new("Ausführliche Erklärung").strong())
            .id(egui::Id::new("help_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([640.0, (screen.height() - 160.0).clamp(300.0, 700.0)])
            .default_pos(screen.center() - Vec2::new(320.0, (screen.height() - 160.0).clamp(300.0, 700.0) / 2.0))
            .show(ctx, |ui| {
                let f = &mut data.sheets[si].rows[ri].fields[fi];
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&f.name).monospace().strong().color(ACCENT));
                    ui.label(RichText::new(format!("{sheet} · Zeile {line}")).small().color(Color32::GRAY));
                    if stamm {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.selectable_value(&mut edit, true, "✏ Bearbeiten");
                            ui.selectable_value(&mut edit, false, "Ansehen");
                        });
                    }
                });
                ui.add(egui::Label::new(RichText::new(&f.description).color(Color32::from_rgb(60, 66, 80))).wrap());
                ui.separator();
                if edit {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new("Markdown: ### Überschrift · **fett** · *kursiv* · - Liste · [Text](https://…) · | Tabelle |")
                                .small()
                                .color(Color32::GRAY),
                        );
                        let original = seed::help_texts().get(&f.name).cloned();
                        if let Some(orig) = original {
                            if orig != f.help && ui.small_button("Mitgelieferten Text wiederherstellen").clicked() {
                                f.help = orig;
                                changed = true;
                            }
                        }
                    });
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        changed |= ui
                            .add(
                                TextEdit::multiline(&mut f.help)
                                    .font(TextStyle::Monospace)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(26)
                                    .hint_text("Ausführliche Erklärung zu diesem Feld (Markdown) …"),
                            )
                            .changed();
                    });
                } else if f.help.trim().is_empty() {
                    ui.add_space(8.0);
                    ui.weak(if stamm {
                        "Noch keine ausführliche Erklärung. Oben auf „Bearbeiten“ klicken, um eine zu schreiben."
                    } else {
                        "Noch keine ausführliche Erklärung. Unter „Stammdaten bearbeiten“ kannst du eine schreiben."
                    });
                } else {
                    let text = f.help.clone();
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        CommonMarkViewer::new().show(ui, cache, &text);
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("Stand Steuerjahr 2025, aus öffentlichen Quellen zusammengefasst – keine Steuerberatung. Beträge und Regeln jährlich prüfen.")
                                .small()
                                .italics()
                                .color(Color32::GRAY),
                        );
                    });
                }
            });
        self.help_edit = edit;
        if !open {
            self.help_open = None;
        }
        if changed {
            self.touch();
        }
    }

    // ------------------------------------------------------------------ frame helpers

    fn handle_shot(&mut self, ctx: &egui::Context) {
        let Some(path) = self.shot.clone() else { return };
        self.frames += 1;
        ctx.request_repaint();
        if self.frames == 120 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
        }
        let image = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = image {
            let [w, h] = img.size;
            let bytes: Vec<u8> = img.pixels.iter().flat_map(|c| c.to_array()).collect();
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                if let Some(dir) = std::path::Path::new(&path).parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                if let Err(e) = buf.save(&path) {
                    eprintln!("Bild konnte nicht gespeichert werden: {e}");
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.frames > 900 {
            eprintln!("Kein Bild erhalten");
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn handle_drops(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        for f in dropped {
            if let Some(p) = f.path {
                let is_pdf = p.extension().map(|e| e.eq_ignore_ascii_case("pdf")).unwrap_or(false);
                if is_pdf {
                    let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Anlage".into());
                    self.new_attachment(name, p.to_string_lossy().to_string(), vec![]);
                    self.status = "PDF als Anlage angelegt".into();
                }
            }
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.now = ctx.input(|i| i.time);
        self.handle_shot(ctx);
        self.handle_drops(ctx);
        self.data.years.entry(self.year).or_default();

        let idx = self.data.index();
        let vals = {
            let yd = &self.data.years[&self.year];
            let mut ev = Evaluator::new(&self.data, yd, &idx);
            for id in self.data.all_field_ids() {
                ev.eval(id);
            }
            ev.cache
        };
        let mut all: Vec<FieldRef> = Vec::new();
        let mut names: HashMap<Fid, String> = HashMap::new();
        for s in &self.data.sheets {
            for r in &s.rows {
                for f in &r.fields {
                    names.insert(f.id, f.name.clone());
                    all.push(FieldRef {
                        id: f.id,
                        name: f.name.clone(),
                        desc: f.description.clone(),
                        sheet: s.short.clone(),
                        line: r.line.clone(),
                    });
                }
            }
        }

        self.top_bar(ctx);
        self.left_panel(ctx);
        let show_detail = match self.view {
            View::Sheet(_) => self.tab == SheetTab::Fields,
            View::Search | View::Marked => true,
            View::Attachment(_) => false,
        };
        if show_detail {
            self.detail_panel(ctx, &idx, &vals, &all, &names);
        }
        self.help_window(ctx, &idx);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(Color32::from_rgb(244, 246, 250)).inner_margin(Margin::same(16)))
            .show(ctx, |ui| match self.view {
                View::Sheet(id) => match self.data.sheets.iter().position(|s| s.id == id) {
                    Some(si) => self.sheet_view(ui, si, &vals, &names),
                    None => {
                        ui.weak("Blatt nicht gefunden.");
                    }
                },
                View::Attachment(aid) => self.attachment_view(ui, aid, &idx, &vals, &all, &names),
                View::Search => self.search_view(ui, &idx, &vals, &all),
                View::Marked => self.marked_view(ui, &idx, &vals, &all),
            });

        if self.dirty {
            let closing = ctx.input(|i| i.viewport().close_requested());
            if closing || self.now - self.last_edit > 0.8 {
                self.save();
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(900));
            }
        }
    }
}
