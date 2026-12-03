//! Async Bitcoin P2P transport, handshake, and outbound peer mesh.
use std::{io, net::SocketAddr, time::{SystemTime, UNIX_EPOCH}};
use tokio::{io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt}, net::TcpStream};
use crate::wire::{WireError, WireMessage};

#[derive(Debug)]
pub enum P2pError {
    Io(io::Error),
    Wire(WireError),
    Handshake(&'static str),
}
impl From<io::Error> for P2pError { fn from(value: io::Error) -> Self { Self::Io(value) } }
impl From<WireError> for P2pError { fn from(value: WireError) -> Self { Self::Wire(value) } }

pub async fn read_message<R: AsyncRead + Unpin>(
    reader: &mut R, expected_magic: [u8; 4],
) -> Result<WireMessage, P2pError> {
    let mut header = [0u8; WireMessage::HEADER_LEN];
    reader.read_exact(&mut header).await?;
    if header[..4] != expected_magic { return Err(P2pError::Wire(WireError::BadMagic)); }
    let payload_len = u32::from_le_bytes(header[16..20].try_into().unwrap()) as usize;
    if payload_len > WireMessage::MAX_PAYLOAD {
        return Err(P2pError::Wire(WireError::PayloadTooLarge));
    }
    let mut frame = Vec::with_capacity(WireMessage::HEADER_LEN + payload_len);
    frame.extend_from_slice(&header);
    frame.resize(WireMessage::HEADER_LEN + payload_len, 0);
    reader.read_exact(&mut frame[WireMessage::HEADER_LEN..]).await?;
    Ok(WireMessage::decode(&frame, expected_magic)?)
}

pub async fn write_message<W: AsyncWrite + Unpin>(
    writer: &mut W, message: &WireMessage,
) -> Result<(), P2pError> {
    writer.write_all(&message.encode()?).await?;
    writer.flush().await?;
    Ok(())
}

fn version_payload(local_version: i32, nonce: u64) -> Vec<u8> {
    let mut p = Vec::with_capacity(86);
    p.extend_from_slice(&local_version.to_le_bytes());
    p.extend_from_slice(&0u64.to_le_bytes());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    p.extend_from_slice(&now.to_le_bytes());
    p.extend_from_slice(&0u64.to_le_bytes());
    p.extend_from_slice(&[0u8; 16]);
    p.extend_from_slice(&0u16.to_be_bytes());
    p.extend_from_slice(&0u64.to_le_bytes());
    p.extend_from_slice(&[0u8; 16]);
    p.extend_from_slice(&0u16.to_be_bytes());
    p.extend_from_slice(&nonce.to_le_bytes());
    p.push(0);
    p.extend_from_slice(&0i32.to_le_bytes());
    p.push(0);
    p
}

pub async fn handshake(
    stream: &mut TcpStream, magic: [u8; 4], local_version: i32, nonce: u64,
) -> Result<(), P2pError> {
    write_message(stream, &WireMessage {
        magic, command: "version".into(), payload: version_payload(local_version, nonce),
    }).await?;
    let mut got_version = false;
    let mut got_verack = false;
    while !(got_version && got_verack) {
        let message = read_message(stream, magic).await?;
        match message.command.as_str() {
            "version" => {
                if got_version { return Err(P2pError::Handshake("duplicate version")); }
                if message.payload.len() < 46 { return Err(P2pError::Handshake("short version payload")); }
                got_version = true;
                write_message(stream, &WireMessage { magic, command: "verack".into(), payload: vec![] }).await?;
            }
            "verack" => {
                if !message.payload.is_empty() { return Err(P2pError::Handshake("verack payload must be empty")); }
                got_verack = true;
            }
            _ => {}
        }
    }
    Ok(())
}

pub async fn connect_peer(
    address: SocketAddr, magic: [u8; 4], local_version: i32, nonce: u64,
) -> Result<TcpStream, P2pError> {
    let mut stream = TcpStream::connect(address).await?;
    handshake(&mut stream, magic, local_version, nonce).await?;
    Ok(stream)
}

/// Maintains authenticated TCP peer sessions and relays outbound messages to
/// every connected peer. Inbound message dispatch and chain-sync policy are
/// intentionally owned by the node/session layer.
#[derive(Default)]
pub struct PeerMesh {
    peers: Vec<TcpStream>,
    magic: [u8; 4],
}

impl PeerMesh {
    pub fn new(magic: [u8; 4]) -> Self { Self { peers: Vec::new(), magic } }
    pub fn peer_count(&self) -> usize { self.peers.len() }

    pub async fn connect(
        &mut self, address: SocketAddr, local_version: i32, nonce: u64,
    ) -> Result<(), P2pError> {
        let stream = connect_peer(address, self.magic, local_version, nonce).await?;
        self.peers.push(stream);
        Ok(())
    }

    pub async fn broadcast(&mut self, command: &str, payload: &[u8]) -> usize {
        let mut delivered = 0;
        let mut index = 0;
        while index < self.peers.len() {
            let message = WireMessage { magic: self.magic, command: command.to_owned(), payload: payload.to_vec() };
            if write_message(&mut self.peers[index], &message).await.is_ok() {
                delivered += 1;
                index += 1;
            } else {
                self.peers.swap_remove(index);
            }
        }
        delivered
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{net::TcpListener, task};

    #[tokio::test]
    async fn two_local_peers_complete_version_verack_handshake() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let magic = [0xfa, 0xbf, 0xb5, 0xda];
        let server = task::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            handshake(&mut stream, magic, 70_016, 2).await.unwrap();
        });
        let mut client = TcpStream::connect(addr).await.unwrap();
        handshake(&mut client, magic, 70_016, 1).await.unwrap();
        server.await.unwrap();
    }
}
