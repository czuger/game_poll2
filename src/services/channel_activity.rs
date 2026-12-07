use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// Lines a channel must exceed before its poll is reposted.
pub const MAX_LINES: i64 = 15;

/// Silence required before reposting, in seconds.
pub const QUIET_PERIOD_SECONDS: i64 = 30 * 60;

/// Counter value parking channels without a poll for a long while.
const NO_POLL_PENALTY: i64 = -100;

#[derive(Debug, Clone, Copy)]
struct ChannelActivity {
    lines_count: i64,
    last_message_at: i64,
}

/// In-memory count of lines written per channel since the poll was last shown.
#[derive(Debug, Default)]
pub struct ChannelActivityTracker {
    channels: Mutex<HashMap<u64, ChannelActivity>>,
}

impl ChannelActivityTracker {
    /// Creates an empty tracker.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the lines of a message posted at `now`; returns the channel's new line count.
    pub fn record_message(&self, channel_id: u64, content: &str, now: i64) -> i64 {
        let newlines = i64::try_from(content.matches('\n').count()).unwrap_or(i64::MAX);
        let lines = newlines.saturating_add(1);
        let mut channels = self.lock();
        let activity = channels.entry(channel_id).or_insert(ChannelActivity {
            lines_count: 0,
            last_message_at: now,
        });
        activity.lines_count = activity.lines_count.saturating_add(lines);
        activity.last_message_at = now;
        activity.lines_count
    }

    /// Channels with more than 15 lines and quiet for 30 minutes.
    pub fn channels_to_refresh(&self, now: i64) -> Vec<u64> {
        self.lock()
            .iter()
            .filter(|(_, activity)| {
                activity.lines_count > MAX_LINES
                    && activity.last_message_at < now - QUIET_PERIOD_SECONDS
            })
            .map(|(channel_id, _)| *channel_id)
            .collect()
    }

    /// Restarts the count after the poll was reposted.
    pub fn mark_refreshed(&self, channel_id: u64) {
        self.set_lines(channel_id, 0);
    }

    /// Delays the next check of a channel that has no poll.
    pub fn mark_without_poll(&self, channel_id: u64) {
        self.set_lines(channel_id, NO_POLL_PENALTY);
    }

    fn set_lines(&self, channel_id: u64, lines_count: i64) {
        if let Some(activity) = self.lock().get_mut(&channel_id) {
            activity.lines_count = lines_count;
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<u64, ChannelActivity>> {
        // Counters stay meaningful even if a holder panicked.
        self.channels.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn busy_then_quiet_channels_are_refreshed() {
        let tracker = ChannelActivityTracker::new();
        tracker.record_message(1, &"line\n".repeat(16), 0);
        tracker.record_message(2, "short", 0);
        assert!(tracker.channels_to_refresh(QUIET_PERIOD_SECONDS).is_empty());
        assert_eq!(
            tracker.channels_to_refresh(QUIET_PERIOD_SECONDS + 1),
            vec![1]
        );

        tracker.mark_refreshed(1);
        assert!(tracker
            .channels_to_refresh(QUIET_PERIOD_SECONDS + 1)
            .is_empty());
    }

    #[test]
    fn channels_without_poll_are_parked() {
        let tracker = ChannelActivityTracker::new();
        tracker.record_message(1, &"x\n".repeat(20), 0);
        tracker.mark_without_poll(1);
        assert_eq!(tracker.record_message(1, &"x\n".repeat(20), 0), -79);
    }
}
