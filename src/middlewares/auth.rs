use crate::{db::api_key_store, utils::crypto::hash_api_key};
use actix_web::{
    Error, HttpRequest, HttpResponse,
    body::{BoxBody, EitherBody},
    dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready},
    web,
};
use futures_util::future::{LocalBoxFuture, Ready, ok};
use sqlx::PgPool;
use std::rc::Rc;

const AUTH_HEADER: &str = "Authorization";
const BEARER_PREFIX: &str = "Bearer ";

type MiddlewareResponse<B> = ServiceResponse<EitherBody<B, BoxBody>>;

async fn validate_api_key(req: &HttpRequest, pool: &PgPool) -> Result<(), HttpResponse> {
    let bearer_token = extract_bearer_token(req)?;
    let hashed_key = hash_api_key(&bearer_token);

    let key_details = api_key_store::get_api_key(pool, hashed_key.clone())
        .await
        .map_err(|err| match err {
            sqlx::Error::RowNotFound => HttpResponse::Unauthorized().body("API Key not found."),
            _ => {
                eprintln!("DB error for key {}: {:?}", hashed_key, err);
                HttpResponse::InternalServerError().body("Failed to validate API key.")
            }
        })?;

    if key_details.hashed_api_key == hashed_key {
        Ok(())
    } else {
        Err(HttpResponse::Unauthorized().body("Invalid API Key."))
    }
}

fn extract_bearer_token(req: &HttpRequest) -> Result<String, HttpResponse> {
    let header = req
        .headers()
        .get(AUTH_HEADER)
        .ok_or_else(|| HttpResponse::Unauthorized().body("Missing Authorization header."))?;

    let header_str = header
        .to_str()
        .map_err(|_| HttpResponse::Unauthorized().body("Invalid header encoding."))?;

    if let Some(token) = header_str.strip_prefix(BEARER_PREFIX) {
        Ok(token.trim().to_string())
    } else {
        Err(HttpResponse::Unauthorized().body("Expected Bearer token."))
    }
}

pub struct ApiKeyAuth;

impl<S, B> Transform<S, ServiceRequest> for ApiKeyAuth
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = MiddlewareResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = ApiKeyAuthMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(ApiKeyAuthMiddleware {
            service: Rc::new(service),
        })
    }
}

pub struct ApiKeyAuthMiddleware<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for ApiKeyAuthMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = MiddlewareResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let srv = self.service.clone();

        Box::pin(async move {
            let pool = req
                .app_data::<web::Data<PgPool>>()
                .map(|data| data.get_ref())
                .ok_or_else(|| {
                    eprintln!("Missing PgPool in app data.");
                    actix_web::error::ErrorInternalServerError("Server misconfigured.")
                })?;

            match validate_api_key(req.request(), pool).await {
                Ok(()) => srv.call(req).await.map(|res| res.map_into_left_body()),
                Err(error_response) => Ok(req.into_response(error_response).map_into_right_body()),
            }
        })
    }
}
