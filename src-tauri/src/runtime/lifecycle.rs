//! Background housekeeping.
//!
//! A background thread wakes up every 30 seconds to:
//! * close the webview of every "unload when idle" service that has not been
//!   on screen for the configured number of minutes (it reloads when opened);
//! * suspend and periodically wake "pause in background" services (`pause.rs`);
//! * apply away actions such as auto-lock and auto-Veil (see `away.rs`);
//! * every five minutes, reload hidden pages that have grown too large (`refresh.rs`).

use std::thread;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, Runtime};

use super::webviews;
use crate::features::memory_target;
use crate::services::BackgroundMode;
use crate::snapshot;
use crate::state::AppState;

const SWEEP_INTERVAL: Duration = Duration::from_secs(30);

/// Oversized pages are looked for every this many sweeps (five minutes).
const REFRESH_EVERY_SWEEPS: u32 = 10;

/// Starts the idle sweeper thread.
pub fn start<R: Runtime>(app: AppHandle<R>) {
    thread::Builder::new()
        .name("cloister-idle-sweeper".into())
        .spawn(move || {
            let mut sweeps: u32 = 0;
            loop {
                thread::sleep(SWEEP_INTERVAL);
                sweep(&app);
                super::pause::tick(&app);
                super::away::check(&app);
                sweeps = sweeps.wrapping_add(1);
                if sweeps % REFRESH_EVERY_SWEEPS == 0 {
                    super::refresh::check(&app);
                }
            }
        })
        .map(|_| ())
        .unwrap_or_else(|err| log::error!("could not start idle sweeper: {err}"));
}

/// Records that a service was just on screen.
pub fn touch<R: Runtime>(app: &AppHandle<R>, service_id: &str) {
    app.state::<AppState>().session().last_seen.insert(service_id.to_string(), Instant::now());
}

/// Lowers the memory target of pages that have been hidden for a while.
fn lower_idle_memory<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<AppState>();
    let setting_on = state.settings().get().low_memory_background;
    let suspended: std::collections::HashSet<String> = state
        .registry()
        .all()
        .iter()
        .filter(|s| s.options.background == BackgroundMode::Pause && crate::platform::CAN_PAUSE)
        .map(|s| s.id.clone())
        .collect();
    let due: Vec<String> = {
        let mut session = state.session();
        let loaded = session.loaded.clone();
        session.low_memory.retain(|id| loaded.contains(id));
        let now = Instant::now();
        session
            .loaded
            .iter()
            .filter(|id| !session.low_memory.contains(*id))
            .filter(|id| {
                memory_target::should_lower(
                    setting_on,
                    session.active.as_deref() == Some(id.as_str()),
                    suspended.contains(*id),
                    session.last_seen.get(*id).map(|seen| now.duration_since(*seen)),
                )
            })
            .cloned()
            .collect()
    };
    for id in due {
        if let Some(webview) = app.get_webview(&webviews::label_for(&id)) {
            crate::platform::set_background_memory(&webview, true);
            state.session().low_memory.insert(id);
        }
    }
}

/// Brings back snoozed "Waiting on me" items whose time has come, with a reminder.
fn wake_snoozed<R: Runtime>(app: &AppHandle<R>) {
    let state = app.state::<AppState>();
    let woken = {
        let mut waiting = state.waiting();
        let woken = waiting.list.wake_due(crate::state::now_ms());
        if !woken.is_empty() {
            waiting.save();
        }
        woken
    };
    if woken.is_empty() {
        return;
    }
    let (quiet, private) = {
        let session = state.session();
        let now = crate::state::now_ms();
        (
            session.presenting.is_some() || session.focus.as_ref().is_some_and(|f| f.is_running(now)),
            session.veil || session.locked,
        )
    };
    snapshot::publish(app);
    if quiet {
        return; // it is back in the list; no toast during a call or a focus session
    }
    for item in woken {
        let service = state.registry().get(&item.service_id).ok().map(|s| s.name.clone()).unwrap_or_default();
        let (title, body) = match (&item.sender, private) {
            (Some(sender), false) => (format!("Reply to {sender}"), format!("Reminder · {service}")),
            _ => ("Someone is waiting for a reply".to_string(), format!("Reminder · {service}")),
        };
        super::notifications::show_service_toast(app, &item.service_id, &title, &body);
    }
}

fn sweep<R: Runtime>(app: &AppHandle<R>) {
    lower_idle_memory(app);
    wake_snoozed(app);
    let state = app.state::<AppState>();
    let idle_limit = Duration::from_secs(u64::from(state.settings().get().unload_after_minutes) * 60);
    let unloadable: Vec<String> = state
        .registry()
        .all()
        .iter()
        .filter(|s| s.options.background == BackgroundMode::UnloadWhenIdle)
        .map(|s| s.id.clone())
        .collect();

    let expired: Vec<String> = {
        let session = state.session();
        unloadable
            .into_iter()
            .filter(|id| session.active.as_deref() != Some(id.as_str()) && session.loaded.contains(id))
            .filter(|id| session.last_seen.get(id).is_none_or(|seen| seen.elapsed() >= idle_limit))
            .collect()
    };

    if expired.is_empty() {
        return;
    }
    for id in &expired {
        // The user may have opened this service since the list was built.
        let still_idle = {
            let session = state.session();
            session.active.as_deref() != Some(id.as_str())
                && session.last_seen.get(id).is_none_or(|seen| seen.elapsed() >= idle_limit)
        };
        if !still_idle {
            continue;
        }
        if let Err(err) = webviews::unload(app, id) {
            log::warn!("could not unload idle service {id}: {err}");
        }
    }
    snapshot::publish(app);
}
