use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct Config {
    pub base_url: String,
    pub listen_addr: String,
    pub listen_port: String,
    pub database_url: String,
    pub redis_url: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv().ok();

        let base_url = env::var("BASE_URL").expect("Missing BASE_URL env var");
        let listen_addr = env::var("LISTEN_ADDR").expect("Missing LISTEN_ADDR env var");
        let listen_port = env::var("LISTEN_PORT").expect("Missing LISTEN_PORT env var");
        let database_url = env::var("DATABASE_URL").expect("Missing DATABASE_URL env var");
        let redis_url = env::var("REDIS_URL").expect("Missing REDIS_URL env var");

        Config {
            base_url,
            listen_addr,
            listen_port,
            database_url,
            redis_url,
        }
    }

    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.listen_addr, self.listen_port)
    }
}
