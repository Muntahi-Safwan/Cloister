//! Saved replies: short triggers such as `;bank` that expand to longer text in
//! any service.
//!
//! The text is kept in `replies.json`, apart from the settings. Service pages
//! only ever learn the trigger words; a page asks for one reply's text at the
//! moment the person types its trigger.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};
use crate::persistence::{load_json, save_json};

/// What is typed before a trigger word.
pub const PREFIX: char = ';';
/// Most saved replies kept.
pub const MAX_REPLIES: usize = 50;
/// Longest trigger word, without the prefix.
pub const MAX_TRIGGER: usize = 24;
/// Longest reply text, in characters.
pub const MAX_TEXT: usize = 2000;

/// One saved reply.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedReply {
    /// The word typed after `;`, lower case (`bank` for `;bank`).
    pub trigger: String,
    pub text: String,
}

/// Cleans and checks a whole list before it is saved.
pub fn validate(list: Vec<SavedReply>) -> AppResult<Vec<SavedReply>> {
    if list.len() > MAX_REPLIES {
        return Err(AppError::InvalidInput(format!("Keep up to {MAX_REPLIES} saved replies.")));
    }
    let mut out: Vec<SavedReply> = Vec::with_capacity(list.len());
    for reply in list {
        let trigger = reply.trigger.trim().trim_start_matches(PREFIX).to_lowercase();
        let text = reply.text.trim_end().to_string();
        if trigger.is_empty() && text.trim().is_empty() {
            continue; // an empty row the person never filled in
        }
        if trigger.is_empty() || trigger.chars().count() > MAX_TRIGGER {
            return Err(AppError::InvalidInput(format!(
                "A shortcut needs 1 to {MAX_TRIGGER} letters or numbers after the ;"
            )));
        }
        if !trigger.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            return Err(AppError::InvalidInput(format!(
                ";{trigger} can only use letters, numbers, - and _."
            )));
        }
        if text.trim().is_empty() {
            return Err(AppError::InvalidInput(format!(";{trigger} has no text yet.")));
        }
        if text.chars().count() > MAX_TEXT {
            return Err(AppError::InvalidInput(format!(";{trigger} is longer than {MAX_TEXT} characters.")));
        }
        if out.iter().any(|r| r.trigger == trigger) {
            return Err(AppError::InvalidInput(format!(";{trigger} is used twice.")));
        }
        out.push(SavedReply { trigger, text });
    }
    Ok(out)
}

/// The saved replies plus the file they live in.
#[derive(Debug)]
pub struct SavedReplyStore {
    path: PathBuf,
    replies: Vec<SavedReply>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct RepliesFile {
    replies: Vec<SavedReply>,
}

impl SavedReplyStore {
    pub fn load(path: PathBuf) -> AppResult<Self> {
        let file = load_json::<RepliesFile>(&path)?;
        // A hand-edited file that no longer validates loads as empty rather than failing startup.
        let replies = validate(file.replies).unwrap_or_default();
        Ok(Self { path, replies })
    }

    pub fn all(&self) -> &[SavedReply] {
        &self.replies
    }

    pub fn triggers(&self) -> Vec<String> {
        self.replies.iter().map(|r| r.trigger.clone()).collect()
    }

    pub fn text_for(&self, trigger: &str) -> Option<&str> {
        let trigger = trigger.trim_start_matches(PREFIX).to_lowercase();
        self.replies.iter().find(|r| r.trigger == trigger).map(|r| r.text.as_str())
    }

    /// Validates and saves a new list, replacing the old one.
    pub fn replace(&mut self, list: Vec<SavedReply>) -> AppResult<&[SavedReply]> {
        let replies = validate(list)?;
        save_json(&self.path, &RepliesFile { replies: replies.clone() })?;
        self.replies = replies;
        Ok(&self.replies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(trigger: &str, text: &str) -> SavedReply {
        SavedReply { trigger: trigger.into(), text: text.into() }
    }

    #[test]
    fn cleans_triggers_and_skips_blank_rows() {
        let got = validate(vec![r(" ;Bank ", "Account 123\n"), r("", "  "), r("intro", "Hi!")]).unwrap();
        assert_eq!(got, vec![r("bank", "Account 123"), r("intro", "Hi!")]);
    }

    #[test]
    fn refuses_bad_rows() {
        assert!(validate(vec![r("a b", "x")]).is_err());
        assert!(validate(vec![r("bank", "  ")]).is_err());
        assert!(validate(vec![r("", "text")]).is_err());
        assert!(validate(vec![r("bank", "x"), r(";BANK", "y")]).is_err());
        assert!(validate(vec![r(&"x".repeat(MAX_TRIGGER + 1), "y")]).is_err());
        assert!(validate(vec![r("long", &"y".repeat(MAX_TEXT + 1))]).is_err());
        assert!(validate((0..=MAX_REPLIES).map(|i| r(&format!("t{i}"), "x")).collect()).is_err());
        // Bangla and other scripts are fine as triggers.
        assert!(validate(vec![r("ঠিকানা", "Dhaka")]).is_ok());
    }

    #[test]
    fn saves_looks_up_and_reloads() {
        let path = std::env::temp_dir().join(format!("cloister-replies-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut store = SavedReplyStore::load(path.clone()).unwrap();
        assert!(store.all().is_empty());
        store.replace(vec![r("bank", "Account 123")]).unwrap();
        assert_eq!(store.text_for(";BANK"), Some("Account 123"));
        assert_eq!(store.text_for("other"), None);
        assert_eq!(SavedReplyStore::load(path.clone()).unwrap().triggers(), vec!["bank".to_string()]);
        let _ = std::fs::remove_file(&path);
    }
}
