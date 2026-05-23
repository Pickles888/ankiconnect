#[cfg(feature = "tokio")]
pub mod tokio;

#[cfg(feature = "sync")]
pub mod sync;

pub mod error;

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "tokio")]
    #[tokio::test]
    pub async fn setup_anki() {
        AnkiClient::new()
    }
}