use thiserror::Error;

#[derive(Error, Debug)]
pub enum AnkiConnectError {
    #[error("Error sending request to AnkiConnect: {0}")]
    RequestError(#[from] reqwest::Error)
}