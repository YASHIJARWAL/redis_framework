use std::{collections::HashMap, sync::Arc};
use tokio::sync::Mutex;

mod server;
mod handler;
mod commands;
mod protocol;

#[tokio::main]
async fn main() {
    let store= Arc::new(Mutex::new(HashMap::new()));
    server::start("127.0.0.1:6369",store).await;
}
