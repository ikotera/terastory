//! 画面の文言の辞書（GUI は英語。R-032・principles.md §5）。正本は ui/strings/en.json の1か所で、
//! 画面（JS）とネイティブ（窓の題・将来のメニュー）の両方がここから読む。翻訳は辞書の差し替えだけで済む形にする。

use std::collections::HashMap;
use std::sync::OnceLock;

const EN: &str = include_str!("../../../ui/strings/en.json");

fn table() -> &'static HashMap<String, String> {
    static T: OnceLock<HashMap<String, String>> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(EN).unwrap_or_default())
}

/// 辞書の全体（画面へ渡す）
pub fn all() -> &'static HashMap<String, String> {
    table()
}

/// 辞書の文言。無いキーはキーそのものを返す（画面で欠けに気づけるように）。
pub fn get(key: &str) -> String {
    table().get(key).cloned().unwrap_or_else(|| key.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_parses_and_has_title() {
        assert!(!table().is_empty());
        assert_eq!(get("app.title"), "terastory");
        assert_eq!(get("no.such.key"), "no.such.key");
    }

    #[test]
    fn dictionary_values_are_ascii_english() {
        // GUI の表記は英語（作品のデータは辞書に入らない）。記号（…・⌘）だけは許す
        for (k, v) in table() {
            assert!(v.chars().all(|c| c.is_ascii() || "…⌘—·".contains(c)), "{k}: {v}");
        }
    }
}
