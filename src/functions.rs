use dappr::prelude::*;
use dappr::web_sys::js_sys::Date;

/// How many characters of a description the leaderboard shows.
const PREVIEW_CHARS: usize = 40;

/// Info on each row of the leaderboard
#[derive(Clone)]
pub struct CrateInfo {
    pub name: String,
    pub description: String,
    pub downloads: f64,
    pub recent: f64,
    pub version: String,
}
impl CrateInfo {
    pub fn from_row(row: &Row) -> Self {
        Self {
            name: row.text("name").unwrap_or_default().to_string(),
            description: row.text("description").unwrap_or_default().to_string(),
            downloads: row.number("downloads").unwrap_or(0.0),
            recent: row.number("recent_downloads").unwrap_or(0.0),
            version: row
                .text("version")
                .map(|v| v.split('+').next().unwrap_or(v).to_string())
                .unwrap_or_default(),
        }
    }

    /// Reads the answer of crates.io about one crate
    pub fn from_json(text: &str) -> Result<Self, String> {
        let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let info = &json["crate"];
        let words = |key: &str| info[key].as_str().unwrap_or_default().to_string();
        let number = |key: &str| info[key].as_f64().unwrap_or_default();
        Ok(CrateInfo {
            name: words("name"),
            description: words("description"),
            downloads: number("downloads"),
            recent: number("recent_downloads"),
            version: info["default_version"]
                .as_str()
                .map(|v| v.split('+').next().unwrap_or(v).to_string())
                .unwrap_or_default(),
        })
    }
}
/// One field of the crate found, kept up to date; the default (an empty
/// text) while there is none.
pub fn get_field<R, F>(item: &Signal<Option<CrateInfo>>, extractor: F) -> Signal<R>
where
    F: Fn(&CrateInfo) -> R + 'static,
    R: Default + Clone + 'static,
{
    item.map(move |found| found.as_ref().map(&extractor).unwrap_or_default())
}

/// Cut text at the preview size
fn preview(text: &str) -> String {
    match text.char_indices().nth(PREVIEW_CHARS) {
        None => text.to_string(),
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()),
    }
}

/// Compare crate-names written in different styles crate_name VS crate-name
pub fn same_crate(a: &str, b: &str) -> bool {
    a.trim().to_lowercase().replace('-', "_") == b.trim().to_lowercase().replace('-', "_")
}

/// The Mondays of the last 11 full weeks, oldest first
fn full_weeks() -> DTable {
    const DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0; // in milliseconds
    let today = Date::new_0();
    let since_monday = (today.get_utc_day() + 6) % 7; // Sunday is 0
    let monday = today.get_time() - f64::from(since_monday) * DAY;

    let mut weeks = DTable::with_columns(&["date"]);
    for back in (1..=11).rev() {
        let week = Date::new(&(monday - f64::from(back) * 7.0 * DAY).into());
        let text = String::from(week.to_iso_string()); // 2026-12-21T18:59:53.000Z
        weeks.push_row([&text[..10]]);
    }
    weeks
}

/// One of the totals crates.io publishes about itself
pub fn site_total(text: &str, key: &str) -> Result<f64, String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    json[key].as_f64().ok_or(format!("crates.io sent no {key}"))
}

/// The crate list as the leaderboard to show
pub fn leaderboard(crates: &DTable) -> DTable {
    crates
        .with_column("description", |row| row.text("description").map(preview))
        .select(&["name", "description", "downloads", "recent_downloads"])
        .rename("recent_downloads", "last 90 days")
}

/// Sum aggregation for metrics
pub fn column_total(t: &DTable, column: &str) -> String {
    t.column(column)
        .map(|c| format_compact(c.sum()))
        .unwrap_or_default()
}

/// Json parser for info from crates.io
pub fn parse_downloads(text: &str) -> Result<DTable, String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let versions =
        DTable::from_json(&json["version_downloads"].to_string()).map_err(|e| e.to_string())?;
    let extra_download = DTable::from_json(&json["meta"]["extra_downloads"].to_string())
        .map_err(|e| e.to_string())?;
    Ok(versions.append(&extra_download))
}

pub fn weekly(downloads: &DTable) -> DTable {
    let sums = downloads
        .dates_to("date", Period::Week)
        .group_by("date")
        .sum("downloads");
    full_weeks()
        .left_join(&sums, "date")
        .fill_missing("downloads", 0)
        .with_window("growth", Window::pct_change("downloads"))
        .select(&["date", "downloads", "growth"])
}

pub fn latest_info(weeks: &Loadable<DTable>, column: &str) -> f64 {
    weeks
        .ready()
        .and_then(|t| t.rows().last())
        .and_then(|row| row.number(column))
        .unwrap_or(0.0)
}

/// Json parser for info from crates.io, for versions
pub fn parse_versions(text: &str) -> Result<DTable, String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let versions = DTable::from_json(&json["versions"].to_string()).map_err(|e| e.to_string())?;
    Ok(versions
        .select(&["num", "created_at", "downloads", "rust_version"])
        .dates_to("created_at", Period::Day)
        .rename("num", "Version")
        .rename("created_at", "Published")
        .rename("rust_version", "Rust Version")
        .rename("downloads", "Downloads"))
}

/// Follows `source`, but only when its value really changes.
pub fn only_changes(source: &Signal<String>) -> Signal<String> {
    let output = Signal::new(source.get());
    let target = output.downgrade();
    output.keep(source.subscribe(move |new| {
        if let Some(output) = target.upgrade()
            && output.get() != *new
        {
            output.set(new.clone());
        }
    }));
    output
}

/// get a vector with crate names and the position in that vector,
/// and returns a loded tsble of information on tht crate
pub fn compare_slot(picked: &Signal<Vec<String>>, place: usize) -> Signal<Loadable<DTable>> {
    let name = picked.map(move |names| names.get(place).cloned().unwrap_or_default());
    let name = only_changes(&name);
    let url = name.map(|n| {
        if n.is_empty() {
            String::new()
        } else {
            format!("https://crates.io/api/v1/crates/{}/downloads", n)
        }
    });
    let raw_data = fetch_text(url);
    let raw_table = raw_data.map(|state| state.and_then(|res| parse_downloads(res)));
    raw_table.map(move |state| {
        state.map(|downloads| weekly(downloads).with_column("crate", |_| name.get()))
    })
}

/// The Markdown of a pill that links to the crate's page on Crate Pulse
pub fn pill(name: &str) -> String {
    let site = "https://davidedelpapa.github.io/CratePulse/";
    format!("[![Crate Pulse]({site}pill.svg)]({site}?crate={name})")
}

/// Puts `text` in the clipboard
pub fn copy(text: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.navigator().clipboard().write_text(text);
    }
}

/// Follows `source`, but `ms` milliseconds late
pub fn delayed(source: &Signal<String>, ms: u32) -> Signal<String> {
    let output = Signal::new(source.get());
    let target = output.downgrade();
    output.keep(source.subscribe(move |new| {
        if let Some(output) = target.upgrade() {
            output.set_after_delay(new.clone(), ms);
        }
    }));
    output
}

/// Whether `name` could be a crate's name
pub fn is_crate_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
