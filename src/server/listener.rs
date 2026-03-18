use std::{collections::HashMap, sync::Arc};

use tokio::{net::TcpListener, sync::Mutex};
use crate::server::connection;

pub async fn run(addr: &str,store:Arc<Mutex<HashMap<String,String>>>,){
    let listner = TcpListener::bind(addr).await.expect("Failed to bind");
    println!("server is running on {}",addr);
    loop {
        let (socket,_)=listner.accept().await.expect("Failed to connect");
        connection::spawn(socket, store.clone());
    }
}