//! The totals of crates.io, and the table of its top 1,000 crates.

use crate::crates_io::{SUMMARY_URL, site_total};
use crate::sidebar::Choice;
use dappr::prelude::*;

/// How many characters of a description the table shows.
const PREVIEW_CHARS: usize = 40;

pub fn totals(dapp: &Dapp, table: &Signal<DTable>) {
    dapp.header("crates.io today");
    let summary = fetch_text(SUMMARY_URL);
    let crates = summary.map(|s| s.and_then(|text| site_total(text, "num_crates")));
    let downloads = summary.map(|s| s.and_then(|text| site_total(text, "num_downloads")));
    let share = computed!(table, downloads => {
        let top = table.column("downloads").map(|c| c.sum()).unwrap_or_default();
        downloads
            .ready()
            .map(|all| format!("{:.0}%", top / all * 100.0))
            .unwrap_or_default()
    });

    let totals = dapp.section().centered();
    totals.load_status(&crates);
    let [left, center, right] = totals.columns();
    left.metric(
        "Crates",
        crates.map(|n| format_compact(n.ready_or_default())),
    );
    center.metric(
        "Total downloads",
        downloads.map(|n| format_compact(n.ready_or_default())),
    );
    right.metric("Share of the top 1,000", share);
}

pub fn show(dapp: &Dapp, table: &Signal<DTable>, choice: Choice) {
    dapp.header("Top 1,000 crates");
    dapp.caption("By downloads, all time");
    let shown = table.map(|t| {
        t.with_column("description", |row| row.text("description").map(preview))
            .select(&["name", "description", "downloads", "recent_downloads"])
    });
    let board = dapp
        .table(&shown)
        .sort_by("downloads", true)
        .search()
        .page_size(50)
        .label("recent_downloads", "Last 90 days")
        .format("downloads", Format::Compact)
        .format("recent_downloads", Format::Compact);

    // A click on a row does what typing its name in the sidebar would.
    board.row_clicked(move |row| {
        let name = row.text("name").unwrap_or_default().to_string();
        if choice.comparing.get() {
            let mut names = choice.several.get();
            if !names.contains(&name) {
                names.push(name);
                choice.several.set(names);
            }
        } else {
            choice.one.set(name);
        }
    });
}

/// Cut text at the preview size
fn preview(text: &str) -> String {
    match text.char_indices().nth(PREVIEW_CHARS) {
        None => text.to_string(),
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()),
    }
}
