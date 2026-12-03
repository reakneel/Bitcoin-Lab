//! Authenticated JSON-RPC client for a real Bitcoin Core node.
//!
//! Bitcoin Core is the source of truth for chainstate and consensus decisions.
//! This client delegates consensus-sensitive operations to the node.
use std::{sync::{atomic::{AtomicU64, Ordering}, Arc}, time::Duration};
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::{json, Value};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreRpcError {
    #[error("invalid RPC credentials")]
    InvalidCredentials,
    #[error("Bitcoin Core transport error: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Bitcoin Core returned invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Bitcoin Core HTTP status: {0}")]
    HttpStatus(StatusCode),
    #[error("Bitcoin Core RPC error {code}: {message}")]
    Rpc { code: i64, message: String },
    #[error("Bitcoin Core RPC response omitted or invalidated a scalar result")]
    MissingResult,
    #[error("Bitcoin Core RPC response id did not match request")]
    ResponseIdMismatch,
}

#[derive(Debug, Deserialize)]
struct RpcErrorObject { code: i64, message: String }
#[derive(Debug, Deserialize)]
struct RpcEnvelope { #[serde(default)] result: Value, error: Option<RpcErrorObject>, id: Value }

#[derive(Clone)]
pub struct CoreRpcClient {
    endpoint: String,
    username: String,
    password: String,
    http: Client,
    next_id: Arc<AtomicU64>,
}

impl CoreRpcClient {
    pub fn new(endpoint: impl Into<String>, username: impl Into<String>, password: impl Into<String>) -> Result<Self, CoreRpcError> {
        let username = username.into();
        let password = password.into();
        if username.is_empty() || password.is_empty() { return Err(CoreRpcError::InvalidCredentials); }
        Ok(Self {
            endpoint: endpoint.into().trim_end_matches('/').to_owned(),
            username, password, http: Client::builder().timeout(Duration::from_secs(30)).build()?, next_id: Arc::new(AtomicU64::new(1)),
        })
    }

    /// Construct from the contents of Bitcoin Core's .cookie file.
    /// The cookie must stay in the host process and never reach browser code.
    pub fn from_cookie(endpoint: impl Into<String>, cookie: &str) -> Result<Self, CoreRpcError> {
        let (username, password) = cookie.trim().split_once(':').ok_or(CoreRpcError::InvalidCredentials)?;
        Self::new(endpoint, username, password)
    }

    pub async fn call(&self, method: &str, params: Value) -> Result<Value, CoreRpcError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let response = self.http.post(&self.endpoint)
            .basic_auth(&self.username, Some(&self.password))
            .json(&json!({"jsonrpc":"1.0","id":id,"method":method,"params":params}))
            .send().await?;
        let status = response.status();
        let bytes = response.bytes().await?;
        let envelope: RpcEnvelope = serde_json::from_slice(&bytes)?;
        if envelope.id != json!(id) { return Err(CoreRpcError::ResponseIdMismatch); }
        if let Some(error) = envelope.error {
            return Err(CoreRpcError::Rpc { code: error.code, message: error.message });
        }
        if !status.is_success() { return Err(CoreRpcError::HttpStatus(status)); }
        Ok(envelope.result)
    }

    pub async fn get_blockchain_info(&self) -> Result<Value, CoreRpcError> {
        self.call("getblockchaininfo", json!([])).await
    }
    pub async fn get_network_info(&self) -> Result<Value, CoreRpcError> {
        self.call("getnetworkinfo", json!([])).await
    }
    pub async fn get_block_hash(&self, height: u64) -> Result<String, CoreRpcError> {
        self.call("getblockhash", json!([height])).await?
            .as_str().map(str::to_owned).ok_or(CoreRpcError::MissingResult)
    }
    pub async fn get_block(&self, block_hash: &str, verbosity: u8) -> Result<Value, CoreRpcError> {
        self.call("getblock", json!([block_hash, verbosity])).await
    }
    pub async fn get_block_header(&self, block_hash: &str, verbose: bool) -> Result<Value, CoreRpcError> {
        self.call("getblockheader", json!([block_hash, verbose])).await
    }
    pub async fn get_tx_out(&self, txid: &str, vout: u32, include_mempool: bool) -> Result<Option<Value>, CoreRpcError> {
        let value = self.call("gettxout", json!([txid, vout, include_mempool])).await?;
        Ok((!value.is_null()).then_some(value))
    }

    /// Validate against Core's active chainstate and mempool policy.
    /// This is not a substitute for full block validation via submitblock.
    pub async fn test_mempool_accept(&self, raw_transactions: &[String]) -> Result<Value, CoreRpcError> {
        self.call("testmempoolaccept", json!([raw_transactions])).await
    }
    /// Core performs full contextual block validation; null means accepted.
    pub async fn submit_block(&self, raw_block_hex: &str) -> Result<Value, CoreRpcError> {
        self.call("submitblock", json!([raw_block_hex])).await
    }
    pub async fn send_raw_transaction(&self, raw_transaction_hex: &str) -> Result<Value, CoreRpcError> {
        self.call("sendrawtransaction", json!([raw_transaction_hex])).await
    }

