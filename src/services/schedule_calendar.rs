//! Date arithmetic of the weekly poll reset.

use std::time::Duration;

use chrono::{DateTime, Datelike, Days, NaiveDate, Timelike, Utc};

/// The poll of a given weekday is reset this many days before it.
pub const SCHEDULE_LEAD_DAYS: u64 = 6;

const SECONDS_PER_DAY: u32 = 24 * 60 * 60;
const CHECK_SECOND_OF_DAY: u32 = 12 * 60 * 60;

const FRENCH_DAY_NAMES: [&str; 7] = [
    "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
];

/// French name of a weekday (0 = Monday), `None` above 6.
pub fn french_day_name(day: u8) -> Option<&'static str> {
    FRENCH_DAY_NAMES.get(usize::from(day)).copied()
}

/// Weekday (0 = Monday) whose polls are reset on `today`.
pub fn planning_day(today: NaiveDate) -> u8 {
    let target = today
        .checked_add_days(Days::new(SCHEDULE_LEAD_DAYS))
        .unwrap_or(today);
    // num_days_from_monday is in 0..=6.
    target.weekday().num_days_from_monday() as u8
}

/// Unix time before which a previous reset no longer blocks a new one.
pub fn reset_cutoff(now: i64) -> i64 {
    now - i64::from(SECONDS_PER_DAY) * SCHEDULE_LEAD_DAYS as i64
}

/// Time left until the next daily check, at 12:00 UTC.
pub fn until_next_check(now: DateTime<Utc>) -> Duration {
    let second = now.num_seconds_from_midnight();
    let wait = if second < CHECK_SECOND_OF_DAY {
        CHECK_SECOND_OF_DAY - second
    } else {
        SECONDS_PER_DAY - second + CHECK_SECOND_OF_DAY
    };
    Duration::from_secs(u64::from(wait))
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;

    #[test]
    fn planning_day_is_six_days_ahead() {
        // 2026-11-11 is a Wednesday; six days later is a Tuesday.
        let today = NaiveDate::from_ymd_opt(2026, 11, 11).unwrap();
        assert_eq!(planning_day(today), 1);
    }

    #[test]
    fn day_names_are_french() {
        assert_eq!(french_day_name(0), Some("lundi"));
        assert_eq!(french_day_name(6), Some("dimanche"));
        assert_eq!(french_day_name(7), None);
    }

    #[test]
    fn next_check_is_today_or_tomorrow_noon() {
        let morning = Utc.with_ymd_and_hms(2026, 11, 11, 10, 0, 0).unwrap();
        assert_eq!(until_next_check(morning), Duration::from_secs(2 * 3600));
        let evening = Utc.with_ymd_and_hms(2026, 11, 11, 18, 0, 0).unwrap();
        assert_eq!(until_next_check(evening), Duration::from_secs(18 * 3600));
    }
}
