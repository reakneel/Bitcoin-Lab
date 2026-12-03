use bitcoin_protocol::{chain::ChainTracker, core_rpc::CoreRpcClient};

#[tokio::test]
#[ignore = "requires a live Bitcoin Core Regtest node"]
async fn rust_rpc_client_reads_live_regtest_chain_and_peers() {
    let endpoint = std::env::var("BITCOIN_RPC_URL").expect("BITCOIN_RPC_URL");
    let username = std::env::var("BITCOIN_RPC_USER").expect("BITCOIN_RPC_USER");
    let password = std::env::var("BITCOIN_RPC_PASSWORD").expect("BITCOIN_RPC_PASSWORD");
    let peer_endpoint = std::env::var("BITCOIN_RPC_URL_2").expect("BITCOIN_RPC_URL_2");
    let core = CoreRpcClient::new(endpoint.clone(), username.clone(), password.clone()).unwrap();
    let peer = CoreRpcClient::new(peer_endpoint, username.clone(), password.clone()).unwrap();
    let wallet = CoreRpcClient::new(
        format!("{endpoint}/wallet/bitcoin-lab-acceptance"),
        username,
        password,
    ).unwrap();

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

    // A matured Regtest coinbase must be visible through the live UTXO set.
    let first_block_hash = core.get_block_hash(1).await.unwrap();
    let first_block = core.get_block(&first_block_hash, 2).await.unwrap();
    let coinbase_txid = first_block["tx"][0]["txid"].as_str().unwrap();
    let coinbase_utxo = core.get_tx_out(coinbase_txid, 0, false).await.unwrap();
    assert!(coinbase_utxo.is_some(), "matured coinbase output should be unspent");

    // A well-formed transaction spending a nonexistent outpoint must be rejected.
    let invalid_missing_input = concat!(
        "01000000", // version
        "01", // one input
        "0000000000000000000000000000000000000000000000000000000000000000",
        "ffffffff", // nonexistent output index
        "00", // empty scriptSig
        "ffffffff", // sequence
        "01", // one output
        "00e1f50500000000", // 1 BTC
        "01", "51", // OP_TRUE output script
        "00000000" // locktime
    );
    let acceptance = core.test_mempool_accept(&[invalid_missing_input.to_owned()]).await.unwrap();
    assert_eq!(acceptance[0]["allowed"], false);
    assert!(acceptance[0]["reject-reason"].as_str().is_some());

    let mempool = core.get_mempool_info().await.unwrap();
    assert!(mempool["size"].as_u64().is_some());
    let raw_mempool = core.get_raw_mempool().await.unwrap();
    assert!(raw_mempool.as_array().is_some());

    // Build a real wallet-funded transaction without broadcasting it first.
    let recipient = wallet.call("getnewaddress", serde_json::json!([])).await.unwrap();
    let recipient = recipient.as_str().unwrap();
    let outputs = serde_json::json!([{(recipient): 0.01}]);
    let funded = wallet.call(
        "walletcreatefundedpsbt",
        serde_json::json!([[], outputs, 0, {"lockUnspents": true}, true]),
    ).await.unwrap();
    let psbt = funded["psbt"].as_str().unwrap();
    let processed = wallet.call("walletprocesspsbt", serde_json::json!([psbt])).await.unwrap();
    assert_eq!(processed["complete"], true);
    let finalized = wallet.call("finalizepsbt", serde_json::json!([processed["psbt"]])).await.unwrap();
    assert_eq!(finalized["complete"], true);
    let raw_hex = finalized["hex"].as_str().unwrap();
    let positive_acceptance = core.test_mempool_accept(&[raw_hex.to_owned()]).await.unwrap();
    assert_eq!(positive_acceptance[0]["allowed"], true);
    let peer_acceptance = peer.test_mempool_accept(&[raw_hex.to_owned()]).await.unwrap();
    assert_eq!(peer_acceptance[0]["allowed"], true);

    // Broadcast through the Rust client on node 2, then require P2P relay to node 1.
    let node2_peers_before = peer.get_peer_info().await.unwrap();
    eprintln!("node 2 peers before tx relay: {node2_peers_before}");
    let node1_peers_before = core.get_peer_info().await.unwrap();
    eprintln!("node 1 peers before tx relay: {node1_peers_before}");
    let node2_network_before = peer.get_network_info().await.unwrap();
    eprintln!("node 2 network info before tx relay: {node2_network_before}");
    let node1_network_before = core.get_network_info().await.unwrap();
    eprintln!("node 1 network info before tx relay: {node1_network_before}");
    let broadcast_txid = peer.send_raw_transaction(raw_hex).await.unwrap();
    assert!(broadcast_txid.as_str().is_some());
    let mut relayed = false;
    for _ in 0..50 {
        let node1_mempool = core.get_raw_mempool().await.unwrap();
        if node1_mempool.as_array().unwrap().iter().any(|id| id == &broadcast_txid) {
            relayed = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    if !relayed {
        let node1_mempool = core.get_raw_mempool().await.unwrap();
        let node2_mempool = peer.get_raw_mempool().await.unwrap();
        let entry = peer.call("getmempoolentry", serde_json::json!([broadcast_txid])).await.unwrap();
        panic!("transaction was not relayed from node 2 to node 1; node1_network={node1_network_before}; node2_network={node2_network_before}; node1_peers={node1_peers_before}; node2_peers={node2_peers_before}; node1_mempool={node1_mempool}; node2_mempool={node2_mempool}; node2_entry={entry}");
    }

    let tips = core.get_chain_tips().await.unwrap();
    assert!(tips.as_array().is_some_and(|items| {
        items.iter().any(|tip| tip["status"] == "active")
    }));

    // Persist and reload the Rust observer's real active-chain header window.
    let store_dir = std::env::temp_dir().join(format!("bitcoin-lab-regtest-chain-{}", std::process::id()));
    let store_path = store_dir.join("active-chain.json");
    let mut tracker = ChainTracker::open(&store_path, 256, 512).unwrap();
    tracker.sync_persisted(&core, &store_path).await.unwrap();
    let stored_tip = tracker.tip().unwrap().clone();
    assert_eq!(stored_tip.hash, best_hash);
    drop(tracker);
    let mut reopened = ChainTracker::open(&store_path, 256, 512).unwrap();
    assert_eq!(reopened.tip(), Some(&stored_tip));
    assert!(reopened.sync_persisted(&core, &store_path).await.unwrap().is_none());
    assert_eq!(reopened.tip().unwrap().hash, best_hash);
    let _ = std::fs::remove_dir_all(store_dir);
}
