//! Linux のデスクトップのセッション (X11 か Wayland か) を判定するモジュール.
//!
//! X11 では, アプリが操作中のウィンドウを直接撮れます. Wayland では撮れないので, ポータルに頼みます.

/// セッションの種類から, X11 かどうかを判定します.
///
/// Wayland のセッションにも, XWayland のために `DISPLAY` が設定されるので, `XDG_SESSION_TYPE` を先に見ます.
///
/// # Arguments
///
/// * `session_type` - 環境変数 `XDG_SESSION_TYPE` (`x11`, `wayland`, `tty` など).
/// * `wayland_display` - 環境変数 `WAYLAND_DISPLAY`.
/// * `display` - 環境変数 `DISPLAY`.
///
/// # Returns
///
/// X11 のセッションなら `true`.
pub fn is_x11(
    session_type: Option<&str>,
    wayland_display: Option<&str>,
    display: Option<&str>,
) -> bool {
    match session_type {
        Some("x11") => true,
        Some("wayland") => false,
        _ => wayland_display.is_none_or(str::is_empty) && display.is_some_and(|d| !d.is_empty()),
    }
}

/// いまのセッションが X11 かどうかを返します (環境変数から判定します).
///
/// # Returns
///
/// X11 のセッションなら `true`.
#[cfg(not(tarpaulin_include))]
pub fn current_is_x11() -> bool {
    let var = |name: &str| std::env::var(name).ok();
    is_x11(
        var("XDG_SESSION_TYPE").as_deref(),
        var("WAYLAND_DISPLAY").as_deref(),
        var("DISPLAY").as_deref(),
    )
}
