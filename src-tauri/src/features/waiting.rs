//! "Waiting on me": people who messaged you that you have not looked at yet.
//!
//! Every message that would notify you adds (or bumps) one item per person per
//! service. Opening that service clears its items, since you have now seen
//! them. An item can be marked done, or snoozed until a time, when it comes
//! back and reminds you.
//!
//! Only who, which service and when are kept, in `waiting.json`; never the
//! message text.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::AppResult;
use crate::persistence::{load_json, save_json};
use crate::services::ServiceId;

/// Most items kept; the oldest go first.
pub const MAX_ITEMS: usize = 100;

/// One person (or chat) waiting for a reply in one service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaitingItem {
    pub id: u64,
    pub service_id: ServiceId,
    /// The notification's title (the sender or chat), or `None` when the
    /// service hides previews.
    pub sender: Option<String>,
    /// Messages since the item appeared.
    pub count: u32,
    pub first_ms: u64,
    pub last_ms: u64,
    /// Hidden until this time, then it comes back with a reminder.
    pub snoozed_until: Option<u64>,
}

/// The whole list, newest activity first.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WaitingList {
    items: Vec<WaitingItem>,
    next_id: u64,
}

impl WaitingList {
    /// A message arrived. A new message also wakes a snoozed item: it needs you now.
    pub fn add(&mut self, service_id: &str, sender: Option<&str>, now_ms: u64) {
        let sender = sender.map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
        if let Some(pos) = self.items.iter().position(|i| i.service_id == service_id && i.sender == sender) {
            let mut item = self.items.remove(pos);
            item.count = item.count.saturating_add(1);
            item.last_ms = now_ms;
            item.snoozed_until = None;
            self.items.insert(0, item);
            return;
        }
        self.next_id += 1;
        self.items.insert(
            0,
            WaitingItem {
                id: self.next_id,
                service_id: service_id.to_owned(),
                sender,
                count: 1,
                first_ms: now_ms,
                last_ms: now_ms,
                snoozed_until: None,
            },
        );
        self.items.truncate(MAX_ITEMS);
    }

    /// The person opened `service_id`: everything in it that arrived by now is seen.
    /// Snoozed items stay until their time. Returns whether anything changed.
    pub fn seen(&mut self, service_id: &str, now_ms: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.service_id != service_id || i.snoozed_until.is_some() || i.last_ms > now_ms);
        self.items.len() != before
    }

    pub fn done(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.id != id);
        self.items.len() != before
    }

    pub fn snooze(&mut self, id: u64, until_ms: u64) -> bool {
        match self.items.iter_mut().find(|i| i.id == id) {
            Some(item) => {
                item.snoozed_until = Some(until_ms);
                true
            }
            None => false,
        }
    }

    /// Snoozed items whose time has come: they are woken (as if just arrived,
    /// so opening the service clears them) and returned for a reminder.
    pub fn wake_due(&mut self, now_ms: u64) -> Vec<WaitingItem> {
        let mut woken = Vec::new();
        for item in &mut self.items {
            if item.snoozed_until.is_some_and(|t| t <= now_ms) {
                item.snoozed_until = None;
                item.last_ms = now_ms;
                woken.push(item.clone());
            }
        }
        if !woken.is_empty() {
            self.items.sort_by_key(|i| std::cmp::Reverse(i.last_ms));
        }
        woken
    }

    pub fn forget_service(&mut self, service_id: &str) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.service_id != service_id);
        self.items.len() != before
    }

    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// Items to show: waiting ones first (newest first), then snoozed ones by wake time.
    pub fn items(&self) -> Vec<WaitingItem> {
        let mut waiting: Vec<WaitingItem> =
            self.items.iter().filter(|i| i.snoozed_until.is_none()).cloned().collect();
        let mut snoozed: Vec<WaitingItem> =
            self.items.iter().filter(|i| i.snoozed_until.is_some()).cloned().collect();
        waiting.sort_by_key(|i| std::cmp::Reverse(i.last_ms));
        snoozed.sort_by_key(|i| i.snoozed_until);
        waiting.extend(snoozed);
        waiting
    }
}

