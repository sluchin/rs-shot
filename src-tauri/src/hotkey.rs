//! 撮影のキー (ホットキー) の表記を解釈するモジュール.
//!
//! 表記は `Ctrl+Alt+S` の形です. 修飾キーを `+` でつないで, 最後にキーを書きます.
//! OS ごとのキーの登録 (Windows と macOS のプラグイン, Linux のポータル) に渡す形へ, 変換できます.

use std::fmt;

/// 修飾キー 1 つの, 正規の名前と, ポータル (XDG shortcuts) での名前.
const MODIFIERS: [(&str, &str); 4] = [
    ("Ctrl", "CTRL"),
    ("Alt", "ALT"),
    ("Shift", "SHIFT"),
    ("Super", "LOGO"),
];

/// 名前のあるキーの, 正規の名前と, ポータルでの名前 (X11 のキーシンボル).
const NAMED_KEYS: [(&str, &str); 24] = [
    ("Space", "space"),
    ("Enter", "Return"),
    ("Tab", "Tab"),
    ("Home", "Home"),
    ("End", "End"),
    ("PageUp", "Page_Up"),
    ("PageDown", "Page_Down"),
    ("Insert", "Insert"),
    ("Delete", "Delete"),
    ("Up", "Up"),
    ("Down", "Down"),
    ("Left", "Left"),
    ("Right", "Right"),
    ("Minus", "minus"),
    ("Equal", "equal"),
    ("BracketLeft", "bracketleft"),
    ("BracketRight", "bracketright"),
    ("Semicolon", "semicolon"),
    ("Quote", "apostrophe"),
    ("Comma", "comma"),
    ("Period", "period"),
    ("Slash", "slash"),
    ("Backslash", "backslash"),
    ("Backquote", "grave"),
];

/// 記号で書いたキーの, 正規の名前 (キーの位置で決まる. `@` `^` `:` は JIS 配列のキー).
const SYMBOL_KEYS: [(&str, &str); 14] = [
    ("-", "Minus"),
    ("=", "Equal"),
    ("[", "BracketLeft"),
    ("]", "BracketRight"),
    (";", "Semicolon"),
    ("'", "Quote"),
    (",", "Comma"),
    (".", "Period"),
    ("/", "Slash"),
    ("\\", "Backslash"),
    ("`", "Backquote"),
    ("@", "BracketLeft"),
    ("^", "Equal"),
    (":", "Quote"),
];

/// 撮影のキー.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hotkey {
    /// Ctrl を押すか.
    pub ctrl: bool,
    /// Alt (macOS では Option) を押すか.
    pub alt: bool,
    /// Shift を押すか.
    pub shift: bool,
    /// Super (Windows キー, macOS では Command) を押すか.
    pub meta: bool,
    /// 修飾キーではないキーの, 正規の名前 (`S`, `5`, `F5`, `Space` など).
    pub key: String,
}

