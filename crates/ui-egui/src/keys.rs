//! Keyboard: typing, editing keys and command shortcuts (the user's custom keys from Customize
//! Keyboard first, then the registry's `shortcut` fields).

use egui::{Key, Modifiers};
use serde_json::json;

use crate::WordApp;
use wordcraft_engine::ImeEditOutcome;

mod canvas;
mod ime;
mod shortcuts;

pub(crate) use canvas::{page_input, tick_paste_wait, window_cancel};
pub(crate) use ime::report_editor;
#[cfg(test)]
use ime::{ImeProof, MAX_IME_COMMIT_BYTES, MAX_IME_PREEDIT_BYTES, classify_ime_proof};
pub use shortcuts::{combo, key_name};

/// Whether Mod+S (Save) was pressed this pass. Word saves with it from a task pane's text box too
/// (the Alt Text description), where the framework keeps the keys for the text box; the pane then
/// writes its text and saves ([`crate::a11y_pane::alt_text`]).
pub(crate) fn save_pressed(ctx: &egui::Context) -> bool {
    ctx.input(|i| {
        i.events.iter().any(|e| matches!(e, egui::Event::Key { key: Key::S, pressed: true, modifiers, .. } if modifiers.command && !modifiers.shift && !modifiers.alt))
    })
}

#[cfg(test)]
mod tests;
