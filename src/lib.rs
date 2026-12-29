//! Crate Pulse: the Rust ecosystem, live.
//!
//! `app` below is the whole page, from top to bottom. Each part has a file:
//!
//! - `sidebar`: what the viewer picks
//! - `card`: one crate, in three tabs
//! - `compare`: several crates on one chart
//! - `leaderboard`: the totals and the top 1,000
//!
//! They share two more: `crates_io`, everything that knows how crates.io
//! writes its answers, and `weekly`, which turns days into weeks.

use dappr::prelude::*;

mod card;
mod compare;
mod crates_io;
mod leaderboard;
mod sidebar;
mod weekly;

#[dappr::main]
fn app(dapp: &Dapp) {
    dapp.page_width(PageWidth::Full);
    dapp.nav().link("Built with Dappr", "https://dappr.dev");
    dapp.title("Crate Pulse").centered();
    dapp.subtitle("The Rust ecosystem, live.").centered();
    // Here and not only in the footer, which is far down and hidden in an embed.
    dapp.caption("An independent project, not affiliated with crates.io.")
        .centered();

    // The top 1,000 crates: a file, made again at every deploy.
    let crates = fetch_table("data/top_crates.csv");
    dapp.load_status(&crates);
    // An empty table until the file arrives, so nothing below has to wait.
    let table: Signal<DTable> = crates.map(|state| state.ready_or_default());

    let choice = sidebar::show(dapp, &table);
    card::show(dapp, &table, &choice);
    compare::show(dapp, &choice);
    leaderboard::totals(dapp, &table);
    leaderboard::show(dapp, &table, choice);

    dapp.footer().markdown(
        "Built with ❤️ and [Dappr](https://github.com/davidedelpapa/dappr) \
         ([source](https://github.com/davidedelpapa/CratePulse)). \
         Data from [crates.io](https://crates.io): the top 1,000 are refreshed \
         once a day, everything else is live. An independent project, not \
         affiliated with crates.io.",
    );
}