impl Hotkey {
    /// 表記を解釈します.
    ///
    /// 修飾キーは `Ctrl` (`Control`), `Alt` (`Option`), `Shift`, `Super` (`Meta`, `Cmd`, `Command`, `Win`).
    /// キーは, 英字, 数字, `F1` から `F24`, `Space`, `Enter`, `Tab`, `Home`, `End`, `PageUp`, `PageDown`,
    /// `Insert`, `Delete`, `Up`, `Down`, `Left`, `Right` と, 記号のキー (`Minus`, `Equal`, `BracketLeft`, `BracketRight`,
    /// `Semicolon`, `Quote`, `Comma`, `Period`, `Slash`, `Backslash`, `Backquote`) です. 記号の文字 (`-` `=` `[` `]` `;` `'` `,` `.` `/` `\` と JIS 配列の `@` `^` `:`) でも書けます.
    /// 英字は, 大文字と小文字を区別しません.
    /// 文字を打つだけのキーを奪わないよう, `Shift` 以外の修飾キーが, 1 つは要ります.
    ///
    /// # Arguments
    ///
    /// * `text` - キーの表記.
    ///
    /// # Returns
    ///
    /// 解釈したキー. 解釈できなければ, [`Err`] (表示用の理由).
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut hotkey = Hotkey {
            ctrl: false,
            alt: false,
            shift: false,
            meta: false,
            key: String::new(),
        };
        let parts: Vec<&str> = text.split('+').map(str::trim).collect();
        let (key, modifiers) = parts
            .split_last()
            .filter(|(key, _)| !key.is_empty())
            .ok_or_else(|| format!("The key is empty: {text:?}"))?;
        for modifier in modifiers {
            let slot = match modifier.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => &mut hotkey.ctrl,
                "alt" | "option" => &mut hotkey.alt,
                "shift" => &mut hotkey.shift,
                "super" | "meta" | "cmd" | "command" | "win" => &mut hotkey.meta,
                _ => return Err(format!("Unknown modifier {modifier:?} in {text:?}")),
            };
            if *slot {
                return Err(format!("The modifier {modifier:?} is repeated in {text:?}"));
            }
            *slot = true;
        }
        hotkey.key =
            normalize_key(key).ok_or_else(|| format!("Unknown key {key:?} in {text:?}"))?;
        if !(hotkey.ctrl || hotkey.alt || hotkey.meta) {
            return Err(format!(
                "Add Ctrl, Alt or Super to the key so that it does not take the plain typing: {text:?}"
            ));
        }
        Ok(hotkey)
    }

    /// OS のキーの登録に渡す表記 (`Ctrl+Alt+S`). 正規の表記と同じです.
    ///
    /// # Returns
    ///
    /// 修飾キーを `Ctrl`, `Alt`, `Shift`, `Super` の順に並べて, キーを続けた表記.
    pub fn to_accelerator(&self) -> String {
        self.to_string()
    }

    /// ポータル (xdg-desktop-portal の GlobalShortcuts) に渡す表記 (`CTRL+ALT+s`).
    ///
    /// # Returns
    ///
    /// XDG shortcuts の表記. 修飾キーは大文字 (`CTRL` `ALT` `SHIFT` `LOGO`), キーは X11 のキーシンボル.
    pub fn to_portal_trigger(&self) -> String {
        let flags = [self.ctrl, self.alt, self.shift, self.meta];
        let mut parts: Vec<String> = MODIFIERS
            .iter()
            .zip(flags)
            .filter(|(_, on)| *on)
            .map(|((_, portal), _)| (*portal).to_string())
            .collect();
        parts.push(portal_key(&self.key));
        parts.join("+")
    }
}

impl fmt::Display for Hotkey {
    /// 正規の表記にします (`Ctrl+Alt+Shift+Super+キー`).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let flags = [self.ctrl, self.alt, self.shift, self.meta];
        for ((name, _), on) in MODIFIERS.iter().zip(flags) {
            if on {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

/// キーの名前を, 正規の名前にします.
///
/// # Arguments
///
/// * `key` - 修飾キーではないキーの名前.
///
/// # Returns
///
/// 正規の名前. 使えないキーなら, `None`.
fn normalize_key(key: &str) -> Option<String> {
    let lower = key.to_ascii_lowercase();
    if lower.len() == 1 && lower.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Some(lower.to_ascii_uppercase());
    }
    if let Some(number) = lower.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
        return (1..=24).contains(&number).then(|| format!("F{number}"));
    }
    if let Some((_, name)) = SYMBOL_KEYS.iter().find(|(symbol, _)| *symbol == key) {
        return Some((*name).to_string());
    }
    NAMED_KEYS
        .iter()
        .find(|(name, _)| name.to_ascii_lowercase() == lower)
        .map(|(name, _)| (*name).to_string())
}

/// 正規のキーの名前を, ポータルでの名前 (X11 のキーシンボル) にします.
///
/// # Arguments
///
/// * `key` - 正規のキーの名前 (`normalize_key` の結果).
///
/// # Returns
///
/// 英字は小文字. 名前のあるキーは, 対応するキーシンボル. それ以外 (数字, `F5`, `Left` など) は, そのまま.
fn portal_key(key: &str) -> String {
    if key.len() == 1 && key.chars().all(|c| c.is_ascii_alphabetic()) {
        return key.to_ascii_lowercase();
    }
    NAMED_KEYS
        .iter()
        .find(|(name, _)| *name == key)
        .map_or_else(|| key.to_string(), |(_, portal)| (*portal).to_string())
}
