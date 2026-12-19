use fl_transport::Connection;
use std::{io::ErrorKind, time::Duration};
use tokio::{
    io::AsyncWriteExt,
    net::{TcpListener, TcpStream},
};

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
async fn partial_frame_survives_receive_timeout() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut sender = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let mut receiver = Connection::from_stream(listener.accept().await.unwrap().0).unwrap();
    sender.write_all(&[12, b'a']).await.unwrap();
    assert_eq!(
        receiver
            .receive(Duration::from_millis(20))
            .await
            .unwrap_err()
            .kind(),
        ErrorKind::TimedOut
    );
    sender.write_all(b"bc").await.unwrap();
    assert_eq!(
        receiver.receive(Duration::from_secs(2)).await.unwrap(),
        Some(b"abc".to_vec())
    );
}

#[tokio::test]
async fn partial_frame_survives_receive_cancellation() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut sender = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let mut receiver = Connection::from_stream(listener.accept().await.unwrap().0).unwrap();
    sender.write_all(&[12, b'a']).await.unwrap();
    tokio::select! {
        biased;
        result = receiver.receive(Duration::from_secs(2)) => panic!("unexpected receive: {result:?}"),
        _ = tokio::time::sleep(Duration::from_millis(20)) => {}
    }
    sender.write_all(b"bc").await.unwrap();
    assert_eq!(
        receiver.receive(Duration::from_secs(2)).await.unwrap(),
        Some(b"abc".to_vec())
    );
}

#[tokio::test]
async fn truncated_frame_is_not_reported_as_clean_close() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let mut sender = TcpStream::connect(listener.local_addr().unwrap())
        .await
        .unwrap();
    let mut receiver = Connection::from_stream(listener.accept().await.unwrap().0).unwrap();
    sender.write_all(&[12, b'a']).await.unwrap();
    drop(sender);
    assert!(receiver.receive(Duration::from_secs(2)).await.is_err());
}

#[tokio::test]
async fn refused_connection_returns_error() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    assert!(
        Connection::connect(address, Duration::from_secs(2))
            .await
            .is_err()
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
