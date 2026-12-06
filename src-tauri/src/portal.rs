//! xdg-desktop-portal のスクリーンショットのポータルを呼ぶモジュール (Linux).
//!
//! Wayland では, ほかのウィンドウの画像をアプリが直接は読めません. ポータルに頼むと,
//! デスクトップ (GNOME など) が撮る対象 (ウィンドウ) を選ぶ画面を出して, 撮った画像の URI を返します.

use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};
use ashpd::desktop::screenshot::{AvailableTargets, Screenshot};
use ashpd::desktop::ResponseError;
use ashpd::Error;
use futures_util::StreamExt;

/// 撮影のキーの, ポータルでの ID.
const SHORTCUT_ID: &str = "capture";

/// ウィンドウを選んで撮るように, ポータルに頼みます.
///
/// # Returns
///
/// 撮った画像の URI. 利用者が取り消したときは, `None`. ポータルが失敗したら, [`Err`].
#[cfg(not(tarpaulin_include))]
pub async fn request_window() -> Result<Option<String>, String> {
    let result = Screenshot::request()
        .interactive(true)
        .modal(true)
        .target(AvailableTargets::Window)
        .send()
        .await
        .and_then(|request| request.response());
    match result {
        Ok(screenshot) => Ok(Some(screenshot.uri().as_str().to_string())),
        Err(Error::Response(ResponseError::Cancelled)) => Ok(None),
        Err(e) => Err(format!("Screenshot portal failed: {e}")),
    }
}

/// 撮影のキーを, GlobalShortcuts のポータルに登録して, 押されるたびに `on_activated` を呼びます.
///
/// 登録は, デスクトップ (GNOME 48 以降) が, 利用者に確かめます. `trigger` は希望で, 通らないことがあります.
/// 押されなくなる (セッションが閉じる) まで戻りません.
///
/// # Arguments
///
/// * `trigger` - 希望するキー (XDG shortcuts の表記. 例: `CTRL+ALT+s`).
/// * `on_bound` - 登録できたとき, 実際のキーの説明 (例: `Ctrl+Alt+S`) を受け取る.
/// * `on_activated` - キーが押されたとき.
///
/// # Returns
///
/// ポータルが使えない, または登録に失敗したら, [`Err`].
#[cfg(not(tarpaulin_include))]
pub async fn listen_shortcut(
    trigger: &str,
    on_bound: impl FnOnce(String),
    on_activated: impl Fn(),
) -> Result<(), String> {
    let fail = |e: Error| format!("Global shortcuts portal failed: {e}");
    let portal = GlobalShortcuts::new().await.map_err(fail)?;
    let session = portal
        .create_session(Default::default())
        .await
        .map_err(fail)?;
    let shortcut =
        NewShortcut::new(SHORTCUT_ID, "Capture the focused window").preferred_trigger(trigger);
    let bound = portal
        .bind_shortcuts(&session, &[shortcut], None, Default::default())
        .await
        .and_then(|request| request.response())
        .map_err(fail)?;
    let description = bound
        .shortcuts()
        .iter()
        .find(|shortcut| shortcut.id() == SHORTCUT_ID)
        .map(|shortcut| shortcut.trigger_description().to_string())
        .unwrap_or_default();
    on_bound(description);
    let mut activated = portal.receive_activated().await.map_err(fail)?;
    while let Some(event) = activated.next().await {
        if event.shortcut_id() == SHORTCUT_ID {
            on_activated();
        }
    }
    Ok(())
}
