use dappr::prelude::*;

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
    fn get_field<CrateInfo, R, F>(item: Signal<Option<CrateInfo>>, extractor: F) -> R
    where
        F: FnOnce(&CrateInfo) -> R,
        R: Default,
    {
        item.map(|found| extractor(&found)).unwrap_or_default()
    }
}

type OptSignalCrateInfo = Signal<Option<CrateInfo>>;
/// generic field estraxxtor over type Signal<Option<CrateInfo>>

/// Cut text at the preview size
fn preview(text: &str) -> String {
    match text.char_indices().nth(PREVIEW_CHARS) {
        None => text.to_string(),
        Some((cut, _)) => format!("{}…", text[..cut].trim_end()),
    }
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
            .find(|row| row.text("name") == Some(picked.as_str()))
            .map(|row| CrateInfo::from_row(&row))
    });
    let card = dapp.card().visible(find_crate.map(|found| found.is_some()));
    card.header(find_crate.map(|found| match found {
        Some(info) => info.name.clone(),
        None => String::new(),
    }));
    card.text(find_crate.map(|found| match found {
        Some(info) => info.description.clone(),
        None => String::new(),
    }));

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
    dapp.table(&shown)
        .sort_by("downloads", true)
        .search()
        .format("downloads", Format::Compact)
        .format("last 90 days", Format::Compact)
        .link("name", |row| {
            Some(format!("https://crates.io/crates/{}", row.text("name")?))
        });
}
