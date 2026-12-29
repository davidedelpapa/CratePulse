# Crate Pulse

The Rust ecosystem, live.

> Built with ❤️ and [Dappr](https://github.com/davidedelpapa/dappr). Data from [crates.io](https://crates.io/).

**Crate Pulse is an independent project, not affiliated with crates.io.**

How Dappr itself is doing: [![Crate Pulse](https://davidedelpapa.github.io/CratePulse/pill.svg)](https://davidedelpapa.github.io/CratePulse/?crate=dappr)

You can scout the crates.io ecosystem, visualize a single crate or compare crates.

[![Crate Pulse comparing four crates, in light and dark](img/screenshot.png)](https://davidedelpapa.github.io/CratePulse/?multi=true&compare=serde,tokio,rand,syn)

[![Crate Pulse showing one crate, in light and dark](img/screenshot_crate.png)](https://davidedelpapa.github.io/CratePulse/?crate=serde&tab=downloads)

See the app live in its [GitHub Pages](https://davidedelpapa.github.io/CratePulse/)

## Reading the code

Start from `app` in [`src/lib.rs`](src/lib.rs): it is the whole page, from top to bottom. Each part has a file:

| File | What it answers |
|---|---|
| [`lib.rs`](src/lib.rs) | What is on the page, and in what order? |
| [`sidebar.rs`](src/sidebar.rs) | What can the viewer pick? |
| [`card.rs`](src/card.rs) | How is one crate shown? |
| [`compare.rs`](src/compare.rs) | How are several shown? |
| [`leaderboard.rs`](src/leaderboard.rs) | The totals, and the top 1,000 |
| [`crates_io.rs`](src/crates_io.rs) | How does crates.io write its answers? |
| [`weekly.rs`](src/weekly.rs) | How do days become weeks? |

The top 1,000 crates come from `data/top_crates.csv`, which [`scripts/top_crates.py`](scripts/top_crates.py) writes again at every deploy, once a day. Everything else is asked of crates.io while the app runs.

## Running it

With the `wasm32-unknown-unknown` target and [Trunk](https://trunkrs.dev) installed:

```bash
trunk serve --open
```
