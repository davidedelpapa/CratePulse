//! From downloads per day to downloads per week.

use dappr::prelude::*;
use dappr::web_sys::js_sys::Date;

/// The last 11 full weeks: the Monday each starts on, its downloads, and its
/// growth over the week before.
pub fn weekly(downloads: &DTable) -> DTable {
    // From 83 days ago to 7 days ago there are always 11 Mondays, and the
    // week each one starts is over. crates.io sends 90 days, enough for them.
    let (first, last) = (days_ago(83), days_ago(7));
    downloads
        // Move each day to its Monday, then add up what shares a Monday.
        .dates_to("date", Period::Week)
        .group_by("date")
        .sum("downloads")
        // crates.io leaves out days without downloads. A week without any
        // must be a 0, not a gap.
        .fill_dates_between("date", Period::Week, first.as_str(), last.as_str())
        .fill_missing("downloads", 0)
        // Drop the unfinished weeks at both ends: they would look like a crash.
        .filter(|row| {
            row.text("date")
                .is_some_and(|date| date >= first.as_str() && date <= last.as_str())
        })
        .with_window("growth", Window::pct_change("downloads"))
        .select(&["date", "downloads", "growth"])
}

/// A number from the last week, or 0 until the weeks arrive.
pub fn latest(weeks: &Loadable<DTable>, column: &str) -> f64 {
    weeks
        .ready()
        .and_then(|t| t.rows().last())
        .and_then(|row| row.number(column))
        .unwrap_or(0.0)
}

/// The date this many days ago, such as 2026-12-21
fn days_ago(days: u32) -> String {
    const DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0; // in milliseconds
    let then = Date::new(&(Date::now() - f64::from(days) * DAY).into());
    String::from(then.to_iso_string())[..10].to_string()
}
