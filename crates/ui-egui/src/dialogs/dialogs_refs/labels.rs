//! Data the reference dialogs share: caption labels, number formats and separators.

use crate::WordApp;

/// Labels every document has, in the words captions are written with: Word's Japanese edition
/// writes 数式・図・表 (`SEQ 図`), so with the Japanese interface the labels are those (as
/// [`wordcraft_engine::Session::localized`] writes them) and a caption reads 「図 1」, not 「Figure 1」.
pub(crate) fn built_in_labels() -> [&'static str; 3] {
    if japanese() { ["数式", "図", "表"] } else { ["Equation", "Figure", "Table"] }
}

/// The label a new caption or table of figures starts on: Figure (図).
pub(crate) fn figure_label() -> &'static str {
    if japanese() { "図" } else { "Figure" }
}

/// The label a caption in a table starts on: Table (表).
pub(crate) fn table_label() -> &'static str {
    if japanese() { "表" } else { "Table" }
}

/// The interface is Japanese, as the session's `text_lang` follows it.
fn japanese() -> bool {
    crate::i18n::current().code() == "ja"
}

/// Caption number formats: (`\*` switch value, example).
pub(crate) const NUMBER_FORMATS: [(&str, &str); 5] =
    [("ARABIC", "1, 2, 3, …"), ("alphabetic", "a, b, c, …"), ("ALPHABETIC", "A, B, C, …"), ("roman", "i, ii, iii, …"), ("ROMAN", "I, II, III, …")];

/// Chapter-number separators: (text, label).
pub(crate) const SEPARATORS: [(&str, &str); 5] =
    [("-", "- (hyphen)"), (".", ". (period)"), (":", ": (colon)"), ("\u{2014}", "\u{2014} (em dash)"), ("\u{2013}", "\u{2013} (en dash)")];

/// The labels the Caption dialog offers: the built-in ones and the person's own, kept with the
/// preferences. A label only a document's captions use is not the person's to delete, so it is not
/// here (the cross-reference and table-of-figures dialogs add it through [`caption_labels`]).
pub(crate) fn own_labels(app: &WordApp) -> Vec<String> {
    let mut labels: Vec<String> = built_in_labels().iter().map(ToString::to_string).collect();
    for l in &app.ui.caption_labels {
        if !labels.contains(l) {
            labels.push(l.clone());
        }
    }
    labels
}

/// The caption labels to offer: the built-in ones, the person's own (kept with the preferences) and
/// those the document's captions already use, each once.
pub(crate) fn caption_labels(app: &WordApp) -> Vec<String> {
    let mut labels: Vec<String> = built_in_labels().iter().map(ToString::to_string).collect();
    let in_document = wordcraft_engine::cmd::citations::caption_labels(&app.session);
    for l in app.ui.caption_labels.iter().chain(&in_document) {
        if !labels.contains(l) {
            labels.push(l.clone());
        }
    }
    labels
}
