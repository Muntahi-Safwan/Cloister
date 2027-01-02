//! Files dropped on a service's sidebar tile: which of them may be handed to the
//! page, and what type each one is.
//!
//! The paths come only from the operating system's own drop event on the main
//! window, never from a page or the UI, and are used once, within a few seconds.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Most files handed over from one drop.
pub const MAX_FILES: usize = 10;
/// Largest single file, in bytes.
pub const MAX_FILE_BYTES: u64 = 100 * 1024 * 1024;
/// Largest total of one drop, in bytes.
pub const MAX_TOTAL_BYTES: u64 = 200 * 1024 * 1024;
/// How long a drop waits for the UI to say which tile it landed on.
pub const FRESH_FOR: Duration = Duration::from_secs(10);

/// Files the OS reported as dropped on the main window.
#[derive(Debug, Clone)]
pub struct PendingDrop {
    pub paths: Vec<PathBuf>,
    pub at: Instant,
}

impl PendingDrop {
    pub fn is_fresh(&self, now: Instant) -> bool {
        now.duration_since(self.at) <= FRESH_FOR
    }
}

/// One file to hand to the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropFile {
    pub path: PathBuf,
    pub name: String,
    pub mime: &'static str,
    pub bytes: u64,
}

/// Why a drop was refused, in words for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    NoFiles,
    TooMany,
    TooBig(String),
    TooMuch,
}

impl Refusal {
    pub fn message(&self) -> String {
        match self {
            Self::NoFiles => "Only files can be dropped, not folders.".into(),
            Self::TooMany => format!("Drop up to {MAX_FILES} files at a time."),
            Self::TooBig(name) => format!("{name} is larger than {} MB.", MAX_FILE_BYTES / 1024 / 1024),
            Self::TooMuch => format!("Drop up to {} MB at a time.", MAX_TOTAL_BYTES / 1024 / 1024),
        }
    }
}

/// Picks the regular files out of `paths` and checks the limits. `size` gives a
/// path's length if it is a regular file (so tests need no disk).
pub fn select(paths: &[PathBuf], size: impl Fn(&Path) -> Option<u64>) -> Result<Vec<DropFile>, Refusal> {
    let files: Vec<DropFile> = paths
        .iter()
        .filter_map(|path| {
            let bytes = size(path)?;
            let name = path.file_name()?.to_string_lossy().into_owned();
            Some(DropFile { mime: mime_for(&name), path: path.clone(), name, bytes })
        })
        .collect();
    if files.is_empty() {
        return Err(Refusal::NoFiles);
    }
    if files.len() > MAX_FILES {
        return Err(Refusal::TooMany);
    }
    if let Some(big) = files.iter().find(|f| f.bytes > MAX_FILE_BYTES) {
        return Err(Refusal::TooBig(big.name.clone()));
    }
    if files.iter().map(|f| f.bytes).sum::<u64>() > MAX_TOTAL_BYTES {
        return Err(Refusal::TooMuch);
    }
    Ok(files)
}

/// The media type a page will see for a file, from its extension. Sites use it
/// to choose between sending a photo and sending a document.
pub fn mime_for(name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "heic" => "image/heic",
        "svg" => "image/svg+xml",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "ogg" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "pdf" => "application/pdf",
        "txt" => "text/plain",
        "csv" => "text/csv",
        "json" => "application/json",
        "zip" => "application/zip",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1024 * 1024;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn keeps_files_and_drops_folders() {
        let got =
            select(&paths(&["/d/report.PDF", "/d/photos"]), |p| (p.extension().is_some()).then_some(10))
                .unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].name, "report.PDF");
        assert_eq!(got[0].mime, "application/pdf");
        assert_eq!(select(&paths(&["/d/photos"]), |_| None), Err(Refusal::NoFiles));
    }

    #[test]
    fn enforces_the_limits() {
        let many: Vec<String> = (0..=MAX_FILES).map(|i| format!("/d/{i}.txt")).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        assert_eq!(select(&paths(&many), |_| Some(1)), Err(Refusal::TooMany));
        assert_eq!(
            select(&paths(&["/d/a.mp4"]), |_| Some(MAX_FILE_BYTES + 1)),
            Err(Refusal::TooBig("a.mp4".into()))
        );
        assert_eq!(
            select(&paths(&["/d/a.mp4", "/d/b.mp4", "/d/c.mp4"]), |_| Some(90 * MB)),
            Err(Refusal::TooMuch)
        );
        assert!(select(&paths(&["/d/a.mp4", "/d/b.mp4"]), |_| Some(90 * MB)).is_ok());
    }

    #[test]
    fn guesses_types() {
        assert_eq!(mime_for("IMG_001.JPG"), "image/jpeg");
        assert_eq!(mime_for("notes.pka"), "application/octet-stream");
        assert_eq!(mime_for("noext"), "application/octet-stream");
    }

    #[test]
    fn drops_go_stale() {
        let then = Instant::now();
        let drop = PendingDrop { paths: vec![], at: then };
        assert!(drop.is_fresh(then + Duration::from_secs(3)));
        assert!(!drop.is_fresh(then + FRESH_FOR + Duration::from_secs(1)));
    }
}
