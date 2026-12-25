//! Small dialogs that ask for one command's settings: Define New Bullet, Define New Number Format
//! and Set Numbering Value (Home › Paragraph), Convert Table to Text (Table Layout › Data), Inspect
//! Document (File › Info) and Lock Tracking (Review › Tracking). They end in `para.defineBullet`,
//! `para.defineNumber`, `para.setNumberingValue`, `para.restartNumbering`, `para.continueNumbering`,
//! `table.toText`, `file.inspect` and `review.restrict`, so agents get the same result without the
//! dialog. Shown through [`crate::dialogs_layout::LayoutDialog`].

use egui::{Ui, vec2};
use serde::Serialize;
use serde_json::{Value, json};

use crate::WordApp;
use crate::dialogs_layout::{alert, buttons, heading, run};

/// Characters Define New Bullet offers; any other can be typed.
const BULLETS: [&str; 14] = ["●", "○", "■", "□", "◆", "◇", "★", "☆", "▲", "△", "▶", "✓", "※", "→"];

/// Number styles Define New Number Format offers: OOXML name, sample, and the first number.
const NUMBER_STYLES: [(&str, &str, &str); 6] = [
    ("decimal", "1, 2, 3, …", "1"),
    ("decimalZero", "01, 02, 03, …", "01"),
    ("lowerLetter", "a, b, c, …", "a"),
    ("upperLetter", "A, B, C, …", "A"),
    ("lowerRoman", "i, ii, iii, …", "i"),
    ("upperRoman", "I, II, III, …", "I"),
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DefineBulletForm {
    pub char: String,
}

impl DefineBulletForm {
    pub fn read(_: &WordApp) -> Option<DefineBulletForm> {
        Some(DefineBulletForm { char: "●".into() })
    }
}

pub fn define_bullet(app: &mut WordApp, ui: &mut Ui, f: &mut DefineBulletForm) -> bool {
    heading(ui, "Bullet Library");
    egui::Grid::new("define_bullet").spacing(vec2(4.0, 4.0)).show(ui, |ui| {
        for row in BULLETS.chunks(7) {
            for c in row {
                if ui.add(egui::Button::selectable(f.char == *c, egui::RichText::new(*c).size(16.0)).min_size(vec2(28.0, 28.0))).clicked() {
                    f.char = c.to_string();
                }
            }
            ui.end_row();
        }
    });
    ui.horizontal(|ui| {
        let label = ui.label(tl!("Symbol"));
        ui.add(egui::TextEdit::singleline(&mut f.char).char_limit(1).desired_width(36.0)).labelled_by(label.id);
    });
    let (ok, cancel) = buttons(ui, "OK", !f.char.trim().is_empty());
    cancel || (ok && run(app, "para.defineBullet", json!({"char": f.char})))
}

/// The number's style and the text on either side of it.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DefineNumberForm {
    pub format: String,
    pub before: String,
    pub after: String,
    pub start: u32,
}

impl DefineNumberForm {
    pub fn read(_: &WordApp) -> Option<DefineNumberForm> {
        Some(DefineNumberForm { format: "decimal".into(), before: String::new(), after: ".".into(), start: 1 })
    }

    /// `para.defineNumber` parameters.
    pub fn params(&self) -> Value {
        json!({"format": self.format, "text": format!("{}%1{}", self.before, self.after), "start": self.start})
    }
}

