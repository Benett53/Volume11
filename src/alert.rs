//! Errors the user has to see although there is no window to show them in.

use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
use windows::core::HSTRING;

/// Show `message` in a message box. Returns once the box is closed.
///
/// Release builds have no console, so printing alone would be lost.
pub fn error(message: &str) {
    eprintln!("volume11: {message}");

    let text = HSTRING::from(message);
    let title = HSTRING::from("Volume11");
    // SAFETY: both strings outlive the call, and no owner window is passed.
    unsafe {
        MessageBoxW(None, &text, &title, MB_OK | MB_ICONERROR);
    }
}
