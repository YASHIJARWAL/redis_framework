use std::{collections::HashMap, sync::Arc};

use tokio::{net::TcpStream, sync::Mutex};
use crate::handler::handler::handle;

pub fn spawn(socket : TcpStream,store:Arc<Mutex<HashMap<String,String>>>){
    tokio::spawn(async move{
        handle(socket,store).await;
    });
}