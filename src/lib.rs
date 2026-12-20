use dappr::prelude::*;

// How many characters of a description the leaderboard shows.
const PREVIEW_CHARS: usize = 40;

// Cut text at the preview size
fn preview(text: &str) -> String {
    match text.char_indices().nth(PREVIEW_CHARS) {
        None => text.to_string(),
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()),
    }
}

// The crate list as the leaderboard to shows
fn leaderboard(crates: &DTable) -> DTable {
    crates
        .with_column("description", |row| row.text("description").map(preview))
        .select(&["name", "description", "downloads", "recent_downloads"])
        .rename("recent_downloads", "last 90 days")
}

#[dappr::main]
fn app(dapp: &Dapp) {
    dapp.page_width(PageWidth::Full);

    dapp.title("Crate Pulse").centered();
    dapp.subtitle("The Rust ecosystem, live.").centered();

    let crates = fetch_table("data/top_crates.csv");
    dapp.load_status(&crates);

    // Get the table when it arrives, or empty
    let table: Signal<DTable> = crates.map(|state| state.ready_or_default());

    // Metrics figures
    let count = table.map(|t| t.n_rows().to_string());
    let total = table.map(|t| {
        t.column("downloads")
            .map(|downloads| format_compact(downloads.sum()))
            .unwrap_or_default()
    });
    let last90 = table.map(|t| {
        t.column("recent_downloads")
            .map(|recent_downloads| format_compact(recent_downloads.sum()))
            .unwrap_or_default()
    });

    let metric_section = dapp.section().centered();
    let [left, center, right] = metric_section.columns();
    left.metric("Crates", count);
    center.metric("Total downloads", total);
    right.metric("Last 90 days", last90);

    let shown = table.map(leaderboard);
    dapp.table(&shown)
        .sort_by("downloads", true)
        .search()
        .format("downloads", Format::Compact)
        .format("last 90 days", Format::Compact)
        .link("name", |row| {
            Some(format!("https://crates.io/crates/{}", row.text("name")?))
        });
}
