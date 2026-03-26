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
    let mut read_buffer = Vec::new();

    loop {
        let bytes_read = match socket.read(&mut buffer).await {
            Ok(0) => return,
            Ok(n) => n,
            Err(_) => return,
        };

        read_buffer.extend_from_slice(&buffer[..bytes_read]);

        while !read_buffer.is_empty() {
            let current_str = String::from_utf8_lossy(&read_buffer);

            if current_str.starts_with('*') {
                if let Some((frame_end_idx, resp_content)) = find_full_resp(&current_str) {
                    let command = parser::parse(&resp_content);
                    let response = execute_command(command, &store).await;

                    if socket.write_all(response.as_bytes()).await.is_err() { return; }
                    
                    read_buffer.drain(..frame_end_idx);
                } else {
                    break; 
                }
            } else {
                if let Some(pos) = current_str.find('\n') {
                    let line = &current_str[..pos];
                    let command = parser::parse(line);
                    let response = execute_command(command, &store).await;

                    if socket.write_all(response.as_bytes()).await.is_err() { return; }
                    
                    read_buffer.drain(..pos + 1);
                } else {
                    break;                 }
            }
        }
    }
}

async fn execute_command(cmd: Command, store: &Arc<Mutex<HashMap<String, String>>>) -> String {
    match cmd {
        Command::Set(k, v) => {
            store.lock().await.insert(k, v);
            "OK\n".to_string()
        }
        Command::Get(k) => {
            let map = store.lock().await;
            map.get(&k).map_or("NULL\n".into(), |v| format!("{}\n", v))
        }
        Command::Invalid => "INVALID COMMAND\n".to_string(),
    }
}

fn find_full_resp(input: &str) -> Option<(usize, String)> {
    let lines: Vec<&str> = input.split_inclusive('\n').collect();
    if lines.is_empty() { return None; }

    let count: usize = lines[0].strip_prefix('*')?
        .trim().parse().ok()?;

    if lines.len() < 1 + (count * 2) {
        return None; 
    }

    let mut normalized = String::new();
    let mut bytes_consumed = 0;

    for i in 0..(1 + count * 2) {
        let line = lines[i].trim_end(); 
        normalized.push_str(line);
        normalized.push_str("\r\n"); 
        bytes_consumed += lines[i].len();
    }

    Some((bytes_consumed, normalized))
}