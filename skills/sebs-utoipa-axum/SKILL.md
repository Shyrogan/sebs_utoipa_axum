---
name: sebs-utoipa-axum
description: Use when adding or reviewing Rust Axum endpoints with sebs_utoipa_axum, including request extraction, success and error responses, and Utoipa OpenAPI route registration.
---

Use one `Json` import from `sebs_utoipa_axum::response` for both input and output. Let Utoipa infer the request body from `Json<T>` and the responses from the return type. With default features, omit both `request_body` and `responses(...)` from `#[utoipa::path]`.

```rust
use sebs_utoipa_axum::response::{Created, Json};
use utoipa_axum::{router::OpenApiRouter, routes};

#[derive(serde::Deserialize, utoipa::ToSchema)]
struct NewUser {
    name: String,
}

#[derive(serde::Serialize, utoipa::ToSchema)]
struct User {
    id: u64,
    name: String,
}

#[utoipa::path(post, path = "/users")]
async fn create_user(Json(input): Json<NewUser>) -> Created<Json<User>> {
    // Replace this example with the application's insert operation.
    let user = User { id: 1, name: input.name };
    Created(Json(user))
}

fn router() -> OpenApiRouter {
    OpenApiRouter::new().routes(routes!(create_user))
}
```

- Extract JSON **last**, after `State`, `Path`, or `Query`. Keep the extractor named `Json` so Utoipa recognizes it. If the generated request body is missing, check that `axum_extras` is enabled before adding annotations.
- Choose the success type by HTTP status: **200** `Json<T>`, **201** `Created<Json<T>>`, **202** `Accepted<Json<T>>` or `Accepted<()>`, **204** `NoContent` (no body).
- For fallible operations, return `Result<Created<Json<User>>, E>`, propagate errors with `?`, and wrap success in `Ok(Created(Json(user)))`. Use the application's error type, e.g. `sebs_problem::Problem<UserError>`. Inference requires `E` to implement Axum's `IntoResponse` and Utoipa's `IntoResponses`.
- If `auto_into_responses` is disabled, declare responses explicitly, e.g. `responses(Created<Json<User>>)` for the example above. Include documented errors for fallible handlers.
- Register the handler on the existing `OpenApiRouter` with `.routes(routes!(create_user))`. Check the generated `requestBody` schema as well as the response status, content type, and schema. Test valid input and rejection of malformed JSON. Check that nested schema references resolve.
