use crate::tokio::request::{AnkiRequestSender};

pub struct AnkiClient {
    sender: Arc<AnkiRequestSender>
}

impl AnkiClient {
    pub async fn new(port: u16) -> Self {
        let sender = AnkiRequestSender::new(port);

        sender.send::<(), u8>(AnkiRequest::new());

        AnkiClient { sender: AnkiRequestSender::new(port) }
    }

    pub async fn default() {

    }

    pub fn default() {}

    pub fn send() -> RequestBuilder {
        
    }
}