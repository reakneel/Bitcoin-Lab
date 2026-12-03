//! Authenticated LND REST adapter; LND performs route finding and HTLC forwarding.
use reqwest::{header::HeaderValue, Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;
use thiserror::Error;

#[derive(Debug,Error)]
pub enum LightningError {
    #[error("invalid macaroon header; expected non-empty even-length hex")] InvalidMacaroon,
    #[error("invalid LND base URL")] InvalidBaseUrl,
    #[error("payment timeout and fee limit must both be non-zero")] InvalidPaymentLimits,
    #[error("LND HTTP error: {0}")] Http(#[from] reqwest::Error),
    #[error("LND returned HTTP status {0}")] Status(StatusCode),
    #[error("LND returned no payment result")] EmptyResult,
    #[error("invalid LND JSON response: {0}")] Json(#[from] serde_json::Error),
}
#[derive(Clone)]
pub struct LndClient { base_url:String, macaroon:HeaderValue, http:Client }
#[derive(Debug,Clone,Serialize)]
pub struct SendPaymentRequest<'a>{pub payment_request:&'a str,pub timeout_seconds:u32,pub fee_limit_sat:String}
#[derive(Debug,Clone,Deserialize)]
pub struct NodeInfo { pub alias:Option<String>,pub identity_pubkey:String,pub block_height:Option<u32>,pub synced_to_chain:Option<bool> }

impl LndClient {
    pub fn new(base_url:impl Into<String>,macaroon_hex:&str)->Result<Self,LightningError>{
        let http=Client::builder().timeout(Duration::from_secs(30)).build()?;
        Self::with_http(base_url, macaroon_hex, http)
    }

    /// Construct a client that trusts the supplied PEM certificate, as used by
    /// default self-signed LND REST endpoints.
    pub fn new_with_ca(base_url:impl Into<String>,macaroon_hex:&str,ca_pem:&[u8])->Result<Self,LightningError>{
        let certificate=reqwest::Certificate::from_pem(ca_pem)?;
        let http=Client::builder()
            .add_root_certificate(certificate)
            .timeout(Duration::from_secs(30))
            .build()?;
        Self::with_http(base_url, macaroon_hex, http)
    }

