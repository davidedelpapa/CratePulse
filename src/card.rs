//! The card of one crate.

use crate::crates_io::{
    CrateInfo, downloads_url, is_crate_name, lookup_url, page_url, parse_downloads, parse_versions,
    same_crate, versions_url,
};
use crate::sidebar::Choice;
use crate::weekly::{latest, weekly};
use dappr::prelude::*;

pub fn show(dapp: &Dapp, table: &Signal<DTable>, choice: &Choice) {
    let picked = choice.one.value();
    let comparing = choice.comparing.value();
    let (found, not_found) = find_crate(&picked, table);

    dapp.info(live!("Crate {} not found!", picked))
        .visible(computed!(not_found, comparing => not_found && !comparing));

    let card = dapp
        .card()
        .visible(computed!(found, comparing => found.is_some() && !comparing));
    let name = get_field(&found, |info| info.name.clone());
    let version = get_field(&found, |info| info.version.clone());
    card.header(live!("{} ({})", name, version));
    card.text(get_field(&found, |info| info.description.clone()));

    // From the crate's name to its weekly figures, one step per line. Each
    // is a Signal, so a new crate runs through all of them on its own.
    let url = get_field(&found, |info| downloads_url(&info.name));
    let days = fetch_text(url).map(|state| state.and_then(|text| parse_downloads(text)));
    let weeks = days.map(|state| state.map(weekly));

    let [overview, downloads, versions] =
        card.tabs_in_address("tab", ["Overview", "Downloads", "Versions"]);
    overview_tab(&overview, &found, &weeks);
    downloads_tab(&downloads, &weeks);
    versions_tab(&versions, &found);

    card.link(
        "Open in crates.io",
        get_field(&found, |info| page_url(&info.name)),
    );
    pill(&card, &found);
}

/// The crate picked, and whether crates.io has none of that name.
///
/// It looks in the top 1,000 first, and asks crates.io only for the others.
fn find_crate(
    picked: &Signal<String>,
    table: &Signal<DTable>,
) -> (Signal<Option<CrateInfo>>, Signal<bool>) {
    let in_list: Signal<Option<CrateInfo>> = computed!(picked, table => {
        table
            .rows()
            .find(|row| same_crate(row.text("name").unwrap_or_default(), picked.as_str()))
            .map(|row| CrateInfo::from_row(&row))
    });

    // `settled` follows `picked` once the typing stops for half a second.
    // While the two differ there is no URL, so "trunk" is one request, not five.
    let settled = picked.debounced(500);
    let url = computed!(picked, settled, table, in_list => {
        let ask = table.n_rows() > 0 && in_list.is_none() && picked == settled;
        if ask && is_crate_name(picked.trim()) {
            lookup_url(picked.trim())
        } else {
            String::new() // Dappr does not fetch an empty URL
        }
    });
    // A Signal passes on every change, even to the same value. `distinct` does
    // not, so the same URL is not fetched again.
    let lookup =
        fetch_text(url.distinct()).map(|state| state.and_then(|text| CrateInfo::from_json(text)));

    // `distinct` again: both sources can change and still give the same crate,
    // and the card would fetch its downloads twice.
    let found =
        computed!(in_list, lookup => in_list.clone().or(lookup.ready().cloned())).distinct();
    let not_found = lookup.map(|state| state.error().is_some());
    (found, not_found)
}

fn overview_tab(tab: &Tab, found: &Signal<Option<CrateInfo>>, weeks: &Signal<Loadable<DTable>>) {
    let [left, center, right] = tab.columns();
    left.metric(
        "Downloads",
        get_field(found, |info| format_compact(info.downloads)),
    )
    .centered();
    center
        .metric(
            "Last 90 days",
            get_field(found, |info| format_compact(info.recent)),
        )
        .centered();
    right
        .metric(
            "Last full week",
            weeks.map(|w| format_compact(latest(w, "downloads"))),
        )
        .delta(
            // Growth is a fraction: 0.02 is 2%.
            weeks.map(|w| latest(w, "growth") * 100.0),
            "% vs the week before",
        )
        .centered()
        .visible(weeks.map(|w| w.ready().is_some()));
}

fn downloads_tab(tab: &Tab, weeks: &Signal<Loadable<DTable>>) {
    tab.load_status(weeks);
    tab.area_chart(weeks, "date", "downloads")
        .title("Downloads per week")
        .height(260)
        .show_data(false) // "Weekly figures" shows the same numbers, and growth
        .visible(weeks.map(|w| w.ready().is_some()));
    tab.expander("Weekly figures")
        .table(weeks)
        .format("downloads", Format::Compact)
        .format("growth", Format::Percent(1));
}

fn versions_tab(tab: &Tab, found: &Signal<Option<CrateInfo>>) {
    // The list of versions can be large, so there is no URL, and no request,
    // until the tab is open.
    let url = get_field(found, |info| versions_url(&info.name));
    let opened = tab.shown();
    let url = computed!(url, opened => if opened { url.clone() } else { String::new() });
    let list = fetch_text(url).map(|state| state.and_then(|text| parse_versions(text)));

    tab.load_status(&list);
    tab.table(&list)
        .label("num", "Version")
        .label("created_at", "Published")
        .label("downloads", "Downloads")
        .label("rust_version", "Rust Version")
        .format("downloads", Format::Compact)
        .max_rows(10);
}

/// The pill that links to the crate's page here, and its code to copy.
fn pill(card: &Container, found: &Signal<Option<CrateInfo>>) {
    let code = get_field(found, |info| {
        let site = "https://davidedelpapa.github.io/CratePulse/";
        format!(
            "[![Crate Pulse]({site}pill.svg)]({site}?crate={})",
            info.name
        )
    });
    card.markdown(&code);
    let details = card.expander("Get this pill for your README");
    details.markdown(code.map(|code| format!("```markdown\n{code}\n```")));

    details.copy_button("Copy", &code);
}

/// One field of the crate found, kept up to date. While there is no crate it
/// is the default: an empty text, or 0.
fn get_field<R, F>(item: &Signal<Option<CrateInfo>>, extractor: F) -> Signal<R>
where
    F: Fn(&CrateInfo) -> R + 'static,
    R: Default + Clone + 'static,
{
    item.map(move |found| found.as_ref().map(&extractor).unwrap_or_default())
}
