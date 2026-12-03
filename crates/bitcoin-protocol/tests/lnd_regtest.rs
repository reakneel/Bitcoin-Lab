use bitcoin_protocol::lightning::LndClient;

#[tokio::test]
#[ignore = "requires three live LND Regtest nodes with a funded two-hop channel path"]
async fn rust_lnd_adapter_queries_and_pays_over_a_real_two_hop_route() {
    let base_url = std::env::var("LND_REST_URL").expect("LND_REST_URL");
    let macaroon = std::env::var("LND_MACAROON_HEX").expect("LND_MACAROON_HEX");
    let destination = std::env::var("LND_DEST_PUBKEY").expect("LND_DEST_PUBKEY");
    let invoice = std::env::var("LND_PAYMENT_REQUEST").expect("LND_PAYMENT_REQUEST");
    let ca_path = std::env::var("LND_TLS_CERT").expect("LND_TLS_CERT");
    let ca_pem = std::fs::read(ca_path).unwrap();
    let client = LndClient::new_with_ca(base_url, &macaroon, &ca_pem).unwrap();

    let info = client.get_info().await.unwrap();
    assert!(info.synced_to_chain.unwrap_or(false));
    assert!(!info.identity_pubkey.is_empty());

    let routes = client.query_routes(&destination, 1_000, 100).await.unwrap();
    assert!(routes["routes"].as_array().is_some_and(|items| {
        items.iter().any(|route| route["hops"].as_array().is_some_and(|hops| hops.len() >= 2))
    }), "LND did not expose a two-hop route to the destination");

    let payment = client.send_payment(&invoice, 60, 10).await.unwrap();
    assert_eq!(payment["status"], "SUCCEEDED", "payment did not settle: {payment}");
    assert!(payment["payment_preimage"].as_str().is_some_and(|value| !value.is_empty()));
    assert!(payment["htlcs"].as_array().is_some_and(|attempts| {
        attempts.iter().any(|attempt| attempt["preimage"].as_str().is_some_and(|value| !value.is_empty()))
    }));
}
