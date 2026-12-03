//! LND REST adapter. LND's router performs path finding and HTLC forwarding;
//! Bitcoin Lab exposes the actual route/payment result instead of simulating balances.
use reqwest::{header::HeaderValue, Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LightningError {
    #[error("invalid macaroon header")]
    InvalidMacaroon,
    #[error("LND HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("LND returned HTTP status {0}")]
    Status(StatusCode),
    #[error("LND returned no payment result")]
    EmptyResult,
    #[error("invalid LND JSON response: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Clone)]
pub struct LndClient {
    base_url: String,
    macaroon: HeaderValue,
    http: Client,
}

#[derive(Debug, Clone, Serialize)]
pub struct SendPaymentRequest<'a> {
    pub payment_request: &'a str,
    pub timeout_seconds: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NodeInfo {
    pub alias: Option<String>,
    pub identity_pubkey: String,
    pub block_height: Option<u32>,
    pub synced_to_chain: Option<bool>,
}

impl LndClient {
    pub fn new(base_url: impl Into<String>, macaroon_hex: &str) -> Result<Self, LightningError> {
        let macaroon = HeaderValue::from_str(macaroon_hex).map_err(|_| LightningError::InvalidMacaroon)?;
        Ok(Self { base_url: base_url.into().trim_end_matches('/').to_owned(), macaroon, http: Client::new() })
    }

    fn authenticated(&self, request: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        request.header("Grpc-Metadata-macaroon", self.macaroon.clone())
    }

    pub async fn get_info(&self) -> Result<NodeInfo, LightningError> {
        let response = self.authenticated(self.http.get(format!("{}/v1/getinfo", self.base_url))).send().await?;
        if !response.status().is_success() { return Err(LightningError::Status(response.status())); }
        Ok(response.json().await?)
    }

    /// Ask LND's router for a real route. The returned route may contain
    /// multiple hops; it is not a locally fabricated graph path.
    pub async fn query_routes(&self, destination_pubkey: &str, amount_sat: u64) -> Result<Value, LightningError> {
        let url = format!("{}/v1/graph/routes/{}/{}", self.base_url, destination_pubkey, amount_sat);
        let response = self.authenticated(self.http.get(url)).send().await?;
        if !response.status().is_success() { return Err(LightningError::Status(response.status())); }
        Ok(response.json().await?)
    }

    /// Submit a BOLT-11 invoice to LND's Router.SendPayment streaming endpoint.
    /// LND chooses the multi-hop path and manages HTLC forwarding/settlement.
    pub async fn send_payment(&self, invoice: &str, timeout_seconds: u32) -> Result<Value, LightningError> {
        let body = SendPaymentRequest { payment_request: invoice, timeout_seconds };
        let response = self.authenticated(
            self.http.post(format!("{}/v2/router/send", self.base_url)).json(&body)
        ).send().await?;
        if !response.status().is_success() { return Err(LightningError::Status(response.status())); }
        let body = response.text().await?;
        let mut last = None;
        for line in body.lines().filter(|line| !line.trim().is_empty()) {
            last = Some(serde_json::from_str::<Value>(line)?);
        }
        let result = last.ok_or(LightningError::EmptyResult)?;
        if result.get("payment_error").and_then(Value::as_str).is_some_and(|s| !s.is_empty()) {
            return Ok(result);
        }
        Ok(result)
    }
}
