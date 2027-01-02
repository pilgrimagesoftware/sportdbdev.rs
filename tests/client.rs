//! Network behavior against a local mock server.
#![cfg(feature = "http-client")]

use sportdbdev::{
    models::{
        Competition, CompetitionPath, Country, Fixture, LineupGroup, LiveEvent, LiveOdds,
        MatchDetails, MatchResult, PeriodStats, Player, Search, SearchKind, Season, Sport,
        Standing, Team,
    },
    Client, Error,
};
use wiremock::{
    matchers::{header, method, path},
    Mock, MockServer, ResponseTemplate,
};

const PREMIER_LEAGUE: CompetitionPath<'_> = CompetitionPath {
    sport: "football",
    country: "england:198",
    competition: "premier-league:dYlOSQOD",
};
const SEASON_ROUTE: &str = "/api/flashscore/football/england:198/premier-league:dYlOSQOD/2026-2027";

async fn serve(status: u16, body: &str) -> (MockServer, Client) {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(status).set_body_string(body))
        .mount(&server)
        .await;
    let client = Client::with_base_url("test-key", &server.uri()).expect("client");

    (server, client)
}

async fn failure(status: u16, body: &str) -> Error {
    let (_server, client) = serve(status, body).await;

    Sport::list(&client).await.expect_err("request should fail")
}

/// Path and query of every request the server saw.
async fn requested(server: &MockServer) -> Vec<String> {
    let requests = server.received_requests().await.unwrap_or_default();

    requests
        .iter()
        .map(|r| match r.url.query() {
            Some(query) => format!("{}?{query}", r.url.path()),
            None => r.url.path().to_owned(),
        })
        .collect()
}

#[tokio::test]
async fn sends_key_header_and_decodes() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/flashscore/sports"))
        .and(header("X-API-Key", "test-key"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/sports.json")),
        )
        .expect(1)
        .mount(&server)
        .await;
    let client = Client::with_base_url("test-key", &server.uri()).expect("client");

    let sports = Sport::list(&client).await.expect("sports");

    assert_eq!(sports[0].id, 1);
}

#[tokio::test]
async fn every_method_requests_its_route() {
    let (server, client) = serve(200, "null").await;

    let _ = Country::list(&client, "football").await;
    let _ = Competition::list(&client, "football", "england:198").await;
    let _ = Season::list(&client, &PREMIER_LEAGUE).await;
    let _ = Standing::list(&client, &PREMIER_LEAGUE, "2026-2027").await;
    let _ = Fixture::list(&client, &PREMIER_LEAGUE, "2026-2027", 2).await;
    let _ = MatchResult::list(&client, &PREMIER_LEAGUE, "2026-2027", 1).await;
    let _ = LiveEvent::list(&client, "football", 0, -5).await;
    let _ = LiveOdds::list(&client, "football").await;
    let _ = MatchDetails::get(&client, "abc").await;
    let _ = PeriodStats::list(&client, "abc").await;
    let _ = LineupGroup::list(&client, "abc").await;
    let _ = Team::get(&client, "arsenal", "t1").await;
    let _ = Player::get(&client, "saka", "p1").await;
    let _ = Search::get(&client, "A&B", Some(SearchKind::Team)).await;

    let season = |rest: &str| format!("{SEASON_ROUTE}/{rest}");
    let expected = [
        "/api/flashscore/football".to_owned(),
        "/api/flashscore/football/england:198".to_owned(),
        "/api/flashscore/football/england:198/premier-league:dYlOSQOD".to_owned(),
        season("standings"),
        season("fixtures?page=2"),
        season("results?page=1"),
        "/api/flashscore/football/live?offset=0&tz=-5".to_owned(),
        "/api/flashscore/football/live/odds".to_owned(),
        "/api/flashscore/match/abc/details".to_owned(),
        "/api/flashscore/match/abc/stats".to_owned(),
        "/api/flashscore/match/abc/lineups".to_owned(),
        "/api/flashscore/team/arsenal/t1".to_owned(),
        "/api/flashscore/player/saka/p1".to_owned(),
        "/api/flashscore/search?q=A%26B&type=team".to_owned(),
    ];
    assert_eq!(requested(&server).await, expected);
}

#[tokio::test]
async fn null_page_is_empty() {
    let (_server, client) = serve(200, "null").await;

    let page = Fixture::list(&client, &PREMIER_LEAGUE, "2026-2027", 99)
        .await
        .expect("page");

    assert!(page.is_empty());
}

#[tokio::test]
async fn competition_get_matches_slug_and_id() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200).set_body_string(include_str!("fixtures/competitions.json")),
        )
        .mount(&server)
        .await;
    let client = Client::with_base_url("test-key", &server.uri()).expect("client");

    let found = Competition::get(&client, &PREMIER_LEAGUE)
        .await
        .expect("lookup");

    assert_eq!(found.expect("listed").name, "Premier League");
}

#[tokio::test]
async fn segments_cannot_change_the_route() {
    let (server, client) = serve(200, "[]").await;

    let _ = Country::list(&client, "a/b?c=1").await;
    let dots = Country::list(&client, "..").await;

    assert!(matches!(dots, Err(Error::Url(_))));
    assert_eq!(requested(&server).await, ["/api/flashscore/a%2Fb%3Fc=1"]);
}

#[tokio::test]
async fn status_429_is_rate_limited() {
    assert!(matches!(failure(429, "").await, Error::RateLimited));
}

#[tokio::test]
async fn status_401_is_invalid_key() {
    let error = failure(401, r#"{"detail":"Invalid API key"}"#).await;

    assert!(matches!(error, Error::InvalidApiKey));
}

#[tokio::test]
async fn other_status_is_api_error_with_bounded_message() {
    let error = failure(500, &"x".repeat(1000)).await;

    assert!(matches!(error, Error::Api { status: 500, message } if message.len() == 200));
}

#[tokio::test]
async fn redirect_is_not_followed() {
    assert!(matches!(
        failure(302, "").await,
        Error::Api { status: 302, .. }
    ));
}

#[tokio::test]
async fn malformed_body_is_decode_error() {
    assert!(matches!(failure(200, "<html>").await, Error::Decode(_)));
}

#[tokio::test]
async fn transport_error_omits_url() {
    let client = Client::with_base_url("test-key", "http://127.0.0.1:1").expect("client");

    let error = Sport::list(&client).await.expect_err("nothing listens");

    assert!(matches!(&error, Error::Transport(e) if e.url().is_none()));
}

#[test]
fn rejects_bad_keys() {
    for key in ["", "has space", "line\nbreak", "caf\u{e9}"] {
        assert!(
            matches!(Client::new(key), Err(Error::InvalidApiKey)),
            "{key:?}"
        );
    }
}

#[test]
fn debug_hides_the_key() {
    let client = Client::new("secret-key").expect("client");

    assert!(!format!("{client:?}").contains("secret-key"));
}
