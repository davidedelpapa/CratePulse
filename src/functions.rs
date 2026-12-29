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
}

/// Json parser for info from crates.io
pub fn parse_downloads(text: &str) -> Result<DTable, String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let versions =
        DTable::from_json(&json["version_downloads"].to_string()).map_err(|e| e.to_string())?;
    let extra_download = DTable::from_json(&json["meta"]["extra_downloads"].to_string())
        .map_err(|e| e.to_string())?;
    Ok(DTable::with_columns(&["date", "downloads"])
        .append(&versions)
        .append(&extra_download))
}

/// The date this many days ago, such as 2026-12-21
fn days_ago(days: u32) -> String {
    const DAY: f64 = 24.0 * 60.0 * 60.0 * 1000.0; // in milliseconds
    let then = Date::new(&(Date::now() - f64::from(days) * DAY).into());
    String::from(then.to_iso_string())[..10].to_string()
}

/// The weekly table
pub fn weekly(downloads: &DTable) -> DTable {
    let (first, last) = (days_ago(83), days_ago(7));
    downloads
        .dates_to("date", Period::Week)
        .group_by("date")
        .sum("downloads")
        .fill_dates_between("date", Period::Week, first.as_str(), last.as_str())
        .fill_missing("downloads", 0)
        .filter(|row| {
            row.text("date")
                .is_some_and(|date| date >= first.as_str() && date <= last.as_str())
        })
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
        .dates_to("created_at", Period::Day))
}

/// Format the downlods URL
pub fn downloads_url(name: &str) -> String {
    format!("https://crates.io/api/v1/crates/{name}/downloads")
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
