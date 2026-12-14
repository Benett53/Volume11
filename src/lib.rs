//! Volume11 — per-application volume management for Windows and Linux.
//!
//! The binary is a thin shell around this library, which also lets the examples
//! and tests exercise the audio layer without duplicating module trees.

//!
//! Platform specific modules keep one public surface: the Linux files live
//! next to the Windows ones with a `_linux` suffix and are selected here.

#[cfg_attr(target_os = "linux", path = "alert_linux.rs")]
pub mod alert;
pub mod audio;
#[cfg_attr(target_os = "linux", path = "autostart_linux.rs")]
pub mod autostart;
pub mod config;
#[cfg_attr(target_os = "linux", path = "instance_linux.rs")]
pub mod instance;
#[cfg(target_os = "linux")]
pub mod pngutil;
#[cfg_attr(target_os = "linux", path = "tray_linux.rs")]
pub mod tray;
pub mod ui;
pub mod update;

/// Debug and test builds go by their own names and leave real levels alone,
/// so they never change anything belonging to the installed copy.
pub const DEV_BUILD: bool = cfg!(any(debug_assertions, test));
/// Name of files and sockets.
pub const APP_ID: &str = if DEV_BUILD {
    "volume11-dev"
} else {
    "volume11"
};
/// Name of folders and registry values on Windows.
pub const APP_NAME: &str = if DEV_BUILD {
    "Volume11-dev"
} else {
    "Volume11"
};

/// Whether volumes, mute states and the default device may be changed. A debug
/// build only reads them unless `VOLUME11_REAL_AUDIO=1` asks otherwise.
pub fn may_change_audio() -> bool {
    !DEV_BUILD || std::env::var("VOLUME11_REAL_AUDIO").is_ok_and(|value| value == "1")
}
