//! Async Bitcoin P2P transport, version/verack handshake, and outbound mesh.
use std::{io, net::SocketAddr, time::{SystemTime, UNIX_EPOCH}};
use tokio::{io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt}, net::TcpStream};
use crate::wire::{WireError, WireMessage};

#[derive(Debug)]
pub enum P2pError { Io(io::Error), Wire(WireError), Handshake(&'static str), UnsupportedProtocolVersion(i32), SelfConnection }
impl From<io::Error> for P2pError { fn from(v: io::Error) -> Self { Self::Io(v) } }
impl From<WireError> for P2pError { fn from(v: WireError) -> Self { Self::Wire(v) } }

pub async fn read_message<R: AsyncRead + Unpin>(r: &mut R, magic: [u8;4]) -> Result<WireMessage,P2pError> {
    let mut header = [0u8;24]; r.read_exact(&mut header).await?;
    if header[..4] != magic { return Err(P2pError::Wire(WireError::BadMagic)); }
    let len = u32::from_le_bytes(header[16..20].try_into().unwrap()) as usize;
    if len > WireMessage::MAX_PAYLOAD { return Err(P2pError::Wire(WireError::PayloadTooLarge)); }
    let mut frame = Vec::with_capacity(24+len); frame.extend_from_slice(&header); frame.resize(24+len,0);
    r.read_exact(&mut frame[24..]).await?;
    Ok(WireMessage::decode(&frame,magic)?)
}
pub async fn write_message<W: AsyncWrite + Unpin>(w: &mut W, msg: &WireMessage) -> Result<(),P2pError> {
    w.write_all(&msg.encode()?).await?; w.flush().await?; Ok(())
}
fn version_payload(version: i32, nonce: u64) -> Vec<u8> {
    let mut p=Vec::with_capacity(86);
    p.extend_from_slice(&version.to_le_bytes()); p.extend_from_slice(&0u64.to_le_bytes());
    let now=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    p.extend_from_slice(&now.to_le_bytes()); p.extend_from_slice(&0u64.to_le_bytes());
    p.extend_from_slice(&[0u8;16]); p.extend_from_slice(&0u16.to_be_bytes());
    p.extend_from_slice(&0u64.to_le_bytes()); p.extend_from_slice(&[0u8;16]);
    p.extend_from_slice(&0u16.to_be_bytes()); p.extend_from_slice(&nonce.to_le_bytes());
    p.push(0); p.extend_from_slice(&0i32.to_le_bytes()); p.push(0); p
}
pub async fn handshake(stream: &mut TcpStream, magic: [u8;4], version: i32, nonce: u64) -> Result<(),P2pError> {
    write_message(stream,&WireMessage{magic,command:"version".into(),payload:version_payload(version,nonce)}).await?;
    let(mut got_version,mut got_verack)=(false,false);
    while !(got_version&&got_verack) {
        let m=read_message(stream,magic).await?;
        match m.command.as_str() {
            "version" => {
                if got_version { return Err(P2pError::Handshake("duplicate version")); }
                if m.payload.len()<85 { return Err(P2pError::Handshake("short version payload")); }
                let remote_version = i32::from_le_bytes(m.payload[0..4].try_into().unwrap());
                if remote_version < 70001 { return Err(P2pError::UnsupportedProtocolVersion(remote_version)); }
                let remote_nonce = u64::from_le_bytes(m.payload[72..80].try_into().unwrap());
                if remote_nonce == nonce { return Err(P2pError::SelfConnection); }
                got_version=true;
                write_message(stream,&WireMessage{magic,command:"verack".into(),payload:vec![]}).await?;
            }
            "verack" => {
                if !got_version { return Err(P2pError::Handshake("verack received before version")); }
                if !m.payload.is_empty(){return Err(P2pError::Handshake("verack payload must be empty"));}
                if got_verack { return Err(P2pError::Handshake("duplicate verack")); }
                got_verack=true;
            }
            _ => {}
        }
    }
    Ok(())
}
pub async fn connect_peer(addr: SocketAddr, magic: [u8;4], version: i32, nonce: u64) -> Result<TcpStream,P2pError> {
    let mut s=TcpStream::connect(addr).await?; handshake(&mut s,magic,version,nonce).await?; Ok(s)
}

#[derive(Default)]
pub struct PeerMesh { peers: Vec<TcpStream>, magic: [u8;4] }
impl PeerMesh {
    pub fn new(magic:[u8;4])->Self{Self{peers:Vec::new(),magic}}
    pub fn peer_count(&self)->usize{self.peers.len()}
    pub async fn connect(&mut self,addr:SocketAddr,version:i32,nonce:u64)->Result<(),P2pError>{
        self.peers.push(connect_peer(addr,self.magic,version,nonce).await?); Ok(())
    }
    pub async fn broadcast(&mut self,command:&str,payload:&[u8])->usize{
        let mut delivered=0; let mut i=0;
        while i<self.peers.len(){
            let msg=WireMessage{magic:self.magic,command:command.to_owned(),payload:payload.to_vec()};
            if write_message(&mut self.peers[i],&msg).await.is_ok(){delivered+=1;i+=1;}else{self.peers.swap_remove(i);}
        }
        delivered
    }
}

#[cfg(test)]
mod tests {
    use super::*; use tokio::{net::TcpListener,task};
    #[test]
    fn version_payload_has_consensus_wire_layout() {
        let payload = version_payload(70016, 0x0102030405060708);
        assert_eq!(payload.len(), 86);
        assert_eq!(i32::from_le_bytes(payload[0..4].try_into().unwrap()), 70016);
        assert_eq!(u64::from_le_bytes(payload[72..80].try_into().unwrap()), 0x0102030405060708);
        assert_eq!(payload[80], 0);
        assert_eq!(i32::from_le_bytes(payload[81..85].try_into().unwrap()), 0);
        assert_eq!(payload[85], 0);
    }

    #[tokio::test]
    async fn rejects_verack_before_version() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let magic = [0xfa, 0xbf, 0xb5, 0xda];
        let server = task::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let _ = read_message(&mut stream, magic).await.unwrap();
            write_message(&mut stream, &WireMessage { magic, command: "verack".into(), payload: vec![] }).await.unwrap();
        });
        let mut client = TcpStream::connect(addr).await.unwrap();
        assert!(matches!(handshake(&mut client, magic, 70016, 1).await, Err(P2pError::Handshake("verack received before version"))));
        server.await.unwrap();
    }

    #[tokio::test]
    async fn rejects_self_connection_nonce() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let magic = [0xfa, 0xbf, 0xb5, 0xda];
        let server = task::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let _ = read_message(&mut stream, magic).await.unwrap();
            write_message(&mut stream, &WireMessage { magic, command: "version".into(), payload: version_payload(70016, 42) }).await.unwrap();
        });
        let mut client = TcpStream::connect(addr).await.unwrap();
        assert!(matches!(handshake(&mut client, magic, 70016, 42).await, Err(P2pError::SelfConnection)));
        server.await.unwrap();
    }

    #[tokio::test]
    async fn rejects_unsupported_peer_protocol_version() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let magic = [0xfa, 0xbf, 0xb5, 0xda];
        let server = task::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let _ = read_message(&mut stream, magic).await.unwrap();
            write_message(&mut stream, &WireMessage { magic, command: "version".into(), payload: version_payload(60000, 2) }).await.unwrap();
        });
        let mut client = TcpStream::connect(addr).await.unwrap();
        assert!(matches!(handshake(&mut client, magic, 70016, 1).await, Err(P2pError::UnsupportedProtocolVersion(60000))));
        server.await.unwrap();
    }

    #[tokio::test]
    async fn local_tcp_peers_complete_version_verack() {
        let listener=TcpListener::bind("127.0.0.1:0").await.unwrap(); let addr=listener.local_addr().unwrap();
        let magic=[0xfa,0xbf,0xb5,0xda];
        let server=task::spawn(async move{let(mut s,_)=listener.accept().await.unwrap();handshake(&mut s,magic,70016,2).await.unwrap();});
        let mut client=TcpStream::connect(addr).await.unwrap(); handshake(&mut client,magic,70016,1).await.unwrap(); server.await.unwrap();
    }
}
