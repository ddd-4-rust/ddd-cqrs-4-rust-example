//! Integration test: create person via axum router + MemoryEventStore.

use cqrs4r_example_axum_command::{router, AlwaysUnique, AppState};
use cqrs4r_example_core::{EventStorePersonRepository, SimpleResult};
use ddd_4_rust_test::MemoryEventStore;
use http_body_util::BodyExt;
use std::sync::Arc;
use tower::ServiceExt;

#[tokio::test]
async fn create_person_returns_ok() {
    let store = Arc::new(MemoryEventStore::new());
    let state = AppState {
        repo: Arc::new(EventStorePersonRepository::new(store)),
        unique_name: Arc::new(AlwaysUnique),
        query_pool: None,
    };
    let app = router(state);

    let body = r#"{
        "event-id": "109a77b2-1de2-46fc-aee1-97fa7740a552",
        "event-timestamp": "2019-11-17T10:27:13.183+01:00[Europe/Berlin]",
        "entity-id-path": "PERSON 84565d62-115e-4502-b7c9-38ad69c64b05",
        "name": "Peter Parker"
    }"#;

    let response = app
        .oneshot(
            axum::http::Request::builder()
                .method("POST")
                .uri("/persons/create")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), axum::http::StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let result: SimpleResult = serde_json::from_slice(&bytes).unwrap();
    assert!(result.is_ok());
}