pub fn define_number(app: &mut WordApp, ui: &mut Ui, f: &mut DefineNumberForm) -> bool {
    let (sample, first) = NUMBER_STYLES.iter().find(|s| s.0 == f.format).map_or(("", "1"), |s| (s.1, s.2));
    egui::Grid::new("define_number").num_columns(2).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
        ui.label(tl!("Number style:"));
        egui::ComboBox::from_id_salt("define_number_style").selected_text(sample).show_ui(ui, |ui| {
            for (id, sample, _) in NUMBER_STYLES {
                ui.selectable_value(&mut f.format, id.to_string(), sample);
            }
        });
        ui.end_row();
        // The number itself isn't text: what is typed goes before or after it.
        let label = ui.label(tl!("Enter formatting for number:"));
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut f.before).char_limit(40).desired_width(64.0)).labelled_by(label.id);
            ui.label(egui::RichText::new(first).strong());
            ui.add(egui::TextEdit::singleline(&mut f.after).char_limit(40).desired_width(64.0)).labelled_by(label.id);
        });
        ui.end_row();
        ui.label(tl!("Start at:"));
        ui.add(egui::DragValue::new(&mut f.start).range(0..=32_767));
        ui.end_row();
    });
    let (ok, cancel) = buttons(ui, "OK", true);
    cancel || (ok && run(app, "para.defineNumber", f.params()))
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ListStart {
    New,
    Continue,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct NumberingValueForm {
    pub list: ListStart,
    pub value: u32,
}

impl NumberingValueForm {
    /// None outside a numbered list, where there is no number to set.
    pub fn read(app: &WordApp) -> Option<NumberingValueForm> {
        wordcraft_engine::cmd::para::first_selected_item(&app.session)?;
        Some(NumberingValueForm { list: ListStart::New, value: 1 })
    }

    /// The command for OK.
    pub fn command(&self) -> (&'static str, Value) {
        match self.list {
            ListStart::New => ("para.setNumberingValue", json!({"value": self.value})),
            ListStart::Continue => ("para.continueNumbering", json!({})),
        }
    }
}

pub fn numbering_value(app: &mut WordApp, ui: &mut Ui, f: &mut NumberingValueForm) -> bool {
    ui.radio_value(&mut f.list, ListStart::New, tl!("Start new list"));
    ui.radio_value(&mut f.list, ListStart::Continue, tl!("Continue from previous list"));
    ui.add_enabled_ui(f.list == ListStart::New, |ui| {
        ui.horizontal(|ui| {
            ui.label(tl!("Set value to:"));
            ui.add(egui::DragValue::new(&mut f.value).range(0..=32_767));
        });
    });
    let (ok, cancel) = buttons(ui, "OK", true);
    let (id, params) = f.command();
    cancel || (ok && run(app, id, params))
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TableToTextForm {
    /// `paragraph`, `tab`, `comma` or `other` (with `other_char`).
    pub separator: String,
    pub other_char: String,
}

impl TableToTextForm {
    /// None outside a table.
    pub fn read(app: &WordApp) -> Option<TableToTextForm> {
        crate::ribbon::in_table_public(app).then(|| TableToTextForm { separator: "tab".into(), other_char: "-".into() })
    }

    /// `table.toText` parameters.
    pub fn params(&self) -> Value {
        if self.separator == "other" { json!({"separator": "other", "char": self.other_char}) } else { json!({"separator": self.separator}) }
    }
}

pub fn table_to_text(app: &mut WordApp, ui: &mut Ui, f: &mut TableToTextForm) -> bool {
    heading(ui, "Separate text with");
    for (id, label) in [("paragraph", "Paragraph marks"), ("tab", "Tabs"), ("comma", "Commas")] {
        ui.radio_value(&mut f.separator, id.to_string(), tl!(label));
    }
    ui.horizontal(|ui| {
        ui.radio_value(&mut f.separator, "other".to_string(), tl!("Other:"));
        if ui.add(egui::TextEdit::singleline(&mut f.other_char).char_limit(1).desired_width(24.0)).changed() {
            f.separator = "other".into();
        }
    });
    let (ok, cancel) = buttons(ui, "OK", f.separator != "other" || !f.other_char.is_empty());
    cancel || (ok && run(app, "table.toText", f.params()))
}

/// What Inspect Document looks for: the name `file.inspect` removes it by, its label, and the
/// field of the report that says whether it was found.
const INSPECTED: [(&str, &str, &str); 5] = [
    ("comments", "Comments", "comments"),
    ("revisions", "Tracked changes", "revisions"),
    ("properties", "Document properties", "properties"),
    ("headers", "Headers and footers", "headers"),
    ("hidden", "Hidden text", "hiddenText"),
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct InspectForm {
    /// The `found` report of `file.inspect`, read again after a removal.
    pub found: Value,
}

impl InspectForm {
    pub fn read(app: &WordApp) -> Option<InspectForm> {
        Some(InspectForm { found: wordcraft_engine::cmd::tools::inspection(&app.session.doc) })
    }

    pub fn has(&self, field: &str) -> bool {
        self.found.get(field).is_some_and(|v| v.as_bool().unwrap_or_else(|| v.as_u64().is_some_and(|n| n > 0)))
    }

    /// Whether there may be hidden text the inspector can't see (objects it doesn't model, table
    /// styles).
    pub fn unchecked(&self) -> bool {
        self.found.get("unsupported").and_then(Value::as_array).is_some_and(|a| !a.is_empty())
    }

    /// Removes one kind of content everywhere and looks again.
    pub fn remove(&mut self, app: &mut WordApp, name: &str) {
        if run(app, "file.inspect", json!({"remove": [name]}))
            && let Some(now) = InspectForm::read(app)
        {
            *self = now;
        }
    }
}

pub fn inspect(app: &mut WordApp, ui: &mut Ui, f: &mut InspectForm) -> bool {
    let mut remove = None;
    egui::Grid::new("inspect_document").num_columns(3).spacing(vec2(16.0, 8.0)).show(ui, |ui| {
        for (name, label, field) in INSPECTED {
            let found = f.has(field);
            ui.label(egui::RichText::new(tl!(label)).strong());
            ui.label(if found {
                tl!("Found")
            } else if name == "hidden" && f.unchecked() {
                tl!("Some content couldn't be checked")
            } else {
                tl!("Nothing found")
            });
            if found && ui.button(tl!("Remove All")).clicked() {
                remove = Some(name);
            }
            ui.end_row();
        }
    });
    if let Some(name) = remove {
        f.remove(app, name);
    }
    ui.add_space(8.0);
    ui.vertical_centered(|ui| ui.add(crate::widgets::primary_button(ui, tl!("Close"))).clicked()).inner || crate::dialogs::cancel_key_pressed(ui)
}

/// Passwords stay out of what `ui.state` reports.
#[derive(Clone, Default, Serialize)]
pub struct LockTrackingForm {
    #[serde(skip)]
    pub password: String,
    #[serde(skip)]
    pub confirm: String,
    #[serde(skip)]
    pub error: Option<String>,
}

impl std::fmt::Debug for LockTrackingForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LockTrackingForm").finish_non_exhaustive()
    }
}

impl LockTrackingForm {
    pub fn read(_: &WordApp) -> Option<LockTrackingForm> {
        Some(LockTrackingForm::default())
    }
}

pub fn lock_tracking(app: &mut WordApp, ui: &mut Ui, f: &mut LockTrackingForm) -> bool {
    ui.label(tl!("The password is optional; without it anyone can stop the protection."));
    egui::Grid::new("lock_tracking").num_columns(2).spacing(vec2(10.0, 6.0)).show(ui, |ui| {
        for (label, value) in [(tl!("Password:"), &mut f.password), (tl!("Confirm password:"), &mut f.confirm)] {
            let l = ui.label(label);
            ui.add(egui::TextEdit::singleline(value).password(true).desired_width(180.0)).labelled_by(l.id);
            ui.end_row();
        }
    });
    alert(ui, &f.error);
    let (ok, cancel) = buttons(ui, "OK", true);
    if ok && f.password != f.confirm {
        f.error = Some(tl!("The passwords don't match.").to_string());
        return false;
    }
    cancel || (ok && run(app, "review.restrict", json!({"mode": "trackedChanges", "password": f.password})))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Services;
    use crate::dialogs::Dialog;
    use crate::dialogs_layout::LayoutDialog;
    use wordcraft_engine::Session;

    fn app(text: &str) -> WordApp {
        WordApp::new(Session::new(wordcraft_doc::Document::from_text(text)), Services::default())
    }

    fn opened(a: &mut WordApp, id: &str, name: &str) -> LayoutDialog {
        assert_eq!(a.run(id, json!({})).unwrap(), json!({"pending": name}));
        match a.dialog.take() {
            Some(Dialog::Layout(d)) => *d,
            d => panic!("{id} opened {d:?}"),
        }
    }

    fn caret(a: &mut WordApp, para: usize) {
        a.run("caret.set", json!({"pos": {"block": para, "off": 0}})).unwrap();
    }

    #[test]
    fn define_new_bullet_and_number_format_ask_and_apply() {
        let mut a = app("one");
        let LayoutDialog::DefineBullet(f) = opened(&mut a, "para.defineBullet", "defineBullet") else { panic!("bullet") };
        a.run("para.defineBullet", json!({"char": f.char})).unwrap();
        let level = |a: &WordApp| {
            let doc = &a.session.doc;
            let n = doc.body[0].as_para().and_then(|p| p.props.numbering).unwrap();
            doc.numbering.level(n.num, n.level).cloned().unwrap()
        };
        assert_eq!(level(&a).text, "●");

        let LayoutDialog::DefineNumber(mut f) = opened(&mut a, "para.defineNumber", "defineNumber") else { panic!("number") };
        f.before = "第".into();
        f.after = "章".into();
        f.start = 3;
        a.run("para.defineNumber", f.params()).unwrap();
        assert_eq!((level(&a).text.as_str(), level(&a).start), ("第%1章", 3));
    }

    #[test]
    fn set_numbering_value_starts_a_list_or_continues_the_previous_one() {
        let mut a = app("a\nb\nbreak\nc\nd");
        a.run("select.range", json!({"anchor": {"block": 0, "off": 0}, "focus": {"block": 1, "off": 1}})).unwrap();
        a.run("para.numbering", json!({})).unwrap();
        a.run("select.range", json!({"anchor": {"block": 3, "off": 0}, "focus": {"block": 4, "off": 1}})).unwrap();
        a.run("para.numbering", json!({"kind": "upperLetter"})).unwrap();
        caret(&mut a, 3);
        let num = |a: &WordApp, i: usize| a.session.doc.body[i].as_para().and_then(|p| p.props.numbering).unwrap().num;
        assert_ne!(num(&a, 0), num(&a, 3));
        let LayoutDialog::NumberingValue(mut f) = opened(&mut a, "para.setNumberingValue", "setNumberingValue") else { panic!("value") };
        f.value = 5;
        let (id, params) = f.command();
        a.run(id, params).unwrap();
        let start = a.session.doc.numbering.num(num(&a, 3)).unwrap().start_overrides.clone();
        assert_eq!(start, [(0, 5)]);
        f.list = ListStart::Continue;
        let (id, params) = f.command();
        a.run(id, params).unwrap();
        assert_eq!([num(&a, 3), num(&a, 4)], [num(&a, 0); 2], "the whole list goes on from the first one");
        assert!(a.run("para.continueNumbering", json!({})).is_err(), "nothing before it any more");

        let mut a = app("plain");
        assert!(NumberingValueForm::read(&a).is_none());
        assert!(a.run("para.setNumberingValue", json!({})).is_err() && a.dialog.is_none(), "no silent nothing");
        assert!(a.run("para.continueNumbering", json!({})).is_err());
    }

    #[test]
    fn convert_table_to_text_asks_for_the_separator() {
        let mut a = app("");
        a.run("insert.table", json!({"rows": 1, "cols": 2})).unwrap();
        a.run("text.insert", json!({"text": "x"})).unwrap();
        let LayoutDialog::TableToText(mut f) = opened(&mut a, "table.toText", "tableToText") else { panic!("text") };
        assert_eq!(f.params(), json!({"separator": "tab"}));
        f.separator = "other".into();
        f.other_char = "/".into();
        a.run("table.toText", f.params()).unwrap();
        assert!(
            a.session.doc.plain_text(wordcraft_doc::StoryRef::Body).contains("x/"),
            "{:?}",
            a.session.doc.plain_text(wordcraft_doc::StoryRef::Body)
        );
        assert!(TableToTextForm::read(&a).is_none(), "no table left");
    }

    #[test]
    fn inspect_document_reports_without_changing_and_removes() {
        let mut a = app("text");
        a.run("file.properties", json!({"title": "Plan", "author": "A. Writer"})).unwrap();
        let before = a.session.rev();
        let LayoutDialog::Inspect(mut f) = opened(&mut a, "file.inspect", "inspectDocument") else { panic!("inspect") };
        assert_eq!(a.session.rev(), before, "looking changes nothing");
        assert!(f.has("properties") && !f.has("comments"));
        f.remove(&mut a, "properties");
        assert!(!f.has("properties"));
        assert_eq!((a.session.doc.core.creator.as_str(), a.session.doc.core.title.as_str()), ("", "Plan"));
    }

    #[test]
    fn inspect_document_keeps_the_headers_of_a_protected_document() {
        let mut a = app("one");
        a.run("insert.header", json!({"text": "kept"})).unwrap();
        a.run("review.restrict", json!({"mode": "readOnly"})).unwrap();
        assert!(a.run("file.inspect", json!({"remove": ["headers"]})).is_err());
        assert!(InspectForm::read(&a).unwrap().has("headers"));
    }

    /// Everything Remove All takes away is reported first, and is gone afterwards.
    #[test]
    fn inspect_document_finds_all_that_it_removes() {
        use wordcraft_doc::StoryRef;
        let mut a = app("one\ntwo");
        a.run("file.properties", json!({"keywords": "secret"})).unwrap();
        a.session.doc.custom_props = [("Client", "secret"), ("ZOTERO_PREF_1", "style")]
            .map(|(name, value)| wordcraft_doc::CustomProp { name: name.into(), kind: "lpwstr".into(), value: value.into() })
            .into();
        a.run("insert.footer", json!({"text": "first"})).unwrap();
        a.run("caret.set", json!({"pos": {"block": 1, "off": 0}})).unwrap();
        a.run("layout.break", json!({"kind": "nextPage"})).unwrap();
        a.run("review.trackChanges", json!({"value": true})).unwrap();
        a.run("select.range", json!({"anchor": {"block": 0, "off": 0}, "focus": {"block": 0, "off": 3}})).unwrap();
        a.run("format.bold", json!({})).unwrap();
        let mut f = InspectForm::read(&a).unwrap();
        for (name, field) in [("properties", "properties"), ("headers", "headers"), ("revisions", "revisions")] {
            assert!(f.has(field), "{name}: {:?}", f.found);
            f.remove(&mut a, name);
            assert!(!f.has(field), "{name}: {:?}", f.found);
        }
        let doc = &a.session.doc;
        assert_eq!(doc.custom_props.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["ZOTERO_PREF_1"]);
        assert!(
            doc.para_paths(StoryRef::Body)
                .iter()
                .filter_map(|p| doc.para(StoryRef::Body, p)?.section.as_ref())
                .all(|x| x.footers == Default::default())
        );
        assert!(doc.settings.remove_personal_info, "a save must not write the name back");
        f.found = json!({"hiddenText": false, "unsupported": [{"object": "table"}]});
        assert!(!f.has("hiddenText") && f.unchecked());
    }

    #[test]
    fn lock_tracking_keeps_the_password_out_of_the_reported_state() {
        let f = LockTrackingForm { password: "secret".into(), confirm: "secret".into(), error: None };
        assert!(!format!("{f:?}{}", serde_json::to_string(&f).unwrap()).contains("secret"));
    }

    /// Every dialog draws, and its Cancel is there to leave it.
    #[test]
    fn the_dialogs_draw() {
        use egui_kittest::kittest::Queryable;
        for (name, leave) in [
            ("defineBullet", "Cancel"),
            ("defineNumber", "Cancel"),
            ("setNumberingValue", "Cancel"),
            ("inspectDocument", "Close"),
            ("lockTracking", "Cancel"),
        ] {
            let mut a = app("one");
            a.run("para.numbering", json!({})).unwrap();
            let form = crate::dialogs_layout::open(name, &mut a).unwrap();
            let mut fonts = false;
            let mut h = egui_kittest::Harness::builder().with_size(vec2(480.0, 480.0)).build_ui_state(
                |ui, (a, form, closed): &mut (WordApp, LayoutDialog, bool)| {
                    // Fonts take effect the frame after they are set: the first frame only installs them.
                    if !fonts {
                        crate::theme::install_fonts(ui.ctx());
                        fonts = true;
                        return;
                    }
                    *closed |= crate::dialogs_layout::body(a, ui, form);
                },
                (a, form, false),
            );
            h.run_steps(2);
            h.get_by_label(leave).click();
            h.run_steps(2);
            assert!(h.state().2, "{name} closes");
        }
    }
}
