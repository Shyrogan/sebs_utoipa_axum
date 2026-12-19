//! Success responses that share their HTTP status with their OpenAPI definition.

use std::collections::BTreeMap;

use axum::{
    Json as AxumJson,
    extract::{FromRequest, Request},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use utoipa::{
    IntoResponses, PartialSchema, ToSchema,
    openapi::{
        ContentBuilder, RefOr,
        response::{Response as ApiResponse, ResponseBuilder},
    },
};

/// Describes the representation returned by an Axum body.
/// Implement this for local body types to support other media types.
pub trait ResponseContent: IntoResponse {
    /// Add the body's media type and schema to the response.
    fn document(response: ResponseBuilder) -> ResponseBuilder;
}

/// JSON request extractor and response with a default status of 200.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Json<T>(pub T);

impl<T, S: Send + Sync> FromRequest<S> for Json<T>
where
    AxumJson<T>: FromRequest<S>,
{
    type Rejection = <AxumJson<T> as FromRequest<S>>::Rejection;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        AxumJson::from_request(req, state)
            .await
            .map(|AxumJson(value)| Self(value))
    }
}

impl<T> IntoResponse for Json<T>
where
    AxumJson<T>: IntoResponse,
{
    fn into_response(self) -> Response {
        AxumJson(self.0).into_response()
    }
}

impl<T> IntoResponses for Json<T>
where
    AxumJson<T>: ResponseContent,
{
    fn responses() -> Responses {
        describe::<AxumJson<T>>(StatusCode::OK)
    }
}

impl<T> ResponseContent for Json<T>
where
    AxumJson<T>: ResponseContent,
{
    fn document(response: ResponseBuilder) -> ResponseBuilder {
        AxumJson::<T>::document(response)
    }
}

impl<T: ToSchema> ResponseContent for AxumJson<T>
where
    AxumJson<T>: IntoResponse,
{
    fn document(response: ResponseBuilder) -> ResponseBuilder {
        response.content(
            "application/json",
            ContentBuilder::new().schema(Some(T::schema())),
        )
    }
}

impl ResponseContent for String {
    fn document(response: ResponseBuilder) -> ResponseBuilder {
        response.content(
            "text/plain",
            ContentBuilder::new().schema(Some(String::schema())),
        )
    }
}

impl ResponseContent for &'static str {
    fn document(response: ResponseBuilder) -> ResponseBuilder {
        String::document(response)
    }
}

impl ResponseContent for () {
    fn document(response: ResponseBuilder) -> ResponseBuilder {
        response
    }
}

type Responses = BTreeMap<String, RefOr<ApiResponse>>;

fn describe<B: ResponseContent>(status: StatusCode) -> Responses {
    let response =
        ResponseBuilder::new().description(status.canonical_reason().unwrap_or("Success"));
    BTreeMap::from([(
        status.as_str().to_owned(),
        B::document(response).build().into(),
    )])
}

macro_rules! success {
    ($name:ident, $status:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct $name<B>(pub B);

        impl<B: IntoResponse> IntoResponse for $name<B> {
            fn into_response(self) -> Response {
                let mut response = self.0.into_response();
                // Json serialization can fail. Don't turn its 500 into a success.
                if response.status().is_success() {
                    *response.status_mut() = StatusCode::$status;
                }
                response
            }
        }

        impl<B: ResponseContent> IntoResponses for $name<B> {
            fn responses() -> Responses {
                describe::<B>(StatusCode::$status)
            }
        }
    };
}

success!(Created, CREATED, "201 Created with a body.");
success!(Accepted, ACCEPTED, "202 Accepted with a body.");

/// 204 No Content. Cannot carry a body.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoContent;

impl IntoResponse for NoContent {
    fn into_response(self) -> Response {
        StatusCode::NO_CONTENT.into_response()
    }
}

impl IntoResponses for NoContent {
    fn responses() -> Responses {
        describe::<()>(StatusCode::NO_CONTENT)
    }
}
