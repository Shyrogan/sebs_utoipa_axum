---
name: sebs-utoipa-axum
description: Use when writing or reviewing Rust Axum handlers that use sebs_utoipa_axum to keep HTTP success responses and Utoipa OpenAPI docs in sync.
---

Use the handler's return type as the source of truth. With default features, omit `responses(...)` from `#[utoipa::path]`.

```rust
use axum::Json as RequestJson;
use sebs_utoipa_axum::response::{Created, Json};

#[utoipa::path(post, path = "/users")]
async fn create_user(RequestJson(input): RequestJson<NewUser>) -> Created<Json<User>> {
    Created(Json(save_user(input).await))
}
```

- **200:** return `Json<T>` directly. Use the library's `Json` for responses, not `axum::Json`. Derive `serde::Serialize` and `utoipa::ToSchema` on `T`.
- **201:** `Created(Json(value))`.
- **202:** `Accepted(Json(job))` or `Accepted(())` for an empty body.
- **204:** return `NoContent` without a body.
- For fallible handlers use `Result<Success, E>`. Keep errors separate; `E` must implement Axum's `IntoResponse` and Utoipa's `IntoResponses` for inference.

If Utoipa's `auto_into_responses` is disabled, declare the same type explicitly, e.g. `responses(Created<Json<User>>)`. Check both the actual HTTP response and the generated OpenAPI operation when changing a handler.
