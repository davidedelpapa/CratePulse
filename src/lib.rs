use dappr::prelude::*;
use serde_json;

/// How many characters of a description the leaderboard shows.
const PREVIEW_CHARS: usize = 40;

/// Info on each row of the leaderboard
#[derive(Clone)]
struct CrateInfo {
    name: String,
    description: String,
    downloads: f64,
    recent: f64,
    version: String,
}
impl CrateInfo {
    fn from_row(row: &Row) -> Self {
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
}
/// One field of the crate found, kept up to date; the default (an empty
/// text) while there is none.
fn get_field<R, F>(item: &Signal<Option<CrateInfo>>, extractor: F) -> Signal<R>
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
fn same_crate(a: &str, b: &str) -> bool {
    a.trim().to_lowercase().replace('-', "_") == b.trim().to_lowercase().replace('-', "_")
}

/// The crate list as the leaderboard to show
fn leaderboard(crates: &DTable) -> DTable {
    crates
        .with_column("description", |row| row.text("description").map(preview))
        .select(&["name", "description", "downloads", "recent_downloads"])
        .rename("recent_downloads", "last 90 days")
}

/// Sum aggregation for metrics
fn column_total(t: &DTable, column: &str) -> String {
    t.column(column)
        .map(|c| format_compact(c.sum()))
        .unwrap_or_default()
}

/// Json parser for info from crates.io
fn parse_downloads(text: &str) -> Result<DTable, String> {
    let json: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let versions =
        DTable::from_json(&json["version_downloads"].to_string()).map_err(|e| e.to_string())?;
    let extra_download = DTable::from_json(&json["meta"]["extra_downloads"].to_string())
        .map_err(|e| e.to_string())?;
    Ok(versions.append(&extra_download))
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

    let sidebar = dapp.sidebar();

    // Suggestion names
    let suggestions: Signal<Vec<String>> = table.map(|t| {
        t.rows()
            .filter_map(|row| row.text("name").map(String::from))
            .collect()
    });

    let crate_name = sidebar
        .text_input("Crate")
        .placeholder("Select crate by name...")
        .suggest(&suggestions)
        .in_address("crate");
    let picked = crate_name.value();

    let find_crate: Signal<Option<CrateInfo>> = computed!(picked, table => {
        table
            .rows()
            .find(|row| same_crate(row.text("name").unwrap_or_default(), picked.as_str()))
            .map(|row| CrateInfo::from_row(&row))
    });
    // If not found, we will notice it to the user
    let crate_not_found: Signal<bool> = computed!(picked, table, find_crate =>{
        table.n_rows()>0 && !picked.trim().is_empty() && find_crate.is_none()
    });
    dapp.info(live!("Crate {} not found!", picked))
        .visible(crate_not_found);

    let crate_url = live!(
        "https://crates.io/api/v1/crates/{}/downloads",
        get_field(&find_crate, |info| info.name.clone())
    );
    let crate_moreinfo = fetch_text(crate_url);
    let moreinfo_table = crate_moreinfo.map(|state| state.and_then(|res| parse_downloads(res)));

    let card = dapp.card().visible(find_crate.map(|found| found.is_some()));

    // With a little helper from my friends...
    let picked_name = get_field(&find_crate, |info| info.name.clone());
    let picked_version = get_field(&find_crate, |info| info.version.clone());
    card.header(live!("{} ({})", picked_name, picked_version));
    card.text(get_field(&find_crate, |info| info.description.clone()));
    let [card_left, card_right] = card.columns();
    card_left
        .metric(
            "Downloads",
            get_field(&find_crate, |info| format_compact(info.downloads)),
        )
        .centered();
    card_right
        .metric(
            "Last 90 Days",
            get_field(&find_crate, |info| format_compact(info.recent)),
        )
        .centered();
    // Load more info on teh crate straight from crates.io
    card.load_status(&moreinfo_table);
    let moreinfo = card.expander("Raw data");
    moreinfo.table(&moreinfo_table);

    header!("Crates.io");
    // Metrics figures
    let count = table.map(|t| t.n_rows().to_string());
    let total = table.map(|t| column_total(t, "downloads"));
    let last90 = table.map(|t| column_total(t, "recent_downloads"));

    let metric_section = dapp.section().centered();
    let [left, center, right] = metric_section.columns();
    left.metric("Crates", count);
    center.metric("Total downloads", total);
    right.metric("Last 90 days", last90);

    header!("Leaderboard");

    let shown = table.map(leaderboard);
    let board = dapp
        .table(&shown)
        .sort_by("downloads", true)
        .search()
        .format("downloads", Format::Compact)
        .format("last 90 days", Format::Compact);

    board.row_clicked(move |row| {
        crate_name.set(row.text("name").unwrap_or_default());
    });
}
