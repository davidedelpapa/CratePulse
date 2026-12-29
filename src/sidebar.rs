//! The sidebar: one crate, or several to compare.

use dappr::prelude::*;

/// What the viewer picks. The other parts of the page follow it.
pub struct Choice {
    pub comparing: Field<bool>,
    pub one: Field<String>,
    pub several: MultiSelect<String>,
}

pub fn show(dapp: &Dapp, table: &Signal<DTable>) -> Choice {
    let sidebar = dapp.sidebar();
    let names: Signal<Vec<String>> = table.map(|t| {
        t.rows()
            .filter_map(|row| row.text("name").map(String::from))
            .collect()
    });

    // `in_address` keeps each choice in the page's address, so that a link
    // opens the page as it was: ?crate=serde, or ?multi=true&compare=serde,tokio
    let comparing = sidebar
        .switch("Compare multiple crates", false)
        .in_address("multi");

    // Only one of these two is visible, depending on the switch.
    let one = sidebar
        .text_input("Crate")
        .placeholder("Select crate by name...")
        .suggest(&names)
        .match_as(|text| text.replace('_', "-"))
        .in_address("crate")
        .visible(comparing.value().map(|on| !on));
    let several = sidebar
        .multiselect("Compare several crates", &names)
        .match_as(|text| text.replace('_', "-"))
        .placeholder("Add a crate...")
        .in_address("compare")
        .visible(comparing.value());

    Choice {
        comparing,
        one,
        several,
    }
}
