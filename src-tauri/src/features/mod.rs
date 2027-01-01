//! Product features expressed as pure, testable logic.
//!
//! Nothing in this module touches Tauri; the `runtime` module applies these
//! decisions to real windows, webviews and notifications.

pub mod away;
pub mod downloads;
pub mod dropped_files;
pub mod focus;
pub mod history;
pub mod link_limit;
pub mod memory_target;
pub mod notify;
pub mod passcode;
pub mod pause;
pub mod refresh;
pub mod saved_replies;
pub mod schedule;
pub mod waiting;
