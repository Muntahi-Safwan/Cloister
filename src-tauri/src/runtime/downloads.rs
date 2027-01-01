//! Saves files that service pages download, and opens them afterwards.
//!
//! Every download goes to the user's Downloads folder without a prompt, the
//! way a browser does by default. Progress and the result show in Cloister's
//! title bar instead of the engine's own download UI.

use std::path::{Path, PathBuf};

use tauri::webview::DownloadEvent;
use tauri::{AppHandle, Manager, Runtime, Webview};
use tauri_plugin_opener::OpenerExt;

use crate::error::{AppError, AppResult};
use crate::features::downloads::{self, DownloadState};
use crate::services::ServiceId;
use crate::snapshot;
use crate::state::{now_ms, AppState};

/// The download handler for one service's webview.
pub fn handler<R: Runtime>(
    app: AppHandle<R>,
    service_id: ServiceId,
) -> impl Fn(Webview<R>, DownloadEvent<'_>) -> bool + Send + Sync + 'static {
    move |_webview, event| {
        match event {
            DownloadEvent::Requested { url, destination } => {
                let fallback = downloads_dir(&app);
                *destination = downloads::destination(destination, &fallback, Path::exists);
                log::info!("{service_id}: saving a download to {}", destination.display());
                app.state::<AppState>().session().downloads.start(
                    &service_id,
                    url.as_str(),
                    destination,
                    now_ms(),
                );
            }
            DownloadEvent::Finished { url, path, success } => {
                if !success {
                    log::warn!("{service_id}: a download failed");
                }
                app.state::<AppState>().session().downloads.finish(
                    &service_id,
                    url.as_str(),
                    path.as_deref(),
                    success,
                );
            }
            _ => {}
        }
        snapshot::publish(&app);
        true
    }
}

/// Saves a file that a service opened in a new window on one of its own hosts
/// (Discord opens attachments from `cdn.discordapp.com` this way). The engine
/// would put it in a popup Cloister cannot see, where the download is lost, so
/// Cloister fetches it itself and it shows up like any other download. If the
/// server refuses (it wants the page's sign-in), the link opens in the browser.
pub fn fetch<R: Runtime>(app: AppHandle<R>, service_id: ServiceId, url: url::Url) {
    tauri::async_runtime::spawn(async move {
        if let Err(err) = fetch_to_disk(&app, &service_id, &url).await {
            log::warn!("{service_id}: could not save a file link ({err}); opening it in the browser");
            if let Err(err) = app.opener().open_url(url.as_str(), None::<&str>) {
                log::warn!("could not open the file link externally: {err}");
            }
        }
    });
}

async fn fetch_to_disk<R: Runtime>(
    app: &AppHandle<R>,
    service_id: &str,
    url: &url::Url,
) -> Result<(), String> {
    let key = url.as_str().to_owned();
    let saved = save_url(url, &downloads_dir(app), |path| {
        log::info!("{service_id}: saving a file link to {}", path.display());
        app.state::<AppState>().session().downloads.start(service_id, &key, path, now_ms());
        snapshot::publish(app);
    })
    .await;
    match saved {
        Saved::Refused(err) => Err(err),
        Saved::Done(path) => {
            app.state::<AppState>().session().downloads.finish(service_id, &key, Some(&path), true);
            snapshot::publish(app);
            Ok(())
        }
        Saved::Broken(path, err) => {
            log::warn!("{service_id}: a file link stopped while saving: {err}");
            app.state::<AppState>().session().downloads.finish(service_id, &key, Some(&path), false);
            snapshot::publish(app);
            Ok(())
        }
    }
}

/// How saving a URL ended.
#[derive(Debug)]
enum Saved {
    /// Nothing was written: the request failed or the server said no.
    Refused(String),
    /// The whole file is at this path.
    Done(PathBuf),
    /// Saving started at this path and then failed; the partial file was removed.
    Broken(PathBuf, String),
}

/// Downloads `url` into `dir` under the name the server suggests (cleaned and
/// numbered), writing to a `.part` file that is renamed when complete. Calls
/// `started` with the final path once the server has answered.
async fn save_url(url: &url::Url, dir: &Path, started: impl FnOnce(&Path)) -> Saved {
    if rustls::crypto::CryptoProvider::get_default().is_none() {
        let _ = rustls::crypto::ring::default_provider().install_default();
    }
    let client = match reqwest::Client::builder()
        .user_agent(concat!("Mozilla/5.0 Cloister/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(20))
        .build()
    {
        Ok(client) => client,
        Err(err) => return Saved::Refused(err.to_string()),
    };
    let mut response = match client.get(url.clone()).send().await {
        Ok(r) if r.status().is_success() => r,
        Ok(r) => return Saved::Refused(format!("HTTP {}", r.status().as_u16())),
        Err(err) => return Saved::Refused(err.to_string()),
    };
    let suggested = response
        .headers()
        .get(reqwest::header::CONTENT_DISPOSITION)
        .and_then(|v| v.to_str().ok())
        .and_then(downloads::name_from_disposition)
        .unwrap_or_else(|| downloads::name_from_url(url));
    let path = downloads::destination(&dir.join(downloads::clean_file_name(&suggested)), dir, Path::exists);
    started(&path);

    let part = path.with_file_name(format!(
        "{}.part",
        path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
    ));
    let written: Result<(), String> = async {
        let mut file = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
            std::io::Write::write_all(&mut file, &chunk).map_err(|e| e.to_string())?;
        }
        std::io::Write::flush(&mut file).map_err(|e| e.to_string())?;
        drop(file);
        std::fs::rename(&part, &path).map_err(|e| e.to_string())
    }
    .await;
    match written {
        Ok(()) => Saved::Done(path),
        Err(err) => {
            let _ = std::fs::remove_file(&part);
            Saved::Broken(path, err)
        }
    }
}

/// Opens a finished download with its default app. Files that would run code
/// are shown in their folder instead.
pub fn open<R: Runtime>(app: &AppHandle<R>, id: u64) -> AppResult<()> {
    let (path, risky) = finished(app, id)?;
    if risky {
        return reveal_path(app, &path);
    }
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|err| AppError::InvalidInput(format!("Could not open the file: {err}")))
}

/// Shows a download in the system file manager.
pub fn reveal<R: Runtime>(app: &AppHandle<R>, id: u64) -> AppResult<()> {
    let (path, _) = finished(app, id)?;
    reveal_path(app, &path)
}

fn reveal_path<R: Runtime>(app: &AppHandle<R>, path: &Path) -> AppResult<()> {
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|err| AppError::InvalidInput(format!("Could not show the file: {err}")))
}

