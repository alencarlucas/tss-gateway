use actix_web::{App, Error, HttpRequest, HttpResponse, HttpServer, web};
use futures_util::StreamExt;
use reqwest::Client;

mod config;
use config::Config;
mod db; // Declare the db module
mod middlewares;
mod utils; // If you have this, ensure it's correctly declared

async fn forward_request(
    req: HttpRequest,
    body: web::Bytes,
    client: web::Data<Client>,
    base_url: web::Data<String>,
) -> Result<HttpResponse, Error> {
    let path_and_query = req
        .uri()
        .path_and_query()
        .map(|pq| pq.as_str())
        .unwrap_or("");
    let target_url = format!("{}{}", base_url.get_ref(), path_and_query);

    let mut request_builder = client.request(req.method().clone(), &target_url);

    for (header_name, header_value) in req.headers().iter() {
        if header_name.as_str().to_lowercase() != "host" {
            println!("{}: {:?}", header_name, header_value);
            request_builder = request_builder.header(header_name, header_value.clone());
        }
    }

    request_builder = request_builder.body(body);

    let res = request_builder.send().await.map_err(|e| {
        eprintln!("Error sending request to target server: {:?}", e);
        actix_web::error::ErrorInternalServerError(format!("Proxy error: {}", e))
    })?;

    let mut response_builder = HttpResponse::build(res.status());

    for (name, value) in res.headers().iter() {
        response_builder.insert_header((name.clone(), value.clone()));
    }

    let body_stream = res.bytes_stream().map(|chunk_result| {
        chunk_result.map_err(|e| {
            eprintln!("Error reading chunk from target response: {:?}", e);
            actix_web::error::ErrorInternalServerError("Error streaming response body")
        })
    });

    Ok(response_builder.streaming(body_stream))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let app_config = Config::from_env();
    let db_pool = sqlx::PgPool::connect(&app_config.database_url)
        .await
        .expect("Failed to create Postgres connection pool");

    // Optional: Run migrations if you are using sqlx-cli
    sqlx::migrate!("./migrations") // Path to your migrations folder
        .run(&db_pool)
        .await
        .expect("Failed to run database migrations");

    let client = Client::new();

    let base_url_for_handler = app_config.base_url.clone();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db_pool.clone())) // Make PgPool available to handlers/middleware
            .app_data(web::Data::new(client.clone()))
            .app_data(web::Data::new(base_url_for_handler.clone()))
            .wrap(middlewares::auth::ApiKeyAuth)
            .default_service(web::route().to(forward_request))
    })
    .bind(&app_config.bind_address())?
    .run()
    .await
}
