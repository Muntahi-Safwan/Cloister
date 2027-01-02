//! Hands files dropped on a sidebar tile to that service's page.
//!
//! The page gets them as if they had been dropped on it (a `drop` event with
//! the files), so WhatsApp opens its send preview, Discord its upload dialog,
//! and so on. If the page ignores the drop, the bridge tries the page's own
//! file picker input, and the UI is told whether either worked.

use base64::Engine as _;
use tauri::{AppHandle, Manager, Runtime};

use super::webviews;
use crate::error::{AppError, AppResult};
use crate::features::dropped_files::{self, PendingDrop};
use crate::state::AppState;

/// Base64 characters sent to the page per script call.
const CHUNK_CHARS: usize = 3 * 1024 * 1024;

/// Records the files the OS reported as dropped on the main window.
pub fn remember<R: Runtime>(app: &AppHandle<R>, paths: Vec<std::path::PathBuf>) {
    app.state::<AppState>().session().pending_drop =
        Some(PendingDrop { paths, at: std::time::Instant::now() });
}

/// Sends the most recent drop to `service_id`'s page. Returns how many files went.
pub fn deliver<R: Runtime>(app: &AppHandle<R>, service_id: &str) -> AppResult<usize> {
    let pending = app
        .state::<AppState>()
        .session()
        .pending_drop
        .take()
        .filter(|d| d.is_fresh(std::time::Instant::now()))
        .ok_or_else(|| AppError::InvalidInput("Drop the files again.".into()))?;
    let files = dropped_files::select(&pending.paths, |p| {
        std::fs::metadata(p).ok().filter(std::fs::Metadata::is_file).map(|m| m.len())
    })
    .map_err(|refusal| AppError::InvalidInput(refusal.message()))?;

    let webview = app.get_webview(&webviews::label_for(service_id)).ok_or_else(|| {
        AppError::InvalidInput("Open the service first, then drop the files on it again.".into())
    })?;

    let token = format!(
        "{:x}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
    );
    let mut meta = Vec::with_capacity(files.len());
    for (index, file) in files.iter().enumerate() {
        let bytes = std::fs::read(&file.path)
            .map_err(|err| AppError::InvalidInput(format!("Could not read {}: {err}", file.name)))?;
        let encoded = base64::engine::general_purpose::STANDARD.encode(&bytes);
        let mut rest = encoded.as_str();
        // Always at least one call, so empty files arrive too.
        loop {
            let split = rest.len().min(CHUNK_CHARS);
            let (chunk, tail) = rest.split_at(split);
            webview.eval(format!(
                "window.__CLOISTER__ && window.__CLOISTER__.dropChunk({}, {index}, {});",
                js_string(&token),
                js_string(chunk)
            ))?;
            rest = tail;
            if rest.is_empty() {
                break;
            }
        }
        meta.push(serde_json::json!({ "name": file.name, "type": file.mime }));
    }
    webview.eval(format!(
        "window.__CLOISTER__ && window.__CLOISTER__.dropFiles({}, {});",
        js_string(&token),
        serde_json::Value::Array(meta)
    ))?;
    log::info!("handed {} dropped file(s) to {service_id}", files.len());
    Ok(files.len())
}

/// A JavaScript string literal for `text`.
fn js_string(text: &str) -> String {
    serde_json::Value::String(text.to_owned()).to_string()
}
