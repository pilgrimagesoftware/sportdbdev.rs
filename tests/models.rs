//! Round-trips captured API responses through the models without losing data.

use std::fmt::Debug;

use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use sportdbdev::models::*;

fn round_trip<T>(json: &str)
where
    T: DeserializeOwned + Serialize + Debug,
{
    let original: Value = serde_json::from_str(json).expect("fixture is JSON");
    let model: T = serde_json::from_str(json).expect("fixture decodes");
    let encoded = serde_json::to_value(&model).expect("model encodes");

    assert_eq!(encoded, original);
}

macro_rules! fixtures {
    ($($name:ident: $model:ty;)*) => {$(
        #[test]
        fn $name() {
            round_trip::<$model>(include_str!(concat!("fixtures/", stringify!($name), ".json")));
        }
    )*};
}

fixtures! {
    sports: Vec<Sport>;
    countries: Vec<Country>;
    competitions: Vec<Competition>;
    seasons: Vec<Season>;
    standings: Vec<Standing>;
    fixtures: Vec<Fixture>;
    results: Vec<MatchResult>;
    live_events: Vec<LiveEvent>;
    live_odds: Vec<LiveOdds>;
    match_details: MatchDetails;
    match_stats: Vec<PeriodStats>;
    match_lineups: Vec<LineupGroup>;
    team: Team;
    player: Player;
    search: Search;
    search_players: Search;
}
