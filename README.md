# sebs_utoipa_axum

Return one type to set the Axum status and document it in OpenAPI.
From a sibling application, add these dependencies to `Cargo.toml`:

```toml
[dependencies]
sebs_utoipa_axum = { path = "../sebs_utoipa_axum" }
axum = "0.8"
utoipa = "6"
serde = { version = "1", features = ["derive"] }
```

## Handlers

```rust
use sebs_utoipa_axum::response::{Json, Created, Accepted, NoContent};

#[derive(serde::Serialize, utoipa::ToSchema)]
struct User { id: u64 }

#[utoipa::path(get, path = "/me")]
async fn me() -> Json<User> {
    Json(User { id: 1 })
}

#[utoipa::path(post, path = "/users")]
async fn create_user() -> Created<Json<User>> {
    Created(Json(User { id: 1 }))
}

#[utoipa::path(post, path = "/jobs")]
async fn start_job() -> Accepted<&'static str> {
    Accepted("queued")
}

#[utoipa::path(delete, path = "/session")]
async fn logout() -> NoContent {
    NoContent
}
```

Return `response::Json(value)` for 200. It delegates serialization to Axum.
Use `axum::Json` for request extraction; either JSON type works inside
`Created` or `Accepted`. Use `Accepted(())` for an empty 202.
Implement `response::ResponseContent` for custom body types. JSON schemas are
inlined at the root; register nested referenced types via Utoipa's
`components(schemas(...))` if needed.

The default feature enables Utoipa's experimental `auto_into_responses`
**across the dependency graph**. Other annotated handlers returning concrete
types must also implement `utoipa::IntoResponses`. For mixed applications,
disable default features and specify e.g. `responses(Created<Json<User>>)`
in the path attribute instead. With inference enabled, `Result<Created<Json<User>>, E>`
works when E implements both Axum's IntoResponse and Utoipa's IntoResponses.
For RFC 9457 errors, use `Result<Json<User>, sebs_problem::Problem<UserError>>`
with the sibling `sebs_problem` crate. Neither library requires the other.
