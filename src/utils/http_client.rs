use reqwest::Client;

pub struct HttpClient {}

impl HttpClient {
    pub fn new() -> Client {
        Client::new()
    }
}
