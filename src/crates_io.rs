//! Everything that knows how crates.io writes its addresses and its answers.
//! When crates.io changes, this is the only file to change.

use dappr::prelude::*;
use serde_json::Value;

pub const SUMMARY_URL: &str = "https://crates.io/api/v1/summary";

/// The page of a crate on crates.io, for people.
pub fn page_url(name: &str) -> String {
    format!("https://crates.io/crates/{name}")
}

/// One crate, for those outside the top 1,000.
pub fn lookup_url(name: &str) -> String {
    format!("https://crates.io/api/v1/crates/{name}?include=downloads")
}

/// A crate's downloads per day, for the last 90 days.
pub fn downloads_url(name: &str) -> String {
    format!("https://crates.io/api/v1/crates/{name}/downloads")
}

/// Every version of a crate.
pub fn versions_url(name: &str) -> String {
    format!("https://crates.io/api/v1/crates/{name}/versions")
}

/// What the card says about a crate.
#[derive(Clone, PartialEq)]
pub struct CrateInfo {
    pub name: String,
    pub description: String,
    pub downloads: f64,
    pub recent: f64,
    pub version: String,
}
impl CrateInfo {
    /// Reads a row of the top 1,000.
    pub fn from_row(row: &Row) -> Self {
        Self {
            name: row.text("name").unwrap_or_default().to_string(),
            description: row.text("description").unwrap_or_default().to_string(),
            downloads: row.number("downloads").unwrap_or(0.0),
            recent: row.number("recent_downloads").unwrap_or(0.0),
            version: short_version(row.text("version")),
        }
    }

    /// Reads the answer to [`lookup_url`].
    pub fn from_json(text: &str) -> Result<Self, String> {
        let json = read_json(text)?;
        let info = &json["crate"];
        let words = |key: &str| info[key].as_str().unwrap_or_default().to_string();
        let number = |key: &str| info[key].as_f64().unwrap_or_default();
        Ok(CrateInfo {
            name: words("name"),
            description: words("description"),
            downloads: number("downloads"),
            recent: number("recent_downloads"),
            version: short_version(info["default_version"].as_str()),
        })
    }
}

/// One of the totals crates.io publishes about itself.
pub fn site_total(text: &str, key: &str) -> Result<f64, String> {
    read_json(text)?[key]
        .as_f64()
        .ok_or(format!("crates.io sent no {key}"))
}

/// Reads the answer to [`downloads_url`]: a row per day and version.
pub fn parse_downloads(text: &str) -> Result<DTable, DataError> {
    // crates.io counts the most downloaded versions one by one, and all the
    // others together, in a second list. The total needs both.
    let versions = DTable::from_json_at(text, "/version_downloads")?;
    let others = DTable::from_json_at(text, "/meta/extra_downloads")?;
    // Naming the columns keeps them there when both lists are empty.
    Ok(DTable::with_columns(&["date", "downloads"])
        .append(&versions)
        .append(&others))
}

/// Reads the answer to [`versions_url`]: a row per version.
pub fn parse_versions(text: &str) -> Result<DTable, DataError> {
    Ok(DTable::from_json_at(text, "/versions")?
        .select(&["num", "created_at", "downloads", "rust_version"])
        .dates_to("created_at", Period::Day))
}

/// Whether two names mean the same crate: to crates.io, `-` and `_` are equal.
pub fn same_crate(a: &str, b: &str) -> bool {
    let plain = |name: &str| name.trim().to_lowercase().replace('-', "_");
    plain(a) == plain(b)
}

/// Whether `name` could be a crate's name
pub fn is_crate_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn read_json(text: &str) -> Result<Value, String> {
    serde_json::from_str(text).map_err(|e| e.to_string())
}

/// `1.2.3+build.5` as `1.2.3`.
fn short_version(version: Option<&str>) -> String {
    let version = version.unwrap_or_default();
    version.split('+').next().unwrap_or(version).to_string()
}
