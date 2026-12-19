# sebs_utoipa_axum

Use one `Json<T>` for Axum requests and responses. With default features,
Utoipa infers the request body and success response from the handler signature.
No `request_body` or `responses(...)` annotations are needed.

**This crate is a temporary workaround** until `utoipa` can infer OpenAPI
responses directly from Axum handler return types, as tracked in
[utoipa#591](https://github.com/juhaku/utoipa/issues/591).

Add these dependencies to `Cargo.toml`:

```toml
[dependencies]
sebs_utoipa_axum = "0.1"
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

#[derive(serde::Deserialize, utoipa::ToSchema)]
struct NewUser { id: u64 }

#[utoipa::path(post, path = "/users")]
async fn create_user(Json(input): Json<NewUser>) -> Created<Json<User>> {
    Created(Json(User { id: input.id }))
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
Use the same `Json<T>` as the last handler argument to extract the request body
with Axum's usual JSON rejections. Both `response::Json` and `axum::Json` work
inside `Created` or `Accepted`. Use `Accepted(())` for an empty 202.
Implement `response::ResponseContent` for custom body types. JSON schemas are
inlined at the root; register nested referenced types via Utoipa's
`components(schemas(...))` if needed.

## Inference and errors

Default features enable Utoipa's `axum_extras` for request body inference
and experimental `auto_into_responses` **across the dependency graph**. Other annotated handlers returning concrete
types must also implement `utoipa::IntoResponses`. For mixed applications,
set `default-features = false, features = ["axum_extras"]` to keep request
inference and specify e.g. `responses(Created<Json<User>>)`
in the path attribute instead. With inference enabled, `Result<Created<Json<User>>, E>`
works when `E` implements both Axum's `IntoResponse` and Utoipa's `IntoResponses`.
For RFC 9457 errors, use `Result<Json<User>, sebs_problem::Problem<UserError>>`
with the sibling `sebs_problem` crate. Neither library requires the other.
