//! What of the answer of the `POST` is kept is bounded.

use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::{TcpListener, TcpStream};

use super::{BODY_MAX, Started, read_run_id};

const HEAD: &[u8] = b"HTTP/1.1 202 Accepted\r\nTransfer-Encoding: chunked\r\n\r\n";

/// Reads the answer whose chunked body begins with `body` and then stays open: the identifier
/// of the run, or `Err` when the read was still going after half of the time it may take.
async fn read(body: Vec<u8>) -> Result<Option<String>, tokio::time::error::Elapsed> {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let api = tokio::spawn(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        // The reader may close before everything is written.
        let _ = stream.write_all(&body).await;
        tokio::time::sleep(Duration::from_secs(10)).await;
        drop(stream);
    });
    let stream = TcpStream::connect(address).await.unwrap();
    let started = Started {
        stream,
        read: HEAD.to_vec(),
    };
    let answered = tokio::time::timeout(Duration::from_secs(1), read_run_id(started)).await;
    api.abort();
    answered
}

#[tokio::test]
async fn a_chunk_that_says_more_than_the_bound_ends_the_read() {
    let mut body = b"7fffffff\r\n".to_vec();
    body.resize(body.len() + 8 * BODY_MAX, b'x');
    assert_eq!(read(body).await.expect("given up at once"), None);
}

#[tokio::test]
async fn the_largest_chunk_size_there_is_ends_the_read() {
    let body = b"ffffffffffffffff\r\nxx".to_vec();
    assert_eq!(read(body).await.expect("given up at once"), None);
}

#[tokio::test]
async fn a_size_line_with_no_end_ends_the_read() {
    let body = vec![b'0'; 8 * BODY_MAX];
    assert_eq!(read(body).await.expect("given up at once"), None);
}

#[tokio::test]
async fn a_small_chunked_answer_is_still_read() {
    let run = "run_0123456789abcdef0123456789abcdef";
    let json = format!("{{\"run_id\":\"{run}\"}}");
    let body = format!("{:x}\r\n{json}\r\n0\r\n\r\n", json.len()).into_bytes();
    assert_eq!(read(body).await.unwrap().as_deref(), Some(run));
}
