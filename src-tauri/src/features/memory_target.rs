//! When a hidden page is asked to give memory back.
//!
//! WebView2's low memory target lets Windows move a page's memory to disk. That
//! saves RAM, but bringing a large page such as Discord back on screen then
//! means reading all of it back first, which can freeze it for seconds. So a
//! page is only lowered once it has been out of sight for a while, and it is
//! restored before it is shown again.

use std::time::Duration;

/// How long a page must be hidden before its memory target is lowered.
pub const LOW_AFTER: Duration = Duration::from_secs(10 * 60);

/// Whether a hidden page should have its memory target lowered now.
/// `hidden_for` is `None` for a page never seen on screen (loaded in the background).
pub fn should_lower(
    setting_on: bool,
    is_active: bool,
    suspended_instead: bool,
    hidden_for: Option<Duration>,
) -> bool {
    setting_on && !is_active && !suspended_instead && hidden_for.is_none_or(|hidden| hidden >= LOW_AFTER)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Duration = Duration::from_secs(60);

    #[test]
    fn waits_before_lowering_a_hidden_page() {
        assert!(!should_lower(true, false, false, Some(MIN)));
        assert!(!should_lower(true, false, false, Some(9 * MIN)));
        assert!(should_lower(true, false, false, Some(10 * MIN)));
        assert!(should_lower(true, false, false, None));
    }

    #[test]
    fn never_lowers_the_active_page_a_paused_one_or_with_the_setting_off() {
        assert!(!should_lower(true, true, false, Some(60 * MIN)));
        assert!(!should_lower(true, false, true, Some(60 * MIN)));
        assert!(!should_lower(false, false, false, Some(60 * MIN)));
    }
}
