//! The single view model the frontend renders from.
//!
//! Instead of many fine-grained events, the backend pushes one [`Snapshot`]
//! whenever anything visible changes. The UI replaces its state with it, which
//! keeps the two sides trivially in sync.

use serde::Serialize;
use tauri::{AppHandle, Emitter, EventTarget, Manager, Runtime};

use crate::features::downloads::DownloadItem;
use crate::features::focus::FocusView;
use crate::features::waiting::WaitingItem;
use crate::services::{ServiceConfig, ServiceId};
use crate::settings::AppSettings;
use crate::state::{now_ms, AppState, Presenting};

/// Event name for snapshot pushes.
pub const SNAPSHOT_EVENT: &str = "cloister://snapshot";

/// A configured service plus its live status.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceView {
    #[serde(flatten)]
    pub config: ServiceConfig,
    pub unread: u32,
    pub loaded: bool,
}

/// Everything the main window needs to draw itself.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// Increases with every snapshot, so the UI can ignore stale ones that arrive late.
    pub revision: u64,
    pub services: Vec<ServiceView>,
    pub active: Option<ServiceId>,
    pub veil: bool,
    pub focus: Option<FocusView>,
    pub unread_total: u32,
    pub settings: AppSettings,
    /// Cloister is locked; only the lock screen is shown.
    pub locked: bool,
    /// A Cloister PIN is set, so Cloister can be locked.
    pub has_pin: bool,
    /// Windows Hello is set up on this computer and can unlock as well as the PIN.
    pub hello_available: bool,
    /// Number of notifications in the in-memory history.
    pub history_count: usize,
    /// When the newest notification in the history arrived (Unix ms).
    pub history_latest_ms: Option<u64>,
    /// Files saved from service pages this run, newest first.
    pub downloads: Vec<DownloadItem>,
    /// People waiting for a reply: waiting ones newest first, then snoozed ones.
    pub waiting: Vec<WaitingItem>,
    /// "Pause in background" is supported on this system.
    pub can_pause: bool,
    /// Presenting mode, while it is on.
    pub presenting: Option<Presenting>,
    /// This system can hide Cloister from screen sharing.
    pub can_hide_from_capture: bool,
}

/// Builds a snapshot from current state, taking each lock in turn.
pub fn build<R: Runtime>(app: &AppHandle<R>) -> Snapshot {
    let state = app.state::<AppState>();
    let configs = state.registry().all().to_vec();
    let settings = state.settings().get().clone();
    let has_pin = state.can_lock();
    let waiting = state.waiting().list.items();
    let session = state.session();
    let now = now_ms();

    let services = configs
        .into_iter()
        .map(|config| ServiceView {
            unread: session.unread.get(&config.id).copied().unwrap_or(0),
            loaded: session.loaded.contains(&config.id),
            config,
        })
        .collect();

    Snapshot {
        revision: state.next_revision(),
        services,
        active: session.active.clone(),
        veil: session.veil,
        // An expired session stays visible until the UI ends it, so its held
        // notifications always reach the summary.
        focus: session.focus.as_ref().map(|f| f.view(now)),
        unread_total: session.unread_total(),
        settings,
        locked: session.locked,
        has_pin,
        hello_available: state.hello_available,
        history_count: session.history.len(),
        history_latest_ms: session.history.latest_ms(),
        downloads: session.downloads.items(),
        waiting,
        can_pause: crate::platform::CAN_PAUSE,
        presenting: session.presenting,
        can_hide_from_capture: crate::runtime::capture::SUPPORTED,
    }
}

/// Pushes a fresh snapshot to the main UI webview only (never to service pages).
pub fn publish<R: Runtime>(app: &AppHandle<R>) {
    if let Err(err) = app.emit_to(EventTarget::webview(crate::MAIN_LABEL), SNAPSHOT_EVENT, build(app)) {
        log::warn!("failed to publish snapshot: {err}");
    }
}
