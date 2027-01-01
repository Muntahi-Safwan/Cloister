//! Commands for saved replies and the "Waiting on me" list.

use tauri::{AppHandle, Manager, Runtime, Webview};

use crate::error::{AppError, AppResult};
use crate::features::saved_replies::SavedReply;
use crate::runtime::{inject, webviews};
use crate::snapshot::{self, Snapshot};
use crate::state::{now_ms, AppState};

/// Longest snooze: one week.
const MAX_SNOOZE_MINUTES: u32 = 7 * 24 * 60;

/// The saved replies, for the settings screen.
#[tauri::command]
pub fn get_saved_replies<R: Runtime>(app: AppHandle<R>) -> Vec<SavedReply> {
    app.state::<AppState>().replies().all().to_vec()
}

/// Saves the whole list of saved replies and tells open pages the new trigger words.
#[tauri::command]
pub fn set_saved_replies<R: Runtime>(
    app: AppHandle<R>,
    replies: Vec<SavedReply>,
) -> AppResult<Vec<SavedReply>> {
    let (saved, triggers) = {
        let state = app.state::<AppState>();
        let mut store = state.replies();
        let saved = store.replace(replies)?.to_vec();
        (saved, store.triggers())
    };
    let script = inject::set_reply_triggers_script(&triggers);
    for webview in webviews::service_webviews(&app) {
        let _ = webview.eval(&script);
    }
    Ok(saved)
}

/// A service page asks for the text of the saved reply whose trigger was just typed.
#[tauri::command]
pub fn bridge_saved_reply<R: Runtime>(
    app: AppHandle<R>,
    webview: Webview<R>,
    trigger: String,
) -> Option<String> {
    webviews::service_id_of(webview.label())?;
    app.state::<AppState>().replies().text_for(&trigger).map(str::to_owned)
}

/// Marks a "Waiting on me" item as handled.
#[tauri::command]
pub fn waiting_done<R: Runtime>(app: AppHandle<R>, id: u64) -> Snapshot {
    {
        let state = app.state::<AppState>();
        let mut waiting = state.waiting();
        if waiting.list.done(id) {
            waiting.save();
        }
    }
    publish(&app)
}

/// Hides a "Waiting on me" item for `minutes`; it comes back with a reminder.
#[tauri::command]
pub fn waiting_snooze<R: Runtime>(app: AppHandle<R>, id: u64, minutes: u32) -> AppResult<Snapshot> {
    if minutes == 0 || minutes > MAX_SNOOZE_MINUTES {
        return Err(AppError::InvalidInput("Snooze for up to a week.".into()));
    }
    {
        let state = app.state::<AppState>();
        let mut waiting = state.waiting();
        if waiting.list.snooze(id, now_ms() + u64::from(minutes) * 60_000) {
            waiting.save();
        }
    }
    Ok(publish(&app))
}

/// Empties the "Waiting on me" list.
#[tauri::command]
pub fn waiting_clear<R: Runtime>(app: AppHandle<R>) -> Snapshot {
    {
        let state = app.state::<AppState>();
        let mut waiting = state.waiting();
        waiting.list.clear();
        waiting.save();
    }
    publish(&app)
}

fn publish<R: Runtime>(app: &AppHandle<R>) -> Snapshot {
    snapshot::publish(app);
    snapshot::build(app)
}
