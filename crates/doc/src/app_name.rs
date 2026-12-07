//! 画面・エラー・状態欄・保存したファイルの作成アプリの名前に出す、アプリの名前。
//!
//! 既定は上流の名前（WordCraft）で、デスクトップ版と上流のテストは変わらない。包む側（BrowserOS では
//! Progate/packages の `packages/browser-word/native/src/main.rs`）が、起動の最初に [`set_app_name`] で入れると、
//! 学習者の目に入るところはすべてその名前になる（Office 演習では「ドキュメント」）。

use std::sync::RwLock;

/// 上流の名前（既定）。
pub const UPSTREAM_APP_NAME: &str = "WordCraft";

static APP_NAME: RwLock<&'static str> = RwLock::new(UPSTREAM_APP_NAME);

/// 画面・エラー・状態欄・ファイルの作成アプリの名前に出すアプリの名前。既定は上流の名前。
pub fn app_name() -> &'static str {
    *APP_NAME.read().unwrap_or_else(|e| e.into_inner())
}

/// 包む側が、起動の最初に 1 度だけ入れる。
///
/// @param name 学習者に見せるアプリの名前（BrowserOS では「ドキュメント」）
pub fn set_app_name(name: &'static str) {
    *APP_NAME.write().unwrap_or_else(|e| e.into_inner()) = name;
}

/// `text` の `{app}` を [`app_name`] で埋める。訳の表の文も、アプリの名前をこの差し込みで持つ。
pub fn with_app_name(text: &str) -> String {
    text.replace("{app}", app_name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_is_upstream_until_the_host_sets_it() {
        assert_eq!(app_name(), UPSTREAM_APP_NAME);
        assert_eq!(with_app_name("About {app}"), "About WordCraft");
        set_app_name("ドキュメント");
        assert_eq!(app_name(), "ドキュメント");
        assert_eq!(with_app_name("{app} User"), "ドキュメント User");
        set_app_name(UPSTREAM_APP_NAME);
    }
}
