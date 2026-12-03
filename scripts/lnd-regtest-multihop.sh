#!/usr/bin/env bash
set -euo pipefail

: "${LND_BIN_DIR:?set LND_BIN_DIR}"
: "${BITCOIN_BIN_DIR:?set BITCOIN_BIN_DIR}"
: "${RUNNER_TEMP:?set RUNNER_TEMP}"

BITCOIND="$BITCOIN_BIN_DIR/bitcoind"
BITCOIN_CLI="$BITCOIN_BIN_DIR/bitcoin-cli"
LND="$LND_BIN_DIR/lnd"
LNCLI="$LND_BIN_DIR/lncli"
RPC_USER=lightning-ci
RPC_PASSWORD=lightning-ci-regtest-password
BITCOIN_DIR="$RUNNER_TEMP/lnd-bitcoin"
LND_ROOT="$RUNNER_TEMP/lnd-mesh"
LOG_DIR="$RUNNER_TEMP/lnd-logs"
mkdir -p "$BITCOIN_DIR" "$LND_ROOT" "$LOG_DIR"

lncli_for() {
  local name="$1" rpc="$2"
  shift 2
  "$LNCLI" --network=regtest --lnddir="$LND_ROOT/$name" \
    --rpcserver="127.0.0.1:$rpc" "$@"
}

cleanup() {
  set +e
  for item in "alice:10009" "bob:10010" "carol:10011"; do
    name="${item%%:*}"; rpc="${item##*:}"
    lncli_for "$name" "$rpc" stop >/dev/null 2>&1 || true
  done
  "$BITCOIN_CLI" -regtest -datadir="$BITCOIN_DIR" -rpcuser="$RPC_USER" -rpcpassword="$RPC_PASSWORD" stop >/dev/null 2>&1 || true
  wait || true
}
trap cleanup EXIT

"$BITCOIND" -regtest -daemonwait -server -txindex=1 \
  -datadir="$BITCOIN_DIR" -rpcuser="$RPC_USER" -rpcpassword="$RPC_PASSWORD" \
  -rpcbind=127.0.0.1 -rpcallowip=127.0.0.1 -port=18444 -rpcport=18443 \
  -zmqpubrawblock=tcp://127.0.0.1:28332 -zmqpubrawtx=tcp://127.0.0.1:28333 \
  -fallbackfee=0.0002

start_lnd() {
  local name="$1" p2p="$2" rpc="$3" rest="$4"
  local dir="$LND_ROOT/$name"
  mkdir -p "$dir" "$dir/data" "$dir/logs"
  "$LND" --lnddir="$dir" --datadir="$dir/data" --logdir="$dir/logs" \
    --bitcoin.active --bitcoin.regtest --bitcoin.node=bitcoind \
    --bitcoind.rpchost=127.0.0.1:18443 --bitcoind.rpcuser="$RPC_USER" \
    --bitcoind.rpcpass="$RPC_PASSWORD" \
    --bitcoind.zmqpubrawblock=tcp://127.0.0.1:28332 \
    --bitcoind.zmqpubrawtx=tcp://127.0.0.1:28333 \
    --noseedbackup --nobootstrap --bitcoin.defaultchanconfs=1 \
    --listen=127.0.0.1:"$p2p" --rpclisten=127.0.0.1:"$rpc" \
    --restlisten=127.0.0.1:"$rest" --no-rest-tls --debuglevel=info \
    >"$LOG_DIR/$name.log" 2>&1 &
}

start_lnd alice 9735 10009 8080
start_lnd bob 9736 10010 8081
start_lnd carol 9737 10011 8082

