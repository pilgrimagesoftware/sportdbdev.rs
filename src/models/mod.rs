//! Typed models for sportdb.dev responses.

mod competition;
mod country;
mod event;
mod fixture;
mod live_event;
mod live_odds;
mod match_event;
mod match_lineup;
mod match_stats;
mod player;
mod result;
mod search;
mod season;
mod sport;
mod standing;
mod team;

pub use crate::util::OneOrMany;
pub use competition::{Competition, CompetitionPath};
pub use country::Country;
pub use event::{Event, EventLinks, TournamentStage};
pub use fixture::Fixture;
pub use live_event::LiveEvent;
pub use live_odds::LiveOdds;
pub use match_event::{MatchDetails, MatchEvent};
pub use match_lineup::{LineupGroup, LineupPlayer};
pub use match_stats::{PeriodStats, Stat};
pub use player::{CareerEntry, CareerStat, Careers, Injury, Player};
pub use result::MatchResult;
pub use search::{Named, Search, SearchCountry, SearchKind, SearchResult, SearchTeam};
pub use season::Season;
pub use sport::Sport;
pub use standing::{Standing, StandingMatch};
pub use team::{Squad, SquadPlayer, Team, TeamCountry};
