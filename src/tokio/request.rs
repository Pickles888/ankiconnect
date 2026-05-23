use reqwest::Client;
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::error::AnkiConnectError;

#[derive(Serialize)]
pub struct AnkiRequest<T> {
    action: String,
    version: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<T>
}

impl<T> AnkiRequest<T> {
    pub fn new(action: &str, version: u8, params: Option<T>) -> Self {
        AnkiRequest {
            action: action.to_string(),
            version,
            params
        }
    }
}

#[derive(Deserialize)]
pub struct AnkiResponse<T> {
    result: Option<T>,
    error: Option<String>
}

pub struct AnkiRequestSender {
    port: u16, 
    client: Client
}

impl AnkiRequestSender {
    pub fn new(port: u16) -> Self {
        AnkiRequestSender { client: Client::new(), port }
    }

    pub async fn send<T, R>(&self, req: impl Into<AnkiRequest<T>>) -> Result<AnkiResponse<R>, AnkiConnectError> 
    where 
        T: Serialize,
        R: DeserializeOwned
    {
        let res = self.client
            .post(format!("http://127.0.0.1:{}", self.port))
            .json(&req.into())
            .send()
            .await?
            .json::<AnkiResponse<R>>()
            .await?;

        Ok(res)
    }
}