    pub async fn get_block_count(&self) -> Result<u64, CoreRpcError> {
        self.call("getblockcount", json!([])).await?
            .as_u64().ok_or(CoreRpcError::MissingResult)
    }
    pub async fn get_best_block_hash(&self) -> Result<String, CoreRpcError> {
        self.call("getbestblockhash", json!([])).await?
            .as_str().map(str::to_owned).ok_or(CoreRpcError::MissingResult)
    }
    pub async fn get_chain_tips(&self) -> Result<Value, CoreRpcError> {
        self.call("getchaintips", json!([])).await
    }
    pub async fn get_peer_info(&self) -> Result<Value, CoreRpcError> {
        self.call("getpeerinfo", json!([])).await
    }
    pub async fn get_connection_count(&self) -> Result<u64, CoreRpcError> {
        self.call("getconnectioncount", json!([])).await?
            .as_u64().ok_or(CoreRpcError::MissingResult)
    }
    pub async fn add_node(&self, address: &str, command: &str) -> Result<Value, CoreRpcError> {
        self.call("addnode", json!([address, command])).await
    }
    pub async fn disconnect_node(&self, address: &str) -> Result<Value, CoreRpcError> {
        self.call("disconnectnode", json!([address])).await
    }
    pub async fn get_mempool_info(&self) -> Result<Value, CoreRpcError> {
        self.call("getmempoolinfo", json!([])).await
    }
    pub async fn get_raw_transaction(&self, txid: &str, verbose: bool) -> Result<Value, CoreRpcError> {
        self.call("getrawtransaction", json!([txid, verbose])).await
    }
    pub async fn generate_to_address(&self, blocks: u32, address: &str) -> Result<Value, CoreRpcError> {
        self.call("generatetoaddress", json!([blocks, address])).await
    }

    pub async fn get_raw_mempool(&self) -> Result<Value, CoreRpcError> {
        self.call("getrawmempool", json!([])).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{io::{AsyncReadExt, AsyncWriteExt}, net::{TcpListener, TcpStream}, task};

    async fn read_http_request(socket: &mut TcpStream) -> String {
        let mut bytes = Vec::new();
        let mut chunk = [0; 2048];
        loop {
            let count = socket.read(&mut chunk).await.unwrap();
            if count == 0 { break; }
            bytes.extend_from_slice(&chunk[..count]);
            if let Some(header_end) = bytes.windows(4).position(|window| window[0] == 13 && window[1] == 10 && window[2] == 13 && window[3] == 10) {
                let headers = String::from_utf8_lossy(&bytes[..header_end]);
                let content_length = headers.lines().find_map(|line| {
                    let (name, value) = line.split_once(":")?;
                    if name.eq_ignore_ascii_case("content-length") {
                        value.trim().parse::<usize>().ok()
                    } else {
                        None
                    }
                }).unwrap_or(0);
                if bytes.len() >= header_end + 4 + content_length { break; }
            }
        }
        String::from_utf8(bytes).unwrap()
    }

    #[tokio::test]
    async fn rpc_client_sends_authenticated_json_rpc_request() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = task::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let request = read_http_request(&mut socket).await;
            assert!(request.to_ascii_lowercase().contains("authorization: basic"));
            assert!(request.contains("getblockchaininfo"));
            let body = r#"{"result":{"chain":"regtest","blocks":0},"error":null,"id":1}"#;
            let response = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", body.len(), body);
            socket.write_all(response.as_bytes()).await.unwrap();
        });
        let client = CoreRpcClient::new(format!("http://{address}"), "bitcoinrpc", "test-password").unwrap();
        let result = client.get_blockchain_info().await.unwrap();
        assert_eq!(result["chain"], "regtest");
        server.await.unwrap();
    }


    #[tokio::test]
    async fn null_is_a_valid_success_result_for_submitblock() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = task::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _request = read_http_request(&mut socket).await;
            let body = r#"{"result":null,"error":null,"id":1}"#;
            let response = format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", body.len(), body);
            socket.write_all(response.as_bytes()).await.unwrap();
        });
        let client = CoreRpcClient::new(format!("http://{address}"), "u", "p").unwrap();
        let result = client.submit_block("00").await.unwrap();
        assert!(result.is_null());
        server.await.unwrap();
    }

    #[tokio::test]
    async fn rpc_error_is_preserved() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = task::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _request = read_http_request(&mut socket).await;
            let body = r#"{"result":null,"error":{"code":-8,"message":"Block height out of range"},"id":1}"#;
            let response = format!("HTTP/1.1 500 Internal Server Error\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}", body.len(), body);
            socket.write_all(response.as_bytes()).await.unwrap();
        });
        let client = CoreRpcClient::new(format!("http://{address}"), "u", "p").unwrap();
        let error = client.get_block_hash(999).await.unwrap_err();
        assert!(matches!(error, CoreRpcError::Rpc { code: -8, .. }));
        server.await.unwrap();
    }
}
