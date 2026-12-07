//! `rs_shot::hotkey` の結合テスト.

use rs_shot::hotkey::Hotkey;

/// 修飾キーとキーを解釈し, 正規の表記 (順序をそろえた形) になること.
#[test]
fn test_parse_normalizes_the_notation() {
    let hotkey = Hotkey::parse(" shift + control+ alt +s ").unwrap();
    assert!(hotkey.ctrl && hotkey.alt && hotkey.shift && !hotkey.meta);
    assert_eq!(hotkey.key, "S");
    assert_eq!(hotkey.to_string(), "Ctrl+Alt+Shift+S");
    assert_eq!(hotkey.to_accelerator(), "Ctrl+Alt+Shift+S");
}

/// 修飾キーの別名 (Option, Cmd, Win など) を受け付けること.
#[test]
fn test_parse_accepts_modifier_aliases() {
    for name in ["Super", "Meta", "Cmd", "Command", "Win"] {
        let hotkey = Hotkey::parse(&format!("{name}+1")).unwrap();
        assert!(hotkey.meta, "{name}");
        assert_eq!(hotkey.to_string(), "Super+1");
    }
    assert!(Hotkey::parse("Option+F5").unwrap().alt);
}

/// 英字, 数字, ファンクションキー, 名前のあるキーを受け付けること.
#[test]
fn test_parse_accepts_the_keys() {
    for (text, expected) in [
        ("Ctrl+a", "Ctrl+A"),
        ("Ctrl+9", "Ctrl+9"),
        ("Ctrl+f1", "Ctrl+F1"),
        ("Ctrl+F24", "Ctrl+F24"),
        ("Ctrl+space", "Ctrl+Space"),
        ("Ctrl+PAGEUP", "Ctrl+PageUp"),
        ("Alt+left", "Alt+Left"),
        ("Alt+Right", "Alt+Right"),
        ("Alt+delete", "Alt+Delete"),
        ("Alt+@", "Alt+BracketLeft"),
        ("Alt+[", "Alt+BracketLeft"),
        ("Alt+bracketright", "Alt+BracketRight"),
        ("Alt+^", "Alt+Equal"),
        ("Alt+:", "Alt+Quote"),
        ("Ctrl+-", "Ctrl+Minus"),
        ("Ctrl+\\", "Ctrl+Backslash"),
        ("Ctrl+`", "Ctrl+Backquote"),
        ("Ctrl+.", "Ctrl+Period"),
    ] {
        assert_eq!(Hotkey::parse(text).unwrap().to_string(), expected, "{text}");
    }
}

/// 解釈できない表記は, 理由つきの失敗になること.
#[test]
fn test_parse_rejects_invalid_notations() {
    for text in [
        "",
        "Ctrl+",
        "Ctrl+Alt+Foo",
        "Ctrl+F0",
        "Ctrl+F25",
        "Ctrl+Fx",
        "Hyper+S",
        "Ctrl+Ctrl+S",
        "S",
        "Shift+S",
        "Ctrl+Escape",
    ] {
        assert!(Hotkey::parse(text).is_err(), "{text:?}");
    }
}

/// ポータルの表記 (修飾キーは大文字, キーは X11 のキーシンボル) になること.
#[test]
fn test_to_portal_trigger_uses_xdg_notation() {
    let cases = [
        ("Ctrl+Alt+S", "CTRL+ALT+s"),
        ("Super+Shift+5", "SHIFT+LOGO+5"),
        ("Ctrl+F5", "CTRL+F5"),
        ("Alt+@", "ALT+bracketleft"),
        ("Ctrl+`", "CTRL+grave"),
        ("Ctrl+'", "CTRL+apostrophe"),
        ("Ctrl+Space", "CTRL+space"),
        ("Ctrl+Enter", "CTRL+Return"),
        ("Ctrl+PageDown", "CTRL+Page_Down"),
        ("Alt+Left", "ALT+Left"),
    ];
    for (text, expected) in cases {
        assert_eq!(
            Hotkey::parse(text).unwrap().to_portal_trigger(),
            expected,
            "{text}"
        );
    }
}
