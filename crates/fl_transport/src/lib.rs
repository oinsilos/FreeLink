use hbb_common::tcp::FramedStream;
use std::{io, net::SocketAddr, time::Duration};
use tokio::{net::TcpStream, time::timeout};

pub struct Connection {
    stream: FramedStream,
}

impl Connection {
    pub async fn connect(address: SocketAddr, deadline: Duration) -> io::Result<Self> {
        let stream = timeout(deadline, TcpStream::connect(address))
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))??;
        Self::from_stream(stream)
    }

    pub fn from_stream(stream: TcpStream) -> io::Result<Self> {
        let address = stream.local_addr()?;
        Ok(Self {
            stream: FramedStream::from(stream, address),
        })
    }

    pub async fn send(&mut self, payload: Vec<u8>) -> io::Result<()> {
        self.stream
            .send_raw(payload)
            .await
            .map_err(io::Error::other)
    }

    pub async fn receive(&mut self, deadline: Duration) -> io::Result<Option<Vec<u8>>> {
        timeout(deadline, self.stream.next())
            .await
            .map_err(|_| io::Error::from(io::ErrorKind::TimedOut))?
            .transpose()
            .map(|payload| payload.map(|bytes| bytes.to_vec()))
    }

    pub fn close(self) {
        drop(self);
    }
}
