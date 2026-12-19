use std::{
    net::{SocketAddr, TcpStream},
    time::Duration,
};

use crate::{Transport, TransportError};
use tokio_tungstenite::tungstenite::{Message, WebSocket, client};
use url::Url;

pub struct WebSocketTransport {
    socket: WebSocket<TcpStream>,
}

impl WebSocketTransport {
    pub async fn connect_loopback(
        address: SocketAddr,
        deadline: Duration,
    ) -> Result<Self, TransportError> {
        if !address.ip().is_loopback() {
            return Err(TransportError::NonLoopback);
        }
        let url = format!("ws://{address}/v1/session");
        tokio::task::spawn_blocking(move || Self::connect_blocking(&url, address, deadline))
            .await
            .map_err(|_| TransportError::Closed)?
    }

    pub async fn connect_url(url: &str, deadline: Duration) -> Result<Self, TransportError> {
        let parsed = Url::parse(url).map_err(|_| TransportError::Closed)?;
        let host = parsed.host_str().ok_or(TransportError::Closed)?;
        if parsed.scheme() != "ws"
            || !(host == "localhost"
                || host
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback()))
        {
            return Err(TransportError::NonLoopback);
        }
        let port = parsed.port().unwrap_or(80);
        let address = format!("{host}:{port}")
            .parse()
            .map_err(|_| TransportError::Closed)?;
        let url = url.to_owned();
        tokio::task::spawn_blocking(move || Self::connect_blocking(&url, address, deadline))
            .await
            .map_err(|_| TransportError::Closed)?
    }

    fn connect_blocking(
        url: &str,
        address: SocketAddr,
        deadline: Duration,
    ) -> Result<Self, TransportError> {
        let stream =
            TcpStream::connect_timeout(&address, deadline).map_err(|_| TransportError::Closed)?;
        stream
            .set_read_timeout(Some(deadline))
            .map_err(|_| TransportError::Closed)?;
        stream
            .set_write_timeout(Some(deadline))
            .map_err(|_| TransportError::Closed)?;
        let (socket, _) = client(url, stream).map_err(|_| TransportError::Closed)?;
        Ok(Self { socket })
    }
}

impl Transport for WebSocketTransport {
    fn send_text(&mut self, text: String) -> Result<(), TransportError> {
        self.socket
            .send(Message::Text(text.into()))
            .map_err(|_| TransportError::Closed)
    }

    fn recv(&mut self, _deadline: Duration) -> Result<Option<String>, TransportError> {
        match self.socket.read().map_err(|_| TransportError::Closed)? {
            Message::Text(text) => Ok(Some(text.to_string())),
            Message::Close(_) => Ok(None),
            _ => Err(TransportError::Closed),
        }
    }

    fn close(&mut self) {
        let _ = self.socket.close(None);
    }
}
