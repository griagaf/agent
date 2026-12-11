//! Общие настройки Windows для проб UI Automation и ввода.

#[cfg(windows)]
mod automation;

#[cfg(windows)]
pub use automation::{Automation, use_physical_coordinates};
