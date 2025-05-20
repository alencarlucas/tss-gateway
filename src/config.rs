use dotenvy::dotenv;
use std::env;

#[derive(Clone)]
pub struct Config {
    pub base_url: String,
    pub listen_addr: String,
    pub listen_port: String,
}

impl Config {
    pub fn from_env() -> Self {
        dotenv().ok();

        let base_url = env::var("BASE_URL").expect("Missing BASE_URL env var");
        let listen_addr = env::var("LISTEN_ADDR").expect("Missing LISTEN_ADDR env var");
        let listen_port = env::var("LISTEN_PORT").expect("Missing LISTEN_PORT env var");

        Config {
            base_url,
            listen_addr,
            listen_port,
        }
    }

    pub fn bind_address(&self) -> String {
        format!("{}:{}", self.listen_addr, self.listen_port)
    }
}
