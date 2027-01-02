//! Fields shared by fixtures, results, and live events.

use serde::{Deserialize, Serialize};

/// Relative links to a match's sub-resources.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventLinks {
    /// The `details` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<String>,
    /// The `lineups` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineups: Option<String>,
    /// The `stats` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stats: Option<String>,
    /// The `odds` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub odds: Option<String>,
    /// The `playerStats` field.
    #[serde(
        rename = "playerStats",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub player_stats: Option<String>,
    /// The `predictedLineups` field.
    #[serde(
        rename = "predictedLineups",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub predicted_lineups: Option<String>,
}

/// A match as listed by fixtures, results, and live events.
///
/// Numbers such as `startUtime` arrive as strings and are kept that way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// The `eventId` field.
    #[serde(rename = "eventId")]
    pub event_id: String,
    /// The `eventStage` field.
    #[serde(
        rename = "eventStage",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_stage: Option<String>,
    /// The `eventStageId` field.
    #[serde(
        rename = "eventStageId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_stage_id: Option<String>,
    /// The `eventStageTypeId` field.
    #[serde(
        rename = "eventStageTypeId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_stage_type_id: Option<String>,
    /// The `eventStageTypeFromEventStageId` field.
    #[serde(
        rename = "eventStageTypeFromEventStageId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub event_stage_type_from_event_stage_id: Option<String>,
    /// The `gameTime` field.
    #[serde(rename = "gameTime", default, skip_serializing_if = "Option::is_none")]
    pub game_time: Option<String>,
    /// The `startTime` field.
    #[serde(rename = "startTime", default, skip_serializing_if = "Option::is_none")]
    pub start_time: Option<String>,
    /// The `startUtime` field.
    #[serde(
        rename = "startUtime",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub start_utime: Option<String>,
    /// The `startDateTimeUtc` field.
    #[serde(
        rename = "startDateTimeUtc",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub start_date_time_utc: Option<String>,
    /// The `tournamentId` field.
    #[serde(
        rename = "tournamentId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tournament_id: Option<String>,
    /// The `tournamentName` field.
    #[serde(
        rename = "tournamentName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tournament_name: Option<String>,
    /// The `tournamentStageId` field.
    #[serde(
        rename = "tournamentStageId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tournament_stage_id: Option<String>,
    /// The `tournamentTemplateId` field.
    #[serde(
        rename = "tournamentTemplateId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tournament_template_id: Option<String>,
    /// The `tournamentType` field.
    #[serde(
        rename = "tournamentType",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tournament_type: Option<String>,
    /// The `sortParticipant` field.
    #[serde(
        rename = "sortParticipant",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub sort_participant: Option<String>,
    /// The `sourceTypeOfGame` field.
    #[serde(
        rename = "sourceTypeOfGame",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_type_of_game: Option<String>,
    /// The `homeName` field.
    #[serde(rename = "homeName", default, skip_serializing_if = "Option::is_none")]
    pub home_name: Option<String>,
    /// The `homeFirstName` field.
    #[serde(
        rename = "homeFirstName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_first_name: Option<String>,
    /// The `home3CharName` field.
    #[serde(
        rename = "home3CharName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home3_char_name: Option<String>,
    /// The `homeEventParticipantId` field.
    #[serde(
        rename = "homeEventParticipantId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_event_participant_id: Option<String>,
    /// The `homeParticipantIds` field.
    #[serde(
        rename = "homeParticipantIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_participant_ids: Option<String>,
    /// The `homeParticipantNameUrl` field.
    #[serde(
        rename = "homeParticipantNameUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_participant_name_url: Option<String>,
    /// The `homeLogo` field.
    #[serde(rename = "homeLogo", default, skip_serializing_if = "Option::is_none")]
    pub home_logo: Option<String>,
    /// The `homeGoalUnderReview` field.
    #[serde(
        rename = "homeGoalUnderReview",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub home_goal_under_review: Option<String>,
    /// The `awayName` field.
    #[serde(rename = "awayName", default, skip_serializing_if = "Option::is_none")]
    pub away_name: Option<String>,
    /// The `awayFirstName` field.
    #[serde(
        rename = "awayFirstName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_first_name: Option<String>,
    /// The `away3CharName` field.
    #[serde(
        rename = "away3CharName",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away3_char_name: Option<String>,
    /// The `awayEventParticipantId` field.
    #[serde(
        rename = "awayEventParticipantId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_event_participant_id: Option<String>,
    /// The `awayParticipantIds` field.
    #[serde(
        rename = "awayParticipantIds",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_participant_ids: Option<String>,
    /// The `awayParticipantNameUrl` field.
    #[serde(
        rename = "awayParticipantNameUrl",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_participant_name_url: Option<String>,
    /// The `awayLogo` field.
    #[serde(rename = "awayLogo", default, skip_serializing_if = "Option::is_none")]
    pub away_logo: Option<String>,
    /// The `awayGoalUnderReview` field.
    #[serde(
        rename = "awayGoalUnderReview",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub away_goal_under_review: Option<String>,
    /// The `hasLiveCentre` field.
    #[serde(
        rename = "hasLiveCentre",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_live_centre: Option<String>,
    /// The `hasTvOrLivestreaming` field.
    #[serde(
        rename = "hasTvOrLivestreaming",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_tv_or_livestreaming: Option<String>,
    /// The `hasMatchComments` field.
    #[serde(
        rename = "hasMatchComments",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub has_match_comments: Option<String>,
    /// The `bookmakerListLiveInOffer` field.
    #[serde(
        rename = "bookmakerListLiveInOffer",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub bookmaker_list_live_in_offer: Option<String>,
    /// The `blockedGeoipStreaming` field.
    #[serde(
        rename = "blockedGeoipStreaming",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub blocked_geoip_streaming: Option<String>,
    /// The `lineps` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineps: Option<String>,
    /// The `playingOnSets` field.
    #[serde(
        rename = "playingOnSets",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub playing_on_sets: Option<String>,
    /// The `visibleRunRate` field.
    #[serde(
        rename = "visibleRunRate",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub visible_run_rate: Option<String>,
    /// The `__QQ__` field: an audio commentary stream URL in observed responses.
    #[serde(rename = "__QQ__", default, skip_serializing_if = "Option::is_none")]
    pub audio_stream_url: Option<String>,
    /// The `links` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub links: Option<EventLinks>,
    /// The `season` field.
    #[serde(default)]
    pub season: Option<i64>,
}

/// The tournament stage a fixture or result belongs to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TournamentStage {
    /// The `id` field.
    pub id: String,
    /// The `name` field.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The `countryId` field.
    #[serde(rename = "countryId", default, skip_serializing_if = "Option::is_none")]
    pub country_id: Option<String>,
    /// The `countryName` field.
    #[serde(rename = "countryName", default)]
    pub country_name: Option<String>,
    /// The `groupId` field.
    #[serde(rename = "groupId", default)]
    pub group_id: Option<String>,
    /// The `groupName` field.
    #[serde(rename = "groupName", default)]
    pub group_name: Option<String>,
    /// The `statsType` field.
    #[serde(rename = "statsType", default, skip_serializing_if = "Option::is_none")]
    pub stats_type: Option<String>,
}
