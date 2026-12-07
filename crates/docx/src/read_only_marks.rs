//! Word が文書を読み取り専用で開く印（最終版・書き込みパスワード・読み取り専用の推奨）。
//!
//! WordCraft はこれらの印で開いても編集できる（確認の窓を出さない）が、Word では学習者が
//! 読み取り専用で開いた文書になる。自動保存はその文書を書かないので、開いた文書がどの印を
//! 持っているかをここで読む。印そのものは保存で消さない: `w:writeProtection` は
//! `settings_merge` が元のまま残し、`_MarkAsFinal` はカスタム プロパティとして書き戻される。

use wordcraft_doc::Document;

/// 文書が持っている、開くときに読み取り専用を求める印。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadOnlyMarks {
    /// ［最終版にする］（カスタム プロパティ `_MarkAsFinal` が真）。
    pub marked_final: bool,
    /// 書き込みパスワード（`w:writeProtection` にハッシュがある）。
    pub write_password: bool,
    /// ［読み取り専用を推奨する］（`w:writeProtection` の `w:recommended`）。
    pub read_only_recommended: bool,
}

impl ReadOnlyMarks {
    /// どれか 1 つでもあるか。
    pub fn any(&self) -> bool {
        self.marked_final || self.write_password || self.read_only_recommended
    }
}

/// `doc` が持っている読み取り専用の印。docx から読んだ文書だけが持つ（ほかの形式は何も無い）。
pub fn read_only_marks(doc: &Document) -> ReadOnlyMarks {
    let marked_final = doc.custom_props.iter().any(|p| p.name == "_MarkAsFinal" && is_true(&p.value));
    let mut marks = ReadOnlyMarks { marked_final, ..Default::default() };
    // `w:writeProtection` はモデルが持たない設定なので、元の settings.xml（`SETTINGS_ORIG`）にだけ残っている
    let Some(settings) = doc.passthrough.get(crate::package::SETTINGS_ORIG) else { return marks };
    let Ok(root) = crate::xml::parse(settings) else { return marks };
    if let Some(wp) = root.child("w:writeProtection") {
        marks.read_only_recommended = wp.attr("w:recommended").is_some_and(is_true);
        // 古い形（w:hash・w:cryptProviderType）と新しい形（w:hashValue・w:algorithmName）のどちらでも、ハッシュがあれば書き込みパスワード
        marks.write_password = ["w:hash", "w:hashValue"].iter().any(|a| wp.attr(a).is_some_and(|v| !v.is_empty()));
    }
    marks
}

/// OOXML の真偽値（`1`・`true`・`on`）。
fn is_true(v: &str) -> bool {
    matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "on")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use wordcraft_doc::CustomProp;

    const NS: &str = r#"xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;

    fn with_settings(xml: &str) -> Document {
        let mut d = Document::new();
        d.passthrough.insert(crate::package::SETTINGS_ORIG.into(), Arc::new(xml.as_bytes().to_vec()));
        d
    }

    #[test]
    fn a_plain_document_has_no_marks() {
        assert!(!read_only_marks(&Document::new()).any());
        assert!(!read_only_marks(&with_settings(&format!(r#"<w:settings {NS}><w:proofState w:spelling="clean"/></w:settings>"#))).any());
    }

    #[test]
    fn mark_as_final_is_read_from_the_custom_property() {
        let mut d = Document::new();
        d.custom_props.push(CustomProp { name: "_MarkAsFinal".into(), kind: "bool".into(), value: "true".into() });
        assert_eq!(read_only_marks(&d), ReadOnlyMarks { marked_final: true, ..Default::default() });
        d.custom_props[0].value = "false".into();
        assert!(!read_only_marks(&d).any());
    }

    #[test]
    fn write_protection_tells_a_password_from_a_recommendation() {
        let recommended = with_settings(&format!(r#"<w:settings {NS}><w:writeProtection w:recommended="1"/></w:settings>"#));
        assert_eq!(read_only_marks(&recommended), ReadOnlyMarks { read_only_recommended: true, ..Default::default() });
        let password = with_settings(&format!(
            r#"<w:settings {NS}><w:writeProtection w:cryptProviderType="rsaAES" w:cryptAlgorithmSid="14" w:cryptSpinCount="100000" w:hash="abc=" w:salt="def="/></w:settings>"#
        ));
        assert_eq!(read_only_marks(&password), ReadOnlyMarks { write_password: true, ..Default::default() });
        let both = with_settings(&format!(
            r#"<w:settings {NS}><w:writeProtection w:recommended="true" w:algorithmName="SHA-512" w:hashValue="abc=" w:saltValue="def=" w:spinCount="100000"/></w:settings>"#
        ));
        assert_eq!(read_only_marks(&both), ReadOnlyMarks { write_password: true, read_only_recommended: true, ..Default::default() });
    }
}
