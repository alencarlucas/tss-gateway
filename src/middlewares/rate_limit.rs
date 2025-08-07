use actix_web::body::{BoxBody, EitherBody};
use actix_web::{
    Error, HttpResponse,
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
};
use chrono::Utc;
use deadpool_redis::{Pool, redis::AsyncCommands};
use futures_util::future::{LocalBoxFuture, Ready, ok};
use std::rc::Rc;
use std::task::{Context, Poll};

const RATE_LIMIT_SECOND: usize = 10;
const RATE_LIMIT_MINUTE: usize = 200;

pub struct RateLimiter {
    pub redis_pool: Rc<Pool>,
}

impl<S, B> Transform<S, ServiceRequest> for RateLimiter
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B, BoxBody>>;
    type Error = Error;
    type InitError = ();
    type Transform = RateLimiterMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(RateLimiterMiddleware {
            service: Rc::new(service),
            redis_pool: self.redis_pool.clone(),
        })
    }
}

pub struct RateLimiterMiddleware<S> {
    service: Rc<S>,
    redis_pool: Rc<Pool>,
}

impl<S, B> Service<ServiceRequest> for RateLimiterMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B, BoxBody>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();
        let redis_pool = self.redis_pool.clone();

        Box::pin(async move {
            let key = match extract_api_key(req.headers()) {
                Some(k) => k,
                None => {
                    return Ok(req.into_response(
                        HttpResponse::Unauthorized()
                            .body("Missing or invalid API key")
                            .map_into_right_body(),
                    ));
                }
            };

            let mut conn = redis_pool.get().await.map_err(|e| {
                eprintln!("Redis pool error: {:?}", e);
                actix_web::error::ErrorInternalServerError("Redis error")
            })?;

            let now = Utc::now();
            let second_key = format!("ratelimit:{}:second:{}", key, now.timestamp());
            let minute_key = format!("ratelimit:{}:minute:{}", key, now.format("%Y-%m-%dT%H:%M"));

            let second_count: usize = conn.incr(&second_key, 1).await.unwrap_or(0);
            let minute_count: usize = conn.incr(&minute_key, 1).await.unwrap_or(0);

            let _: () = conn.expire(&second_key, 2).await.unwrap_or(());
            let _: () = conn.expire(&minute_key, 65).await.unwrap_or(());

            if second_count > RATE_LIMIT_SECOND {
                return Ok(req.into_response(
                    HttpResponse::TooManyRequests()
                        .body("Rate limit exceeded (per second)")
                        .map_into_right_body(),
                ));
            }

            if minute_count > RATE_LIMIT_MINUTE {
                return Ok(req.into_response(
                    HttpResponse::TooManyRequests()
                        .body("Rate limit exceeded (per minute)")
                        .map_into_right_body(),
                ));
            }

            let fut = service.call(req);
            fut.await.map(|res| res.map_into_left_body())
        })
    }
}

fn extract_api_key(headers: &actix_web::http::header::HeaderMap) -> Option<String> {
    headers
        .get("Authorization")?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")?
        .trim()
        .to_owned()
        .into()
}
