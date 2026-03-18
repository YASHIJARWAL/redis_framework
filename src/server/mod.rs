use std::{collections::HashMap, sync::Arc};

use tokio::sync::Mutex;

pub mod connection;
pub mod listener;
pub async fn start(addr:&str,store:Arc<Mutex<HashMap<String,String>>>,){
    listener::run(addr,store).await;
}