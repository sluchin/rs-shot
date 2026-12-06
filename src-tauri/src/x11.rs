//! X11 で, 操作中のウィンドウを撮るモジュール (Linux).
//!
//! X11 では, アプリが他のウィンドウの画像を読めます. 操作中のウィンドウは, ルートウィンドウの
//! `_NET_ACTIVE_WINDOW` で分かります. 実際の画面が要るので, カバレッジの計測からは外している.

use std::path::Path;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt, ImageFormat, ImageOrder};

/// 操作中のウィンドウを撮って, PNG で `dest` に書きます.
///
/// # Arguments
///
/// * `dest` - 画像を書くパス.
///
/// # Returns
///
/// 失敗したら, [`Err`] (X サーバーにつなげない, 操作中のウィンドウが無い, 撮れない, 書けない).
#[cfg(not(tarpaulin_include))]
pub fn capture_active_window(dest: &Path) -> Result<(), String> {
    let fail = |e: &dyn std::fmt::Display| format!("X11 failed: {e}");
    let (conn, screen_number) = x11rb::connect(None).map_err(|e| fail(&e))?;
    let setup = conn.setup();
    let root = setup.roots[screen_number].root;

    let atom = conn
        .intern_atom(false, b"_NET_ACTIVE_WINDOW")
        .map_err(|e| fail(&e))?
        .reply()
        .map_err(|e| fail(&e))?
        .atom;
    let property = conn
        .get_property(false, root, atom, AtomEnum::WINDOW, 0, 1)
        .map_err(|e| fail(&e))?
        .reply()
        .map_err(|e| fail(&e))?;
    let window = property
        .value32()
        .and_then(|mut ids| ids.next())
        .filter(|id| *id != 0)
        .ok_or_else(|| "There is no focused window".to_string())?;

    let geometry = conn
        .get_geometry(window)
        .map_err(|e| fail(&e))?
        .reply()
        .map_err(|e| fail(&e))?;
    let image = conn
        .get_image(
            ImageFormat::Z_PIXMAP,
            window,
            0,
            0,
            geometry.width,
            geometry.height,
            !0,
        )
        .map_err(|e| fail(&e))?
        .reply()
        .map_err(|e| fail(&e))?;

    let bits_per_pixel = setup
        .pixmap_formats
        .iter()
        .find(|format| format.depth == image.depth)
        .map(|format| format.bits_per_pixel);
    if bits_per_pixel != Some(32) || setup.image_byte_order != ImageOrder::LSB_FIRST {
        return Err(format!(
            "Unsupported X11 pixel format (depth {}, {bits_per_pixel:?} bits per pixel)",
            image.depth
        ));
    }
    let pixels = crate::capture::bgrx_to_rgba(
        &image.data,
        u32::from(geometry.width),
        u32::from(geometry.height),
    )
    .ok_or_else(|| "The X11 image has an unexpected size".to_string())?;
    image::RgbaImage::from_raw(
        u32::from(geometry.width),
        u32::from(geometry.height),
        pixels,
    )
    .ok_or_else(|| "The X11 image has an unexpected size".to_string())?
    .save(dest)
    .map_err(|e| format!("Could not write {}: {e}", dest.display()))
}
