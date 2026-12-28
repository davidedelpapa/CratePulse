use dappr::prelude::*;
mod functions;
use functions::{
    CrateInfo, compare_slot, copy, delayed, get_field, is_crate_name, latest_info, leaderboard,
    only_changes, parse_downloads, parse_versions, pill, same_crate, site_total, weekly,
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

    let comparison_switch = sidebar
        .switch("Compare multiple crates", false)
        .in_address("multi");
    let comparing = comparison_switch.value();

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

    let compare_box = sidebar
        .multiselect("Compare (up to 4)", &suggestions)
        .visible(comparison_switch.value())
        .placeholder("Add a crate...")
        .in_address("compare");
    let compared = compare_box.value();

    let in_list: Signal<Option<CrateInfo>> = computed!(picked, table => {
        table
            .rows()
            .find(|row| same_crate(row.text("name").unwrap_or_default(), picked.as_str()))
            .map(|row| CrateInfo::from_row(&row))
    });
    // If not found, we will notice it to the user
    let rested = delayed(&picked, 500);
    let lookup_url = computed!(picked, rested, table, in_list => {
        let ask = table.n_rows() > 0 && in_list.is_none() && picked == rested;
        if ask && is_crate_name(picked.trim()) {
            format!("https://crates.io/api/v1/crates/{}?include=downloads", picked.trim())
        } else {
            String::new()
        }
    });
    let lookup = fetch_text(only_changes(&lookup_url))
        .map(|state| state.and_then(|text| CrateInfo::from_json(text)));

    let find_crate: Signal<Option<CrateInfo>> = computed!(in_list, lookup => {
        in_list.clone().or(lookup.ready().cloned())
    });
    let crate_not_found: Signal<bool> = computed!(lookup, comparing => {
        lookup.error().is_some() && !comparing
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
    let card = dapp.card().visible(computed!(find_crate, comparing => {
        find_crate.is_some() && !comparing
    }));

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
    card_footer.markdown(get_field(&find_crate, |info| {
        format!(
            "[Open in crates.io](https://crates.io/crates/{})",
            info.name
        )
    }));

    //card.markdown("![Crate Pulse pill](pill.svg)");
    let pill_code = get_field(&find_crate, |info| pill(&info.name));
    card.markdown(&pill_code); // the pill itself
    let pill_box = card.expander("Get this pill for your README");
    pill_box.markdown(pill_code.map(|code| format!("```markdown\n{code}\n```")));

    let label = Signal::new("Copy".to_string());
    let copy_button = pill_box.button("");
    copy_button.bind_text(&label);
    copy_button.pressed(move || {
        copy(&pill_code.get());
        label.set("Copied!".to_string());
        label.set_after_delay("Copy".to_string(), 2000);
    });
    // ------------------------------ End Card ------------------------------

    // ------------------------------ Comparison ------------------------------
    let compare = dapp.section().visible(computed!(compared, comparing => {
        compared.len() > 1 && comparing
    }));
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
        t.with_column("downloads", |row| {
            row.number("downloads").map(format_compact)
        })
        .rename("date", "Date")
        .pivot("Date", "crate", "downloads")
    });
    compare_moreinfo.table(&side_by_side);
    // ------------------------------ End Comparison ------------------------------

    header!("crates.io today");
    // Metrics figures
    //let count = table.map(|t| t.n_rows().to_string());
    //let total = table.map(|t| column_total(t, "downloads"));
    //let last90 = table.map(|t| column_total(t, "recent_downloads"));

    let summary = fetch_text("https://crates.io/api/v1/summary");
    let crates_count = summary.map(|s| s.and_then(|text| site_total(text, "num_crates")));
    let all_downloads = summary.map(|s| s.and_then(|text| site_total(text, "num_downloads")));

    let share = computed!(table, all_downloads => {
        let top = table.column("downloads").map(|c| c.sum()).unwrap_or_default();
        all_downloads
            .ready()
            .map(|all| format!("{:.0}%", top / all * 100.0))
            .unwrap_or_default()
    });

    let count = crates_count.map(|n| format_compact(n.ready_or_default()));
    let total_downloads = all_downloads.map(|n| format_compact(n.ready_or_default()));

    let metric_section = dapp.section().centered();
    metric_section.load_status(&crates_count);
    let [left, center, right] = metric_section.columns();
    left.metric("Crates", count);
    center.metric("Total downloads", total_downloads);
    right.metric("Share of the top 1,000", share);

    header!("Top 1,000 crates");
    caption!("By downloads, all time");

    let shown = table.map(leaderboard);
    let board = dapp
        .table(&shown)
        .sort_by("downloads", true)
        .search()
        .format("downloads", Format::Compact)
        .format("last 90 days", Format::Compact);

    board.row_clicked(move |row| {
        let name = row.text("name").unwrap_or_default().to_string();
        if comparison_switch.get() {
            let mut names = compare_box.get();
            if names.len() < 4 && !names.contains(&name) {
                names.push(name);
                compare_box.set(names);
            }
        } else {
            crate_name.set(name);
        }
    });
}