/// The list plus the file it is saved in. Saving failures are logged, not
/// fatal: the list is a convenience.
#[derive(Debug)]
pub struct WaitingStore {
    path: PathBuf,
    pub list: WaitingList,
}

impl WaitingStore {
    pub fn load(path: PathBuf) -> AppResult<Self> {
        // A damaged file starts an empty list rather than stopping Cloister.
        let list = load_json::<WaitingList>(&path).unwrap_or_default();
        Ok(Self { path, list })
    }

    pub fn save(&self) {
        if let Err(err) = save_json(&self.path, &self.list) {
            log::warn!("could not save the waiting list: {err}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_by_person_and_service() {
        let mut l = WaitingList::default();
        l.add("wa", Some("Nadia"), 1);
        l.add("wa", Some("Nadia "), 2);
        l.add("wa", Some("Arif"), 3);
        l.add("gmail", Some("Nadia"), 4);
        let items = l.items();
        assert_eq!(items.len(), 3);
        let nadia =
            items.iter().find(|i| i.service_id == "wa" && i.sender.as_deref() == Some("Nadia")).unwrap();
        assert_eq!((nadia.count, nadia.first_ms, nadia.last_ms), (2, 1, 2));
        assert_eq!(items[0].service_id, "gmail"); // newest first
    }

    #[test]
    fn opening_a_service_clears_what_arrived_before() {
        let mut l = WaitingList::default();
        l.add("wa", Some("Nadia"), 10);
        l.add("wa", None, 11);
        l.add("gmail", Some("Bank"), 12);
        assert!(l.seen("wa", 20));
        assert_eq!(l.items().len(), 1);
        assert!(!l.seen("wa", 30)); // nothing left there
                                    // Something that arrives after the moment of opening stays.
        l.add("gmail", Some("Bank"), 40);
        assert!(!l.seen("gmail", 39));
    }

    #[test]
    fn snoozed_items_survive_opening_and_wake_later() {
        let mut l = WaitingList::default();
        l.add("wa", Some("Nadia"), 10);
        let id = l.items()[0].id;
        assert!(l.snooze(id, 100));
        assert!(!l.seen("wa", 50));
        assert!(l.wake_due(99).is_empty());
        let woken = l.wake_due(100);
        assert_eq!(woken.len(), 1);
        assert_eq!(woken[0].last_ms, 100);
        assert!(l.items()[0].snoozed_until.is_none());
        assert!(l.seen("wa", 101)); // now opening clears it
    }

    #[test]
    fn a_new_message_wakes_a_snoozed_item() {
        let mut l = WaitingList::default();
        l.add("wa", Some("Nadia"), 10);
        let id = l.items()[0].id;
        l.snooze(id, 1000);
        l.add("wa", Some("Nadia"), 20);
        assert!(l.items()[0].snoozed_until.is_none());
        assert_eq!(l.items()[0].count, 2);
    }

    #[test]
    fn orders_snoozed_last_and_caps_length() {
        let mut l = WaitingList::default();
        for i in 0..(MAX_ITEMS as u64 + 5) {
            l.add("wa", Some(&format!("p{i}")), i);
        }
        assert_eq!(l.items().len(), MAX_ITEMS);
        let newest = l.items()[0].id;
        l.snooze(newest, 5000);
        assert_eq!(l.items().last().unwrap().id, newest);
        assert!(l.done(newest));
        assert!(l.forget_service("wa"));
        assert!(l.items().is_empty());
    }

    #[test]
    fn saves_and_reloads_without_message_text() {
        let path = std::env::temp_dir().join(format!("cloister-waiting-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut store = WaitingStore::load(path.clone()).unwrap();
        store.list.add("wa", Some("Nadia"), 10);
        store.save();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("Nadia") && !text.contains("body") && !text.contains("title"));
        assert_eq!(WaitingStore::load(path.clone()).unwrap().list.items().len(), 1);
        let _ = std::fs::remove_file(&path);
    }
}
