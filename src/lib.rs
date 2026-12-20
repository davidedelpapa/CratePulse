use dappr::prelude::*;

style!(
    "page",
    r#"
    .footer {
        clear: both;
        position: relative;
        height: 200px;
        margin-top: -200px;
    }
"#
);

#[dappr::main]
fn app(dapp: &Dapp) {
    dapp.style(page::CSS);
    dapp.title("Crate Pulse").centered();
    dapp.subtitle("The Rust ecosystem, live.").centered();
    dapp.caption("Built with ❤️ with Dappr. Data from Crates.io");
}
