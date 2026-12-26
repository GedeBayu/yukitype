//! YukiType — engine auto koreksi system-wide untuk Windows,
//! Bahasa Indonesia + Inggris. Lihat README.md dan HANDOFF.md.

pub mod app;
pub mod autostart;
pub mod buffer;
pub mod dict_fetch;
pub mod engine;
pub mod settings;
pub mod single_instance;
pub mod smart;
pub mod state;
pub mod theme;
pub mod updater;
#[cfg(windows)]
pub mod win;