    fn with_http(base_url:impl Into<String>,macaroon_hex:&str,http:Client)->Result<Self,LightningError>{
        if macaroon_hex.is_empty() || macaroon_hex.len() % 2 != 0
            || !macaroon_hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(LightningError::InvalidMacaroon);
        }
        let base_url = base_url.into();
        let parsed = reqwest::Url::parse(&base_url).map_err(|_| LightningError::InvalidBaseUrl)?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none()
            || !parsed.username().is_empty() || parsed.password().is_some()
            || parsed.query().is_some() || parsed.fragment().is_some() {
            return Err(LightningError::InvalidBaseUrl);
        }
        let macaroon=HeaderValue::from_str(macaroon_hex).map_err(|_|LightningError::InvalidMacaroon)?;
        Ok(Self{base_url:base_url.trim_end_matches('/').to_owned(),macaroon,http})
    }
    fn auth(&self,r:reqwest::RequestBuilder)->reqwest::RequestBuilder{r.header("Grpc-Metadata-macaroon",self.macaroon.clone())}
    pub async fn get_info(&self)->Result<NodeInfo,LightningError>{
        let r=self.auth(self.http.get(format!("{}/v1/getinfo",self.base_url))).send().await?;
        if !r.status().is_success(){return Err(LightningError::Status(r.status()));} Ok(r.json().await?)
    }
    pub async fn query_routes(&self,destination:&str,amount_sat:u64,fee_limit_sat:u64)->Result<Value,LightningError>{
        if amount_sat == 0 || fee_limit_sat == 0 || fee_limit_sat > i64::MAX as u64 {
            return Err(LightningError::InvalidPaymentLimits);
        }
        let url=format!("{}/v1/graph/routes/{}/{}",self.base_url,destination,amount_sat);
        let request=self.http.get(url).query(&[("fee_limit.fixed", fee_limit_sat.to_string())]);
        let r=self.auth(request).send().await?;
        if !r.status().is_success(){return Err(LightningError::Status(r.status()));} Ok(r.json().await?)
    }
    pub async fn send_payment(&self,invoice:&str,timeout_seconds:u32,fee_limit_sat:u64)->Result<Value,LightningError>{
        if timeout_seconds == 0 || fee_limit_sat == 0 || fee_limit_sat > i64::MAX as u64 {
            return Err(LightningError::InvalidPaymentLimits);
        }
        let body=SendPaymentRequest{payment_request:invoice,timeout_seconds,fee_limit_sat:fee_limit_sat.to_string()};
        let request=self.auth(self.http.post(format!("{}/v2/router/send",self.base_url)).json(&body));
        let r=request.timeout(Duration::from_secs(timeout_seconds as u64 + 10)).send().await?;
        if !r.status().is_success(){return Err(LightningError::Status(r.status()));}
        let body=r.text().await?; let mut last=None;
        for line in body.lines().filter(|l|!l.trim().is_empty()){last=Some(serde_json::from_str::<Value>(line)?);}
        let response = last.ok_or(LightningError::EmptyResult)?;
        Ok(response.get("result").cloned().unwrap_or(response))
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_hex_or_odd_length_macaroons() {
        assert!(matches!(LndClient::new("http://127.0.0.1:8080", "xyz"), Err(LightningError::InvalidMacaroon)));
        assert!(matches!(LndClient::new("http://127.0.0.1:8080", "abc"), Err(LightningError::InvalidMacaroon)));
    }

    #[test]
    fn accepts_custom_lnd_ca_pem() {
        const CA: &str = "-----BEGIN CERTIFICATE-----\nMIIDJTCCAg2gAwIBAgIUGlHLchO1/fbTCTYZZqwACNpXxukwDQYJKoZIhvcNAQEL\nBQAwFDESMBAGA1UEAwwJbG9jYWxob3N0MB4XDTI2MTIwMzE3MzEzNVoXDTM2MTEz\nMDE3MzEzNVowFDESMBAGA1UEAwwJbG9jYWxob3N0MIIBIjANBgkqhkiG9w0BAQEF\nAAOCAQ8AMIIBCgKCAQEA2vmcsXiM4ugsrXeUiAEJpfs/WBtjfIo2Glf3Gk6gNl8e\nc/HK1QiUek+Ao5SP5gwN4hmZOKyPB5bUMn+C+yoa0+9LpLfM/kJLRHjeQUhttzPa\nBgGpxYRLL3ECu6DPScsqa5OxilmBiJV2/gq8N8z8gZeeVpOR61q0U7LLCoQlyyKC\nnXPwybos3REsCnycvPikWQIVJduDPH7ixu+mAHPCY5vR2ekzSyPOU7TXdEEND53z\nXkTrofsyssQsIfw5+VRarjncroBwqdnAH0yz8Bo5eRheBk0muU7C4RojZ8T0AWXc\n9nF2Pjp4ZB0G3O8b5qFtIKsPOZ3vaICsBStnLGfg2wIDAQABo28wbTAdBgNVHQ4E\nFgQUUww1aYsZxTlNyPd+Iz63KkIQ8uwwHwYDVR0jBBgwFoAUUww1aYsZxTlNyPd+\nIz63KkIQ8uwwGgYDVR0RBBMwEYIJbG9jYWxob3N0hwR/AAABMA8GA1UdEwEB/wQF\nMAMBAf8wDQYJKoZIhvcNAQELBQADggEBAIknVze4uiaWY2R+dSBDWH/GZ7wxgBfG\n4kscsqRVSaS/u9InZzrmBoCph0XI2Vy22JMaoZpGtcHk/FhGVKJhMYHW58TFcD1G\nZX/Y+q1ryYVXgRvoADAseQuYUVH1c0Gn9AxlolMOiYtABhUSQRxFGNoZO1BVULeH\n9yQV3EVm3vR3gS7udIttylBvwucGpDdDWAVD2RWAj1o2TWR5RZWFKFgRO7UCZQSz\nBwX9LhWwqcH8pR2Qj1XUPq0xcbvKQDs6ZaGoyPXu0m7PnGmKHDexZOB6vgXVhJae\nXQ/8ghAIktLhghG00M7FQJKK7BNzlGl+86ayWX18T1QFX4kKUOCCe8A=\n-----END CERTIFICATE-----\n";
        let client = LndClient::new_with_ca("https://localhost:8080", "00", CA.as_bytes()).unwrap();
        assert_eq!(client.base_url, "https://localhost:8080");
    }

    #[test]
    fn rejects_unsafe_or_malformed_lnd_urls() {
        assert!(matches!(LndClient::new("file:///tmp/lnd", "00"), Err(LightningError::InvalidBaseUrl)));
        assert!(matches!(LndClient::new("http://user:pass@localhost:8080", "00"), Err(LightningError::InvalidBaseUrl)));
        assert!(matches!(LndClient::new("http://localhost:8080?token=secret", "00"), Err(LightningError::InvalidBaseUrl)));
    }

    #[test]
    fn payment_request_serializes_fee_limit_as_int64_string() {
        let request = SendPaymentRequest {
            payment_request: "lnbc-test",
            timeout_seconds: 60,
            fee_limit_sat: "10".to_owned(),
        };
        let json = serde_json::to_value(request).unwrap();
        assert_eq!(json["fee_limit_sat"], "10");
        assert_eq!(json["timeout_seconds"], 60);
    }

    #[tokio::test]
    async fn route_queries_require_positive_amount_and_fee_limit() {
        let client = LndClient::new("http://127.0.0.1:8080", "00").unwrap();
        assert!(matches!(client.query_routes("destination", 0, 10).await, Err(LightningError::InvalidPaymentLimits)));
        assert!(matches!(client.query_routes("destination", 1, 0).await, Err(LightningError::InvalidPaymentLimits)));
    }

    #[tokio::test]
    async fn payment_requires_nonzero_timeout_and_fee_limit() {
        let client = LndClient::new("http://127.0.0.1:8080", "00").unwrap();
        assert!(matches!(client.send_payment("invoice", 0, 10).await, Err(LightningError::InvalidPaymentLimits)));
        assert!(matches!(client.send_payment("invoice", 60, 0).await, Err(LightningError::InvalidPaymentLimits)));
    }

    #[test]
    fn accepts_http_lnd_endpoint_and_hex_macaroon() {
        let client = LndClient::new("http://127.0.0.1:8080/", "00a1ff").unwrap();
        assert_eq!(client.base_url, "http://127.0.0.1:8080");
    }
}
