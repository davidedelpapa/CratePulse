use dappr::{prelude::*, web_sys::js_sys::Intl::UseGrouping::False};
mod functions;
use functions::{
    CrateInfo, column_total, compare_slot, get_field, latest_info, leaderboard, open_link,
    parse_downloads, parse_versions, same_crate, weekly,
};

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

    let comparison_switch = sidebar.switch("Compare multiple crates", false);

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
        .in_address("crate")
        .visible(comparison_switch.value().map(|val| val == &false));
    let picked = crate_name.value();

    let compared = sidebar
        .multiselect("Compare (up to 4)", &suggestions)
        .visible(comparison_switch.value())
        .placeholder("Add a crate...")
        .in_address("compare")
        .value();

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

    let crate_url = get_field(&find_crate, |info| {
        format!("https://crates.io/api/v1/crates/{}/downloads", info.name)
    });
    let versions_url = get_field(&find_crate, |info| {
        format!("https://crates.io/api/v1/crates/{}/versions", info.name)
    });
    let crate_moreinfo = fetch_text(crate_url);
    let moreinfo_table = crate_moreinfo.map(|state| state.and_then(|res| parse_downloads(res)));
    let weeks = moreinfo_table.map(|state| state.map(weekly));

    // ------------------------------ Card ------------------------------
    let card = dapp.card().visible(find_crate.map(|found| found.is_some()));

    // With a little helper from my friends...
    let picked_name = get_field(&find_crate, |info| info.name.clone());
    let picked_version = get_field(&find_crate, |info| info.version.clone());
    card.header(live!("{} ({})", picked_name, picked_version));
    card.text(get_field(&find_crate, |info| info.description.clone()));

    let [overview, downloads, versions] =
        card.tabs_in_address("tab", ["Overview", "Downloads", "Versions"]);

    let [overview_left, overview_center, overview_right] = overview.columns();
    overview_left
        .metric(
            "Downloads",
            get_field(&find_crate, |info| format_compact(info.downloads)),
        )
        .centered();
    overview_center
        .metric(
            "Last 90 Days",
            get_field(&find_crate, |info| format_compact(info.recent)),
        )
        .centered();
    overview_right
        .metric(
            "Last full week",
            weeks.map(|w| format_compact(latest_info(w, "downloads"))),
        )
        .delta(
            weeks.map(|w| latest_info(w, "growth") * 100.0),
            "% vs the week before",
        )
        .centered()
        .visible(weeks.map(|w| w.ready().is_some()));

    // Growth area-chart
    let growth_chart = downloads
        .area_chart(&weeks, "date", "downloads")
        .title("Downloads per week")
        .height(260)
        .visible(weeks.map(|w| w.ready().is_some()));
    growth_chart.add_class("no-chart-data");
    // Load more info on teh crate straight from crates.io
    downloads.load_status(&moreinfo_table);
    let moreinfo = downloads.expander("Weekly figures");
    moreinfo
        .table(&weeks)
        .format("downloads", Format::Compact)
        .format("growth", Format::Percent(1));

    let opened = versions.shown();
    let versions_url = computed!(versions_url, opened => {
        if opened {versions_url.clone()} else {String::new()}
    });
    let crate_versions = fetch_text(versions_url);
    let versions_table = crate_versions.map(|state| state.and_then(|res| parse_versions(res)));
    versions.load_status(&versions_table);
    versions
        .table(&versions_table)
        .format("Downloads", Format::Compact)
        .max_rows(10);

    let card_footer = card.section();
    let crate_link = get_field(&find_crate, |info| {
        format!("https://crates.io/{}", info.name)
    });
    card_footer
        .button("Open in Crates.io")
        .pressed(move || open_link(crate_link.clone()));
    // ------------------------------ End Card ------------------------------

    // ------------------------------ Comparison ------------------------------
    let compare = dapp
        .section()
        .visible(compared.map(|names| names.len() > 1));
    let mut all = Signal::new(DTable::new());
    for place in 0..4 {
        let slot = compare_slot(&compared, place);
        compare.load_status(&slot);
        all = all
            .zip(&slot)
            .map(|(table, slot)| table.append(&slot.ready_or_default()));
    }
    let chart_title = compare.header(compared.map(|names| {
        format!(
            "Crates compared: {}",
            names.iter().take(4).cloned().collect::<Vec<_>>().join(", ")
        )
    }));
    chart_title.visible(all.map(|t| t.n_rows() > 0)).centered();
    let compare_chart = compare
        .line_chart(&all, "date", "downloads")
        .series_by("crate")
        .visible(all.map(|t| t.n_rows() > 0));
    compare_chart.add_class("no-chart-data");

    let compare_moreinfo = compare.expander("Comparison data");
    let side_by_side = all.map(|t| {
        t.with_column("Downloads", |row| {
            row.number("Downloads").map(format_compact)
        })
        .rename("date", "Date")
        .pivot("Date", "crate", "Downloads")
    });
    compare_moreinfo.table(&side_by_side);
    // ------------------------------ End Comparison ------------------------------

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
