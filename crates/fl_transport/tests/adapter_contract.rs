use fl_transport::Connection;
use std::{io::ErrorKind, time::Duration};
use tokio::net::{TcpListener, TcpStream};

async fn pair() -> (Connection, Connection) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (client, accepted) = tokio::join!(
        Connection::connect(address, Duration::from_secs(2)),
        listener.accept()
    );
    let (stream, _) = accepted.unwrap();
    (client.unwrap(), Connection::from_stream(stream).unwrap())
}

#[tokio::test]
async fn preserves_multiple_frames_in_both_directions() {
    let (mut client, mut server) = pair().await;
    for payload in [vec![], b"freelink".to_vec(), vec![42; 65536]] {
        client.send(payload.clone()).await.unwrap();
        assert_eq!(
            server.receive(Duration::from_secs(2)).await.unwrap(),
            Some(payload.clone())
        );
        server.send(payload.clone()).await.unwrap();
        assert_eq!(
            client.receive(Duration::from_secs(2)).await.unwrap(),
            Some(payload)
        );
    }
}

#[tokio::test]
async fn peer_close_is_reported_as_end_of_stream() {
    let (client, mut server) = pair().await;
    client.close();
    assert_eq!(server.receive(Duration::from_secs(2)).await.unwrap(), None);
}

#[tokio::test]
async fn idle_receive_times_out_and_can_resume() {
    let (mut client, mut server) = pair().await;
    let error = server.receive(Duration::from_millis(20)).await.unwrap_err();
    assert_eq!(error.kind(), ErrorKind::TimedOut);
    client.send(b"after-timeout".to_vec()).await.unwrap();
    assert_eq!(
        server.receive(Duration::from_secs(2)).await.unwrap(),
        Some(b"after-timeout".to_vec())
    );
}

#[tokio::test]
async fn cancelling_receive_keeps_connection_usable() {
    let (mut client, mut server) = pair().await;
    tokio::select! {
        biased;
        result = server.receive(Duration::from_secs(2)) => panic!("unexpected receive: {result:?}"),
        _ = tokio::task::yield_now() => {}
    }
    client.send(b"after-cancel".to_vec()).await.unwrap();
    assert_eq!(
        server.receive(Duration::from_secs(2)).await.unwrap(),
        Some(b"after-cancel".to_vec())
    );
}

#[tokio::test]
async fn interoperates_with_upstream_framed_stream() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let (client, accepted) = tokio::join!(TcpStream::connect(address), listener.accept());
    let client = client.unwrap();
    let local_address = client.local_addr().unwrap();
    let mut upstream = hbb_common::tcp::FramedStream::from(client, local_address);
    let mut server = Connection::from_stream(accepted.unwrap().0).unwrap();
    upstream.send_raw(b"upstream".to_vec()).await.unwrap();
    assert_eq!(
        server.receive(Duration::from_secs(2)).await.unwrap(),
        Some(b"upstream".to_vec())
    );
    server.send(b"freelink".to_vec()).await.unwrap();
    assert_eq!(
        upstream.next().await.unwrap().unwrap().as_ref(),
        b"freelink"
    );
}
