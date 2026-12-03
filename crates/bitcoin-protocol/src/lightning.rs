//! Authenticated LND REST adapter; LND performs route finding and HTLC forwarding.
use reqwest::{header::HeaderValue, Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

#[derive(Debug,Error)]
pub enum LightningError {
    #[error("invalid macaroon header")] InvalidMacaroon,
    #[error("LND HTTP error: {0}")] Http(#[from] reqwest::Error),
    #[error("LND returned HTTP status {0}")] Status(StatusCode),
    #[error("LND returned no payment result")] EmptyResult,
    #[error("invalid LND JSON response: {0}")] Json(#[from] serde_json::Error),
}
#[derive(Clone)]
pub struct LndClient { base_url:String, macaroon:HeaderValue, http:Client }
#[derive(Debug,Clone,Serialize)]
pub struct SendPaymentRequest<'a>{pub payment_request:&'a str,pub timeout_seconds:u32}
#[derive(Debug,Clone,Deserialize)]
pub struct NodeInfo { pub alias:Option<String>,pub identity_pubkey:String,pub block_height:Option<u32>,pub synced_to_chain:Option<bool> }

impl LndClient {
    pub fn new(base_url:impl Into<String>,macaroon_hex:&str)->Result<Self,LightningError>{
        let macaroon=HeaderValue::from_str(macaroon_hex).map_err(|_|LightningError::InvalidMacaroon)?;
        Ok(Self{base_url:base_url.into().trim_end_matches('/').to_owned(),macaroon,http:Client::new()})
    }
    fn auth(&self,r:reqwest::RequestBuilder)->reqwest::RequestBuilder{r.header("Grpc-Metadata-macaroon",self.macaroon.clone())}
    pub async fn get_info(&self)->Result<NodeInfo,LightningError>{
        let r=self.auth(self.http.get(format!("{}/v1/getinfo",self.base_url))).send().await?;
        if !r.status().is_success(){return Err(LightningError::Status(r.status()));} Ok(r.json().await?)
    }
    pub async fn query_routes(&self,destination:&str,amount_sat:u64)->Result<Value,LightningError>{
        let url=format!("{}/v1/graph/routes/{}/{}",self.base_url,destination,amount_sat);
        let r=self.auth(self.http.get(url)).send().await?;
        if !r.status().is_success(){return Err(LightningError::Status(r.status()));} Ok(r.json().await?)
    }
    pub async fn send_payment(&self,invoice:&str,timeout_seconds:u32)->Result<Value,LightningError>{
        let body=SendPaymentRequest{payment_request:invoice,timeout_seconds};
        let r=self.auth(self.http.post(format!("{}/v2/router/send",self.base_url)).json(&body)).send().await?;
        if !r.status().is_success(){return Err(LightningError::Status(r.status()));}
        let body=r.text().await?; let mut last=None;
        for line in body.lines().filter(|l|!l.trim().is_empty()){last=Some(serde_json::from_str::<Value>(line)?);}
        last.ok_or(LightningError::EmptyResult)
    }
}
