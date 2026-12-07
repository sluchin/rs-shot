//! Windows でウィンドウの一覧を取り, 選んだウィンドウを撮るモジュール (`xcap`).
//!
//! Windows には, ウィンドウを選ぶ標準の画面が無いので, 画面のクリックで選ばせます (マウスのフック).
//! アプリが一覧を出す方法 (`list_windows`) も残しています.

use crate::model::WindowInfo;
use std::path::Path;

/// 撮れるウィンドウの一覧を返します.
///
/// 最小化したウィンドウ, タイトルのないウィンドウ, このアプリのウィンドウは, 含めません.
///
/// # Returns
///
/// ウィンドウの一覧. 失敗したら, [`Err`].
pub fn list_windows() -> Result<Vec<WindowInfo>, String> {
    let own_pid = std::process::id();
    let windows = xcap::Window::all().map_err(|e| e.to_string())?;
    Ok(windows
        .iter()
        .filter_map(|window| {
            // 項目を取れないウィンドウ (閉じかけなど) は, 飛ばす.
            let (id, title, app_name) = (
                window.id().ok()?,
                window.title().ok()?,
                window.app_name().ok()?,
            );
            let own = window.pid().ok() == Some(own_pid);
            let minimized = window.is_minimized().unwrap_or(true);
            (!own && !minimized && !title.trim().is_empty()).then_some(WindowInfo {
                id,
                title,
                app_name,
            })
        })
        .collect())
}

/// 指定したウィンドウを撮って, PNG で `dest` に書きます.
///
/// # Arguments
///
/// * `id` - ウィンドウの ID.
/// * `dest` - 画像を書くパス.
///
/// # Returns
///
/// 失敗したら, [`Err`] (ウィンドウが無い, 撮れない, 書けない).
pub fn capture_window(id: u32, dest: &Path) -> Result<(), String> {
    let windows = xcap::Window::all().map_err(|e| e.to_string())?;
    let window = windows
        .iter()
        .find(|window| window.id().ok() == Some(id))
        .ok_or_else(|| format!("The window {id} was not found"))?;
    let image = window.capture_image().map_err(|e| e.to_string())?;
    image
        .save(dest)
        .map_err(|e| format!("Could not write {}: {e}", dest.display()))
}

/// 画面の座標 `(x, y)` にある, いちばん手前のウィンドウを撮って, PNG で `dest` に書きます.
///
/// 最小化したウィンドウ, タイトルのないウィンドウ, このアプリのウィンドウは, 対象にしません.
///
/// # Arguments
///
/// * `x` - 画面の x 座標.
/// * `y` - 画面の y 座標.
/// * `dest` - 画像を書くパス.
///
/// # Returns
///
/// 失敗したら, [`Err`] (その位置にウィンドウが無い, 撮れない, 書けない).
pub fn capture_at(x: i32, y: i32, dest: &Path) -> Result<(), String> {
    let own_pid = std::process::id();
    // `Window::all` は, 手前のウィンドウから順に返す.
    let windows = xcap::Window::all().map_err(|e| e.to_string())?;
    let window = windows
        .iter()
        .find(|window| contains(window, x, y, own_pid))
        .ok_or_else(|| format!("There is no window at ({x}, {y})"))?;
    let image = window.capture_image().map_err(|e| e.to_string())?;
    image
        .save(dest)
        .map_err(|e| format!("Could not write {}: {e}", dest.display()))
}

/// ウィンドウが, 画面の座標を含む, 撮れる対象か.
fn contains(window: &xcap::Window, x: i32, y: i32, own_pid: u32) -> bool {
    let (Ok(wx), Ok(wy), Ok(w), Ok(h)) = (window.x(), window.y(), window.width(), window.height())
    else {
        return false;
    };
    let inside = x >= wx
        && y >= wy
        && i64::from(x) < i64::from(wx) + i64::from(w)
        && i64::from(y) < i64::from(wy) + i64::from(h);
    inside
        && window.pid().ok() != Some(own_pid)
        && !window.is_minimized().unwrap_or(true)
        && window.title().is_ok_and(|title| !title.trim().is_empty())
}

use std::sync::atomic::{AtomicI32, Ordering};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    TranslateMessage, UnhookWindowsHookEx, MSG, MSLLHOOKSTRUCT, WH_MOUSE_LL, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP,
};

/// クリックの結果. 0 は待機中, 1 は左クリック, 2 は右クリック (取り消し).
static CLICK: AtomicI32 = AtomicI32::new(0);
static CLICK_X: AtomicI32 = AtomicI32::new(0);
static CLICK_Y: AtomicI32 = AtomicI32::new(0);
/// フックを置いたスレッドの ID (メッセージループを止めるため).
static HOOK_THREAD: AtomicI32 = AtomicI32::new(0);

/// マウスのフック. 左と右のクリックを受けて, ほかのウィンドウへは渡さない.
unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code < 0 {
        return unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    }
    let message = wparam as u32;
    match message {
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => {
            let info = unsafe { &*(lparam as *const MSLLHOOKSTRUCT) };
            CLICK_X.store(info.pt.x, Ordering::SeqCst);
            CLICK_Y.store(info.pt.y, Ordering::SeqCst);
            let kind = if message == WM_LBUTTONDOWN { 1 } else { 2 };
            CLICK.store(kind, Ordering::SeqCst);
            // メッセージループを止める.
            unsafe {
                PostThreadMessageW(HOOK_THREAD.load(Ordering::SeqCst) as u32, WM_QUIT, 0, 0);
            }
            1
        }
        // 押した側と対のボタンの上げも, ほかへ渡さない.
        WM_LBUTTONUP | WM_RBUTTONUP => 1,
        _ => unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) },
    }
}

/// 画面のクリックを待って, その座標を返します.
///
/// 左クリックの座標を返します. クリックは, ほかのウィンドウへ渡しません. 右クリックは取り消しです.
///
/// # Returns
///
/// 左クリックの座標. 右クリックのときは, `None`. フックを置けなければ, [`Err`].
pub fn wait_click() -> Result<Option<(i32, i32)>, String> {
    CLICK.store(0, Ordering::SeqCst);
    // SAFETY: フックの手続きは, 上で定義した `mouse_proc`. このスレッドのメッセージループで動かし, 最後に外す.
    unsafe {
        HOOK_THREAD.store(GetCurrentThreadId() as i32, Ordering::SeqCst);
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), std::ptr::null_mut(), 0);
        if hook.is_null() {
            return Err("Could not install the mouse hook".to_string());
        }
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hook);
    }
    Ok((CLICK.load(Ordering::SeqCst) == 1).then(|| {
        (
            CLICK_X.load(Ordering::SeqCst),
            CLICK_Y.load(Ordering::SeqCst),
        )
    }))
}
