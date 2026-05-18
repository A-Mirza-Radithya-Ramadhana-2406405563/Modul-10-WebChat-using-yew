use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;
use tokio::sync::broadcast::{Sender, channel};
use tokio_websockets::{Message, ServerBuilder, WebSocketStream};

type Users = Arc<Mutex<HashMap<SocketAddr, String>>>;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum MessageType {
    Users,
    Register,
    Message,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MessageType,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Debug, Serialize)]
struct MessageData {
    from: String,
    message: String,
}

async fn broadcast_users(
    users: &Users,
    bcast_tx: &Sender<String>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut user_list = users.lock().await.values().cloned().collect::<Vec<_>>();
    user_list.sort();

    let response = WebSocketMessage {
        message_type: MessageType::Users,
        data_array: Some(user_list),
        data: None,
    };

    bcast_tx.send(serde_json::to_string(&response)?)?;
    Ok(())
}

async fn handle_connection(
    addr: SocketAddr,
    mut ws_stream: WebSocketStream<TcpStream>,
    bcast_tx: Sender<String>,
    users: Users,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut bcast_rx = bcast_tx.subscribe();

    loop {
        tokio::select! {
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            let request = serde_json::from_str::<WebSocketMessage>(text)?;
                            match request.message_type {
                                MessageType::Register => {
                                    if let Some(username) = request.data {
                                        println!("{addr:?} registered as {username}");
                                        users.lock().await.insert(addr, username);
                                        broadcast_users(&users, &bcast_tx).await?;
                                    }
                                }
                                MessageType::Message => {
                                    if let Some(message) = request.data {
                                        let username = users
                                            .lock()
                                            .await
                                            .get(&addr)
                                            .cloned()
                                            .unwrap_or_else(|| addr.to_string());
                                        let message_data = MessageData {
                                            from: username,
                                            message,
                                        };
                                        let response = WebSocketMessage {
                                            message_type: MessageType::Message,
                                            data_array: None,
                                            data: Some(serde_json::to_string(&message_data)?),
                                        };

                                        bcast_tx.send(serde_json::to_string(&response)?)?;
                                    }
                                }
                                MessageType::Users => {}
                            }
                        }
                    }
                    Some(Err(err)) => return Err(err.into()),
                    None => break,
                }
            }
            msg = bcast_rx.recv() => {
                ws_stream.send(Message::text(msg?)).await?;
            }
        }
    }

    users.lock().await.remove(&addr);
    broadcast_users(&users, &bcast_tx).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (bcast_tx, _) = channel(16);
    let users = Arc::new(Mutex::new(HashMap::new()));

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("listening on port 8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("New connection from {addr:?}");
        let bcast_tx = bcast_tx.clone();
        let users = users.clone();
        tokio::spawn(async move {
            let (_req, ws_stream) = ServerBuilder::new().accept(socket).await?;

            handle_connection(addr, ws_stream, bcast_tx, users).await
        });
    }
}
