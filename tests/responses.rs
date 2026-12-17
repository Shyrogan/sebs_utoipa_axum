use axum::{
    body::{Body, to_bytes},
    http::Request,
    response::IntoResponse,
};
use sebs_utoipa_axum::response::{Accepted, Created, Json, NoContent};
use tower::ServiceExt;
use utoipa_axum::{router::OpenApiRouter, routes};

#[derive(serde::Serialize, utoipa::ToSchema)]
struct User {
    id: u64,
}

#[cfg_attr(feature = "auto_into_responses", utoipa::path(post, path = "/me"))]
#[cfg_attr(not(feature="auto_into_responses"), utoipa::path(post,path="/me",responses(Json<User>)))]
async fn me() -> Json<User> {
    Json(User { id: 1 })
}

#[cfg_attr(feature = "auto_into_responses", utoipa::path(post, path = "/users"))]
#[cfg_attr(not(feature="auto_into_responses"), utoipa::path(post,path="/users",responses(Created<Json<User>>)))]
async fn create_user() -> Created<Json<User>> {
    Created(Json(User { id: 1 }))
}

#[cfg_attr(feature = "auto_into_responses", utoipa::path(post, path = "/jobs"))]
#[cfg_attr(not(feature="auto_into_responses"), utoipa::path(post,path="/jobs",responses(Accepted<String>)))]
async fn enqueue() -> Accepted<String> {
    Accepted("queued".into())
}

#[cfg_attr(feature = "auto_into_responses", utoipa::path(post, path = "/logout"))]
#[cfg_attr(
    not(feature = "auto_into_responses"),
    utoipa::path(post, path = "/logout", responses(NoContent))
)]
async fn logout() -> NoContent {
    NoContent
}

#[tokio::test]
async fn router_matches_openapi() {
    let (router, api): (axum::Router, _) = OpenApiRouter::new()
        .routes(routes!(me))
        .routes(routes!(create_user))
        .routes(routes!(enqueue))
        .routes(routes!(logout))
        .split_for_parts();
    let spec = serde_json::to_value(api).unwrap();
    for (path, status, body, media) in [
        ("/me", 200, r#"{"id":1}"#, "application/json"),
        ("/users", 201, r#"{"id":1}"#, "application/json"),
        ("/jobs", 202, "queued", "text/plain"),
        ("/logout", 204, "", ""),
    ] {
        let response = router
            .clone()
            .oneshot(Request::post(path).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), status);
        let responses = &spec["paths"][path]["post"]["responses"];
        assert_eq!(responses.as_object().unwrap().len(), 1);
        let doc = &responses[status.to_string()];
        assert!(doc["description"].is_string());
        if media.is_empty() {
            assert!(doc.get("content").is_none());
            assert!(!response.headers().contains_key("content-type"));
        } else {
            assert_eq!(
                response.headers()["content-type"]
                    .to_str()
                    .unwrap()
                    .split(';')
                    .next()
                    .unwrap(),
                media
            );
            let schema = &doc["content"][media]["schema"];
            if media == "application/json" {
                assert_eq!(schema["properties"]["id"]["type"], "integer");
            } else {
                assert_eq!(schema["type"], "string");
            }
        }
        assert_eq!(to_bytes(response.into_body(), 1024).await.unwrap(), body);
    }
}

#[test]
fn json_failure_is_not_created() {
    let invalid = std::collections::BTreeMap::from([((1, 2), 3)]);
    assert_eq!(Created(axum::Json(invalid)).into_response().status(), 500);
}
