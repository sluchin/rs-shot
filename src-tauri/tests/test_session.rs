//! `rs_shot::session` のテスト.

use rs_shot::session::is_x11;

/// セッションの種類があれば, それに従うこと (Wayland でも DISPLAY がある).
#[test]
fn test_is_x11_follows_the_session_type() {
    assert!(is_x11(Some("x11"), Some("wayland-0"), None));
    assert!(!is_x11(Some("wayland"), None, Some(":0")));
}

/// セッションの種類が分からないときは, 環境変数から判定すること.
#[test]
fn test_is_x11_falls_back_to_the_display_variables() {
    assert!(is_x11(None, None, Some(":0")));
    assert!(is_x11(Some("tty"), Some(""), Some(":0")));
    assert!(!is_x11(None, Some("wayland-0"), Some(":0")));
    assert!(!is_x11(None, None, None));
    assert!(!is_x11(None, None, Some("")));
}
