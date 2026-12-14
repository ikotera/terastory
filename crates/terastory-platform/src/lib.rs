//! OS 依存の薄い層（PLAN §4.6、docs/portability.md）。
//!
//! S0 では入口だけを置く: 設定・記録の置き場所と、修飾キー抽象（Primary）の解決。
//! メニュー・ダイアログ・原子的保存の OS 差（Windows の rename）は S3 以降でここに足す。

use std::path::PathBuf;

/// 実行中の OS。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    MacOs,
    Windows,
    Linux,
    Other,
}

/// コンパイル先の OS。
pub const fn current_os() -> Os {
    if cfg!(target_os = "macos") {
        Os::MacOs
    } else if cfg!(target_os = "windows") {
        Os::Windows
    } else if cfg!(target_os = "linux") {
        Os::Linux
    } else {
        Os::Other
    }
}

/// 修飾キー抽象の Primary を、その OS の表記にする（macOS＝⌘、Windows・Linux＝Ctrl）。
pub const fn primary_modifier_label(os: Os) -> &'static str {
    match os {
        Os::MacOs => "⌘",
        _ => "Ctrl",
    }
}

/// 設定・記録（前の版のバックアップ等）の置き場所。作品フォルダの外（PLAN §5）。
/// macOS は `~/Library/Application Support/terastory`、Windows は `%APPDATA%\terastory`、
/// Linux は `$XDG_CONFIG_HOME/terastory`（無ければ `~/.config/terastory`）。どれも読めなければ None。
pub fn config_dir() -> Option<PathBuf> {
    config_dir_for(current_os(), &|k| std::env::var_os(k).map(PathBuf::from))
}

fn config_dir_for(os: Os, env: &dyn Fn(&str) -> Option<PathBuf>) -> Option<PathBuf> {
    let base = match os {
        Os::MacOs => env("HOME").map(|h| h.join("Library").join("Application Support")),
        Os::Windows => env("APPDATA"),
        // XDG の「絶対パス」は `/` で始まること。`is_absolute` は実行中の OS の規則（Windows ではドライブ名が要る）で
        // 判定するので使わない（Windows の CI で落ちた。PLAN §12）
        Os::Linux | Os::Other => env("XDG_CONFIG_HOME")
            .filter(|p| p.to_string_lossy().starts_with('/'))
            .or_else(|| env("HOME").map(|h| h.join(".config"))),
    }?;
    Some(base.join("terastory"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<PathBuf> {
        move |k| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| PathBuf::from(v))
    }

    #[test]
    fn primary_label() {
        assert_eq!(primary_modifier_label(Os::MacOs), "⌘");
        assert_eq!(primary_modifier_label(Os::Windows), "Ctrl");
        assert_eq!(primary_modifier_label(Os::Linux), "Ctrl");
    }

    #[test]
    fn config_dirs() {
        assert_eq!(
            config_dir_for(Os::MacOs, &fake(&[("HOME", "/home/u")])),
            Some(PathBuf::from("/home/u/Library/Application Support/terastory"))
        );
        assert_eq!(
            config_dir_for(Os::Linux, &fake(&[("HOME", "/home/u"), ("XDG_CONFIG_HOME", "/x")])),
            Some(PathBuf::from("/x/terastory"))
        );
        // 相対の XDG_CONFIG_HOME は仕様（XDG Base Directory）どおり無視する
        assert_eq!(
            config_dir_for(Os::Linux, &fake(&[("HOME", "/home/u"), ("XDG_CONFIG_HOME", "rel")])),
            Some(PathBuf::from("/home/u/.config/terastory"))
        );
        assert_eq!(config_dir_for(Os::Windows, &fake(&[])), None);
    }
}