wait_for() {
  local description="$1"; shift
  for attempt in $(seq 1 180); do
    if "$@"; then
      echo "ready: $description"
      return 0
    fi
    sleep 1
  done
  echo "timed out waiting for $description" >&2
  if [ -f "$LOG_DIR/routes.err" ]; then cat "$LOG_DIR/routes.err" >&2 || true; fi
  if [ -f "$LOG_DIR/routes.json" ]; then cat "$LOG_DIR/routes.json" >&2 || true; fi
  lncli_for alice 10009 describegraph --include_unannounced >"$LOG_DIR/alice-graph.json" 2>&1 || true
  if [ -f "$LOG_DIR/alice-graph.json" ]; then cat "$LOG_DIR/alice-graph.json" >&2 || true; fi
  for log in "$LOG_DIR"/*.log; do echo "===== $log =====" >&2; cat "$log" >&2 || true; done
  exit 1
}

alice_ready() { lncli_for alice 10009 getinfo >/dev/null 2>&1; }
bob_ready() { lncli_for bob 10010 getinfo >/dev/null 2>&1; }
carol_ready() { lncli_for carol 10011 getinfo >/dev/null 2>&1; }
wait_for "three LND wallets" alice_ready
wait_for "Bob wallet" bob_ready
wait_for "Carol wallet" carol_ready

ALICE_ADDR=$(lncli_for alice 10009 newaddress p2wkh | jq -r .address)
BOB_ADDR=$(lncli_for bob 10010 newaddress p2wkh | jq -r .address)
"$BITCOIN_CLI" -regtest -datadir="$BITCOIN_DIR" -rpcuser="$RPC_USER" -rpcpassword="$RPC_PASSWORD" generatetoaddress 101 "$ALICE_ADDR" >/dev/null
"$BITCOIN_CLI" -regtest -datadir="$BITCOIN_DIR" -rpcuser="$RPC_USER" -rpcpassword="$RPC_PASSWORD" generatetoaddress 101 "$BOB_ADDR" >/dev/null

alice_synced() { lncli_for alice 10009 getinfo | jq -e '.synced_to_chain == true' >/dev/null 2>&1; }
bob_synced() { lncli_for bob 10010 getinfo | jq -e '.synced_to_chain == true' >/dev/null 2>&1; }
carol_synced() { lncli_for carol 10011 getinfo | jq -e '.synced_to_chain == true' >/dev/null 2>&1; }
wait_for "Alice chain sync" alice_synced
wait_for "Bob chain sync" bob_synced
wait_for "Carol chain sync" carol_synced

ALICE_INFO=$(lncli_for alice 10009 getinfo)
BOB_INFO=$(lncli_for bob 10010 getinfo)
CAROL_INFO=$(lncli_for carol 10011 getinfo)
ALICE_PUB=$(echo "$ALICE_INFO" | jq -r .identity_pubkey)
BOB_PUB=$(echo "$BOB_INFO" | jq -r .identity_pubkey)
CAROL_PUB=$(echo "$CAROL_INFO" | jq -r .identity_pubkey)

lncli_for alice 10009 connect --perm "$BOB_PUB@127.0.0.1:9736" >/dev/null
lncli_for bob 10010 connect --perm "$CAROL_PUB@127.0.0.1:9737" >/dev/null
alice_peer_connected() { lncli_for alice 10009 listpeers | jq -e --arg peer "$BOB_PUB" '.peers | any(.[]; .pub_key == $peer)' >/dev/null 2>&1; }
bob_peer_connected() { lncli_for bob 10010 listpeers | jq -e --arg peer "$CAROL_PUB" '.peers | any(.[]; .pub_key == $peer)' >/dev/null 2>&1; }
wait_for "Alice-Bob peer connection" alice_peer_connected
wait_for "Bob-Carol peer connection" bob_peer_connected

lncli_for alice 10009 openchannel --node_key="$BOB_PUB" --local_amt=1000000 --push_amt=250000 --sat_per_vbyte=1 --private=false >"$LOG_DIR/open-alice-bob.json"
lncli_for bob 10010 openchannel --node_key="$CAROL_PUB" --local_amt=1000000 --push_amt=250000 --sat_per_vbyte=1 --private=false >"$LOG_DIR/open-bob-carol.json"

"$BITCOIN_CLI" -regtest -datadir="$BITCOIN_DIR" -rpcuser="$RPC_USER" -rpcpassword="$RPC_PASSWORD" generatetoaddress 6 "$ALICE_ADDR" >/dev/null

alice_channel_active() {
  lncli_for alice 10009 listchannels | jq -e --arg remote "$BOB_PUB" '.channels | any(.[]; .remote_pubkey == $remote and .active == true)' >/dev/null
}
bob_channel_active() {
  lncli_for bob 10010 listchannels | jq -e --arg remote "$CAROL_PUB" '.channels | any(.[]; .remote_pubkey == $remote and .active == true)' >/dev/null
}
wait_for "Alice-Bob channel confirmation" alice_channel_active
wait_for "Bob-Carol channel confirmation" bob_channel_active

alice_graph_synced() { lncli_for alice 10009 getinfo | jq -e '.synced_to_graph == true' >/dev/null 2>&1; }
bob_graph_synced() { lncli_for bob 10010 getinfo | jq -e '.synced_to_graph == true' >/dev/null 2>&1; }
carol_graph_synced() { lncli_for carol 10011 getinfo | jq -e '.synced_to_graph == true' >/dev/null 2>&1; }
wait_for "Alice graph sync" alice_graph_synced
wait_for "Bob graph sync" bob_graph_synced
wait_for "Carol graph sync" carol_graph_synced

route_ready() {
  if ! lncli_for alice 10009 queryroutes --fee_limit=100 "$CAROL_PUB" 1000 \
    >"$LOG_DIR/routes.json" 2>"$LOG_DIR/routes.err"; then
    return 1
  fi
  jq -e '.routes | any(.[]; (.hops | length) >= 2)' "$LOG_DIR/routes.json" >/dev/null 2>&1
}
wait_for "two-hop gossip route" route_ready

INVOICE_JSON=$(lncli_for carol 10011 addinvoice --amt=1000)
PAYMENT_REQUEST=$(echo "$INVOICE_JSON" | jq -r .payment_request)
MACAROON_PATH="$LND_ROOT/alice/data/chain/bitcoin/regtest/admin.macaroon"
export LND_REST_URL="http://127.0.0.1:8080"
export LND_MACAROON_HEX=$(od -An -vtx1 "$MACAROON_PATH" | tr -d ' \n')
export LND_DEST_PUBKEY="$CAROL_PUB"
export LND_PAYMENT_REQUEST="$PAYMENT_REQUEST"

cargo test -p bitcoin-protocol --test lnd_regtest -- --ignored --nocapture

echo "LND three-node Regtest passed: Rust LND adapter paid Carol through Bob with a two-hop route."
echo "Alice: $ALICE_PUB"
echo "Bob: $BOB_PUB"
echo "Carol: $CAROL_PUB"
