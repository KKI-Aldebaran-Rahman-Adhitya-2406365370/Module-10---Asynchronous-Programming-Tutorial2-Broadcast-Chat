use futures_util::SinkExt;
use futures_util::stream::StreamExt;
use http::Uri;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

#[tokio::main]
async fn main() -> Result<(), tokio_websockets::Error> {
    let (mut ws_stream, _) =
        ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:8080"))
            .connect()
            .await?;

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    loop {
        tokio::select! {
            // Receive text updates sent down from the chat server
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            // Customize signature to the server's metadata message
                            println!("Aldebaran's Computer | From server: {}", text);
                        }
                    }
                    _ => break,
                }
            }
            // Read user terminal inputs asynchronously and forward them to the server
            line_res = stdin.next_line() => {
                match line_res {
                    Ok(Some(line)) => {
                        let trimmed = line.trim().to_string();
                        if !trimmed.is_empty() {
                            ws_stream.send(Message::text(trimmed)).await?;
                        }
                    }
                    _ => break,
                }
            }
        }
    }
    Ok(())
}