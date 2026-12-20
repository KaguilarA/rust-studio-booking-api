use axum::{
    Router,
    body::Body,
    http::{HeaderValue, Request, StatusCode},
};
use chrono::{DateTime, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use studio_booking_api::{app_with_clock, db};
use tower::ServiceExt;
fn now() -> DateTime<Utc> {
    "2026-12-18T08:00:00Z".parse().unwrap()
}
async fn setup() -> (Router, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let pool = db::open(dir.path().join("test.db")).await.unwrap();
    db::migrate(&pool).await.unwrap();
    (
        app_with_clock(pool, HeaderValue::from_static("http://localhost:8081"), now),
        dir,
    )
}
async fn request(
    app: &Router,
    method: &str,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let response = app
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.map(|v| v.to_string()).unwrap_or_default()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}
fn input(professional: &str, time: &str) -> Value {
    json!({"customer":"Demo Client","serviceId":"style","professionalId":professional,"startAt":time})
}
#[tokio::test]
async fn reserves_blocks_overlap_allows_adjacency_and_independent_resources() {
    let (app, _dir) = setup().await;
    assert_eq!(
        request(
            &app,
            "POST",
            "/bookings",
            Some(input("alex", "2026-12-18T10:00:00Z"))
        )
        .await
        .0,
        StatusCode::CREATED
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/bookings",
            Some(input("alex", "2026-12-18T10:30:00Z"))
        )
        .await
        .0,
        StatusCode::CONFLICT
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/bookings",
            Some(input("alex", "2026-12-18T11:00:00Z"))
        )
        .await
        .0,
        StatusCode::CREATED
    );
    assert_eq!(
        request(
            &app,
            "POST",
            "/bookings",
            Some(input("sam", "2026-12-18T10:00:00Z"))
        )
        .await
        .0,
        StatusCode::CREATED
    );
}
#[tokio::test]
async fn availability_and_cancellation() {
    let (app, _dir) = setup().await;
    let (_, created) = request(
        &app,
        "POST",
        "/bookings",
        Some(input("alex", "2026-12-18T10:00:00Z")),
    )
    .await;
    let path = "/slots?date=2026-12-18&serviceId=cut&professionalId=alex";
    let (_, page) = request(&app, "GET", path, None).await;
    assert_eq!(
        page["slots"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["reason"] == "occupied")
            .count(),
        2
    );
    assert_eq!(
        request(
            &app,
            "DELETE",
            &format!("/bookings/{}", created["id"].as_str().unwrap()),
            None
        )
        .await
        .0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(
        request(&app, "GET", path, None).await.1["slots"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|s| s["reason"] == "occupied")
            .count(),
        0
    );
}
#[tokio::test]
async fn rejects_past_off_grid_unknown_resources_and_outside_horizon() {
    let (app, _dir) = setup().await;
    assert_eq!(
        request(&app, "GET", "/bookings?date=%2B262142-12-31", None)
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    for time in [
        "2026-12-18T07:00:00Z",
        "2026-12-18T10:15:00Z",
        "2026-12-18T17:30:00Z",
        "2026-12-25T10:00:00Z",
    ] {
        assert_eq!(
            request(&app, "POST", "/bookings", Some(input("alex", time)))
                .await
                .0,
            StatusCode::UNPROCESSABLE_ENTITY
        );
    }
    assert_eq!(
        request(
            &app,
            "POST",
            "/bookings",
            Some(input("unknown", "2026-12-18T10:00:00Z"))
        )
        .await
        .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
}
#[tokio::test]
async fn concurrent_requests_across_two_pools_cannot_double_book() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("concurrent.db");
    let pool1 = db::open(&path).await.unwrap();
    db::migrate(&pool1).await.unwrap();
    let pool2 = db::open(&path).await.unwrap();
    let app1 = app_with_clock(
        pool1,
        HeaderValue::from_static("http://localhost:8081"),
        now,
    );
    let app2 = app_with_clock(
        pool2,
        HeaderValue::from_static("http://localhost:8081"),
        now,
    );
    let payload = input("alex", "2026-12-18T10:00:00Z");
    let (a, b) = tokio::join!(
        request(&app1, "POST", "/bookings", Some(payload.clone())),
        request(&app2, "POST", "/bookings", Some(payload))
    );
    let mut codes = vec![a.0.as_u16(), b.0.as_u16()];
    codes.sort();
    assert_eq!(codes, vec![201, 409]);
    assert_eq!(request(&app1, "GET", "/bookings", None).await.1["total"], 1);
}
#[tokio::test]
async fn bookings_survive_reopening_and_normalize_offsets() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("persist.db");
    let pool = db::open(&path).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let router = app_with_clock(
        pool.clone(),
        HeaderValue::from_static("http://localhost:8081"),
        now,
    );
    let (_, created) = request(
        &router,
        "POST",
        "/bookings",
        Some(input("alex", "2026-12-18T11:00:00+01:00")),
    )
    .await;
    assert_eq!(created["startAt"], "2026-12-18T10:00:00.000Z");
    drop(router);
    pool.close().await;
    let pool = db::open(path).await.unwrap();
    db::migrate(&pool).await.unwrap();
    let router = app_with_clock(pool, HeaderValue::from_static("http://localhost:8081"), now);
    assert_eq!(
        request(
            &router,
            "GET",
            "/bookings?date=2026-12-18&professionalId=alex",
            None
        )
        .await
        .1["total"],
        1
    );
}
