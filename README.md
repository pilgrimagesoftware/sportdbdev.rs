# sportdbdev.rs

[![Crates.io](https://img.shields.io/crates/v/sportdbdev.svg)](https://crates.io/crates/sportdbdev)
[![docs.rs](https://img.shields.io/docsrs/sportdbdev)](https://docs.rs/sportdbdev)
[![CI](https://github.com/pilgrimagesoftware/sportdbdev.rs/actions/workflows/ci.yaml/badge.svg)](https://github.com/pilgrimagesoftware/sportdbdev.rs/actions/workflows/ci.yaml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

This is a Rust client for accessing the [sportdb.dev](https://sportdb.dev) API, which surfaces
live sports data (competitions, fixtures, results, standings, live odds, match events/stats/
lineups, players, and teams) sourced from Flashscore.

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
sportdbdev = "0.1"
```

Every request needs an API key from [sportdb.dev](https://sportdb.dev). Pass it to
`Client::new`; the library never reads the environment.

List a country's competitions:

```rust,no_run
use sportdbdev::{models::Competition, Client};

# async fn run(api_key: String) -> Result<(), sportdbdev::Error> {
let client = Client::new(api_key)?;
for competition in Competition::list(&client, "football", "england:198").await? {
    println!("{}", competition.name);
}
# Ok(())
# }
```

Read live odds:

```rust,no_run
use sportdbdev::{models::LiveOdds, Client};

# async fn run(api_key: String) -> Result<(), sportdbdev::Error> {
let client = Client::new(api_key)?;
for odds in LiveOdds::list(&client, "football").await? {
    println!("{}: {:?} {:?} {:?}", odds.event_id, odds.odds1, odds.odds0, odds.odds2);
}
# Ok(())
# }
```

Network methods are `async` and need a Tokio runtime. API quotas are counted per
month; a `429` response becomes `Error::RateLimited`.

### Features

`http-client` (default) adds `Client` and the network methods, using `reqwest`.
To use only the models and their `serde` implementations, with no networking
dependencies:

```toml
[dependencies]
sportdbdev = { version = "0.1", default-features = false }
```

## Change log

[CHANGELOG](CHANGELOG.md)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow and commit conventions, and [RELEASING.md](RELEASING.md) for how versions get cut.
This project follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Security

See [SECURITY.md](SECURITY.md) to report a vulnerability.

## License

Licensed under:

* MIT license ([LICENSE.md](LICENSE.md) or <https://opensource.org/licenses/MIT>)

## Contribution

Unless explicitly stated otherwise, any contribution intentionally submitted for inclusion in the work by you shall be licensed as above.
