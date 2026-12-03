#!/bin/sh
set -eu

BITCOIN_CLI=${BITCOIN_CLI:-bitcoin-cli}
REGTEST_WALLET=${REGTEST_WALLET:-bitcoin-lab-acceptance}
NODE1_CLI_ARGS=${NODE1_CLI_ARGS:-}
NODE2_CLI_ARGS=${NODE2_CLI_ARGS:-}
NODE1_PORT=${NODE1_PORT:-18444}

cli1() {
  # Intentional word splitting: callers pass CLI flags as a space-separated env var.
  # shellcheck disable=SC2086
  "$BITCOIN_CLI" ${NODE1_CLI_ARGS} -regtest "$@"
}
cli2() {
  # shellcheck disable=SC2086
  "$BITCOIN_CLI" ${NODE2_CLI_ARGS} -regtest "$@"
}
wait_for() {
  attempt=0
  while [ "$attempt" -lt 60 ]; do
    if "$@"; then return 0; fi
    attempt=$((attempt + 1))
    sleep 1
  done
  return 1
}
node2_height_at_least_101() {
  height=$(cli2 getblockcount 2>/dev/null || echo 0)
  [ "$height" -ge 101 ]
}
same_best_block() {
  hash1=$(cli1 getbestblockhash 2>/dev/null || echo "")
  hash2=$(cli2 getbestblockhash 2>/dev/null || echo "different")
  [ -n "$hash1" ] && [ "$hash1" = "$hash2" ]
}

command -v "$BITCOIN_CLI" >/dev/null 2>&1 || {
  echo "bitcoin-cli is required" >&2
  exit 2
}
cli1 getblockchaininfo >/dev/null
cli2 getblockchaininfo >/dev/null

# Establish an actual outbound P2P connection from node 2 to node 1.
cli2 addnode "127.0.0.1:$NODE1_PORT" onetry
wait_for sh -c 'peer_info=$("$BITCOIN_CLI" $NODE2_CLI_ARGS -regtest getpeerinfo 2>/dev/null) && [ -n "$peer_info" ] && printf "%s" "$peer_info" | grep -q "127.0.0.1"'

# Mine on node 1 and verify that node 2 receives the complete active chain.
if ! cli1 listwallets | grep -q "\"$REGTEST_WALLET\""; then
  cli1 createwallet "$REGTEST_WALLET" >/dev/null
fi
ADDRESS1=$(cli1 -rpcwallet="$REGTEST_WALLET" getnewaddress)
cli1 generatetoaddress 101 "$ADDRESS1" >/dev/null
wait_for node2_height_at_least_101

HASH1=$(cli1 getbestblockhash)
HASH2=$(cli2 getbestblockhash)
[ "$HASH1" = "$HASH2" ] || {
  echo "P2P block synchronization mismatch" >&2
  exit 1
}

# Create a competing, longer branch on node 2 while disconnected.
if ! cli2 listwallets | grep -q "\"$REGTEST_WALLET\""; then
  cli2 createwallet "$REGTEST_WALLET" >/dev/null
fi
ADDRESS2=$(cli2 -rpcwallet="$REGTEST_WALLET" getnewaddress)
cli2 disconnectnode "127.0.0.1:$NODE1_PORT"
cli2 generatetoaddress 2 "$ADDRESS2" >/dev/null
cli1 generatetoaddress 1 "$ADDRESS1" >/dev/null

# Reconnect and require both nodes to converge on node 2's longer chain.
cli2 addnode "127.0.0.1:$NODE1_PORT" onetry
wait_for same_best_block
HEIGHT1=$(cli1 getblockcount)
HEIGHT2=$(cli2 getblockcount)
[ "$HEIGHT1" -eq 103 ] && [ "$HEIGHT2" -eq 103 ] || {
  echo "Unexpected post-reorg heights: node1=$HEIGHT1 node2=$HEIGHT2" >&2
  exit 1
}

echo "Bitcoin Core two-node regtest passed: P2P sync and reorg at height $HEIGHT1"
