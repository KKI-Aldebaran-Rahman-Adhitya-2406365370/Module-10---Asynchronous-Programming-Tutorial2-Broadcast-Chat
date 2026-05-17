use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use std::error::Error;
use std::net::SocketAddr;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast::{Sender, channel};
use tokio_websockets::{Message, ServerBuilder, WebSocketStream};

async fn handle_connection(
    addr: SocketAddr,
    mut ws_stream: WebSocketStream<TcpStream>,
    bcast_tx: Sender<String>,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    // Send initial welcome message to the newly connected client
    ws_stream.send(Message::text("Welcome to chat! Type a message".to_string())).await?;

    // Subscribe to the global server broadcast channel to receive messages from other clients
    let mut bcast_rx = bcast_tx.subscribe();

    loop {
        tokio::select! {
            // Handle incoming messages sent from THIS client to the server
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            println!("From client {} {:?}", addr, text);
                            // Broadcast the message globally to all subscribers
                            let _ = bcast_tx.send(format!("{}: {}", addr, text));
                        }
                    }
                    // Handle client disconnection or stream errors gracefully
                    _ => break,
                }
            }
            // Handle global broadcast messages that need to be sent out to THIS client
            msg = bcast_rx.recv() => {
                match msg {
                    Ok(text) => {
                        ws_stream.send(Message::text(text)).await?;
                    }
                    _ => break,
                }
            }
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (bcast_tx, _) = channel(16);

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("listening on port 8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("New connection from {addr:?}");
        let bcast_tx = bcast_tx.clone();
        tokio::spawn(async move {
            // Wrap the raw TCP stream into a websocket.
            if let Ok((_req, ws_stream)) = ServerBuilder::new().accept(socket).await {
                let _ = handle_connection(addr, ws_stream, bcast_tx).await;
            }
        });
    }
}