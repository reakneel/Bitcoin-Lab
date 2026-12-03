use bitcoin_protocol::core_rpc::CoreRpcClient;

#[tokio::test]
#[ignore = "requires a live Bitcoin Core Regtest node"]
async fn rust_rpc_client_reads_live_regtest_chain_and_peers() {
    let endpoint = std::env::var("BITCOIN_RPC_URL").expect("BITCOIN_RPC_URL");
    let username = std::env::var("BITCOIN_RPC_USER").expect("BITCOIN_RPC_USER");
    let password = std::env::var("BITCOIN_RPC_PASSWORD").expect("BITCOIN_RPC_PASSWORD");
    let core = CoreRpcClient::new(endpoint, username, password).unwrap();

    let info = core.get_blockchain_info().await.unwrap();
    assert_eq!(info["chain"], "regtest");
    assert_eq!(info["blocks"].as_u64(), Some(103));

    let best_hash = core.get_best_block_hash().await.unwrap();
    let height_hash = core.get_block_hash(103).await.unwrap();
    assert_eq!(best_hash, height_hash);

    let header = core.get_block_header(&best_hash, true).await.unwrap();
    assert_eq!(header["height"].as_u64(), Some(103));
    assert_eq!(header["hash"].as_str(), Some(best_hash.as_str()));

    let block = core.get_block(&best_hash, 1).await.unwrap();
    assert_eq!(block["height"].as_u64(), Some(103));

    let peers = core.get_peer_info().await.unwrap();
    assert!(peers.as_array().is_some_and(|items| !items.is_empty()));
    assert!(core.get_connection_count().await.unwrap() > 0);

    let tips = core.get_chain_tips().await.unwrap();
    assert!(tips.as_array().is_some_and(|items| {
        items.iter().any(|tip| tip["status"] == "active")
    }));
}
