//! Several crates on one chart.

use crate::crates_io::{downloads_url, parse_downloads};
use crate::sidebar::Choice;
use crate::weekly::weekly;
use dappr::prelude::*;

pub fn show(dapp: &Dapp, choice: &Choice) {
    let names = choice.several.value();
    let comparing = choice.comparing.value();
    let compare = dapp
        .section()
        .visible(computed!(names, comparing => names.len() > 1 && comparing));

    // The same steps as in the card, for a list: names, URLs, answers, weeks.
    // `fetch_texts` fetches only what is new to the list.
    let urls = names.map(|names| {
        names
            .iter()
            .map(|name| downloads_url(name))
            .collect::<Vec<_>>()
    });
    let answers = fetch_texts(&urls).map(|answers| {
        answers
            .iter()
            .map(|answer| answer.and_then(|text| parse_downloads(text)).map(weekly))
            .collect::<Vec<_>>()
    });
    // One spinner and one error for the whole list.
    compare.load_status(&answers.map(|answers| Loadable::all(answers)));

    // One long table, with a column that says whose row it is: the chart
    // draws a line for each value of that column.
    let all = names.zip(&answers).map(|(names, answers)| {
        let mut all = DTable::new();
        for (name, answer) in names.iter().zip(answers) {
            if let Some(weeks) = answer.ready() {
                all = all.append(&weeks.with_column("crate", |_| name.as_str()));
            }
        }
        all
    });
    let any = all.map(|t| t.n_rows() > 0);

    compare
        .header(names.map(|names| format!("Crates compared: {}", names.join(", "))))
        .visible(&any)
        .centered();
    // The answers arrive in any order. `series_order` gives each crate its
    // colour from the names, so a link shows the same colours to everyone.
    compare
        .line_chart(&all, "date", "downloads")
        .series_by("crate")
        .series_order(&names)
        .show_data(false)
        .visible(&any);

    // `pivot` turns the long table into a wide one: a row per week, a column
    // per crate. Its columns depend on what is picked, hence `format_numbers`.
    compare
        .expander("Comparison data")
        .table(all.map(|t| t.pivot("date", "crate", "downloads")))
        .label("date", "Date")
        .format_numbers(Format::Compact);
}