/// The path of a finished download that still exists. Only paths Cloister
/// saved itself can be opened, never one sent from the UI.
fn finished<R: Runtime>(app: &AppHandle<R>, id: u64) -> AppResult<(PathBuf, bool)> {
    let item = app
        .state::<AppState>()
        .session()
        .downloads
        .get(id)
        .cloned()
        .ok_or_else(|| AppError::InvalidInput("That download is no longer in the list.".into()))?;
    if item.state != DownloadState::Done {
        return Err(AppError::InvalidInput("That download has not finished.".into()));
    }
    if !item.path.exists() {
        return Err(AppError::InvalidInput(format!("{} was moved or deleted.", item.file_name)));
    }
    Ok((item.path, item.risky))
}

fn downloads_dir<R: Runtime>(app: &AppHandle<R>) -> PathBuf {
    let path = app.path();
    path.download_dir().or_else(|_| path.home_dir()).unwrap_or_else(|_| std::env::temp_dir())
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    use super::*;

    /// A fresh empty folder, removed when dropped.
    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("cloister-dl-test-{}-{n}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Serves one HTTP response to one connection, then stops.
    fn serve_once(response: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            stream.write_all(response).unwrap();
        });
        format!("http://{addr}")
    }

    fn run(url: &str, dir: &Path) -> (Saved, Option<PathBuf>) {
        let url = url::Url::parse(url).unwrap();
        let mut seen = None;
        let saved = tauri::async_runtime::block_on(save_url(&url, dir, |p| seen = Some(p.to_path_buf())));
        (saved, seen)
    }

    #[test]
    fn saves_under_the_servers_name_and_numbers_duplicates() {
        let dir = TempDir::new();
        std::fs::write(dir.path().join("report.pdf"), b"older").unwrap();
        let base = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Disposition: attachment; filename=\"report.pdf\"\r\nContent-Length: 5\r\nConnection: close\r\n\r\nhello",
        );
        let (saved, seen) = run(&format!("{base}/attachments/1/2/ignored.bin"), dir.path());
        let path = dir.path().join("report (1).pdf");
        assert!(matches!(saved, Saved::Done(ref p) if *p == path), "{saved:?}");
        assert_eq!(seen.as_deref(), Some(path.as_path()));
        assert_eq!(std::fs::read(&path).unwrap(), b"hello");
        assert!(!dir.path().join("report (1).pdf.part").exists());
    }

    #[test]
    fn falls_back_to_the_url_name_and_refuses_errors() {
        let dir = TempDir::new();
        let base = serve_once(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        let (saved, _) = run(&format!("{base}/a/My%20notes.pka?ex=1"), dir.path());
        assert!(matches!(saved, Saved::Done(ref p) if p.ends_with("My notes.pka")), "{saved:?}");

        let base = serve_once(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        let (saved, seen) = run(&format!("{base}/a/secret.pdf"), dir.path());
        assert!(matches!(saved, Saved::Refused(ref e) if e == "HTTP 403"), "{saved:?}");
        assert!(seen.is_none());
    }

    #[test]
    fn removes_a_partial_file_when_the_connection_drops() {
        let dir = TempDir::new();
        let base =
            serve_once(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\nConnection: close\r\n\r\nonly a little");
        let (saved, _) = run(&format!("{base}/a/big.zip"), dir.path());
        assert!(matches!(saved, Saved::Broken(..)), "{saved:?}");
        assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none(), "nothing should be left behind");
    }
}
