use tokio::net::TcpStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::protocol::parser;
use crate::commands::Command;

pub async fn handle(
    mut socket: TcpStream,
    store: Arc<Mutex<HashMap<String, String>>>,
) {
    let mut buffer = [0; 1024];

    loop {
        let bytes_read = match socket.read(&mut buffer).await {
            Ok(0) => return,
            Ok(n) => n,
            Err(_) => return,
        };

        let input_string = String::from_utf8_lossy(&buffer[..bytes_read]);

        println!("received: {}", input_string);

        // 🔹 Parse input into command
        let command = parser::parse(&input_string);

        // 🔹 Execute command
        let response = match command {
            Command::Set(key, value) => {
                let mut map = store.lock().await;
                map.insert(key, value);
                "OK\n".to_string()
            }

            Command::Get(key) => {
                let map = store.lock().await;
                match map.get(&key) {
                    Some(val) => format!("{}\n", val),
                    None => "NULL\n".to_string(),
                }
            }

            Command::Invalid => "INVALID COMMAND\n".to_string(),
        };

        // 🔹 Send response
        if socket.write_all(response.as_bytes()).await.is_err() {
            return;
        }
    }
}