use dappr::prelude::*;

#[dappr::main]
fn app(dapp: &Dapp) {
    dapp.title("Crate Pulse").centered();
    dapp.subtitle("The Rust ecosystem, live.").centered();

    let crates = fetch_table("data\\top_crates.csv");

    let table_section = dapp.section();
    let metric_section = table_section.section().centered();
    let table_shown = table_section.section();

    let summary = crates.map(|state| match state {
        Loadable::Idle => "Nothing loaded yet.".to_string(),
        Loadable::Loading => "Loading…".to_string(),
        Loadable::Ready(table) => format!("{}", table.n_rows()),
        Loadable::Failed(why) => format!("Could not load: {why}"),
    });
    dapp.load_status(&crates);

    let table: Signal<DTable> = crates.map(|state| state.ready_or_default());
    let [left_metric, right_metric] = metric_section.columns();
    left_metric.metric("loaded", summary);
    right_metric.metric(
        "Total Downloads",
        Signal::new(table.get().column("downloads").unwrap().sum()),
    );
    table_shown
        .table(&crates)
        .sort_by("downloads", true) // starts sorted, largest first
        .search() // a search box above the table
        .format("downloads", Format::Compact) // 312M
        .link("repository", |row| {
            Some(format!(
                "https://crates.io/crates/{}",
                row.text("repository")?
            ))
        });
}
