#!/bin/sh
set -eu
BITCOIN_CLI=${BITCOIN_CLI:-bitcoin-cli}
WALLET=${REGTEST_WALLET:-bitcoin-lab-acceptance}
command -v "$BITCOIN_CLI" >/dev/null 2>&1 || { echo 'bitcoin-cli is required (Bitcoin Core 25+).' >&2; exit 2; }
"$BITCOIN_CLI" -regtest getblockchaininfo >/dev/null
if ! "$BITCOIN_CLI" -regtest listwallets | grep -q "$WALLET"; then
  "$BITCOIN_CLI" -regtest createwallet "$WALLET" >/dev/null
fi
ADDRESS=$("$BITCOIN_CLI" -regtest -rpcwallet="$WALLET" getnewaddress)
"$BITCOIN_CLI" -regtest generatetoaddress 101 "$ADDRESS" >/dev/null
HEIGHT=$("$BITCOIN_CLI" -regtest getblockcount)
[ "$HEIGHT" -ge 101 ] || { echo "Unexpected regtest height: $HEIGHT" >&2; exit 1; }
echo "Bitcoin Core regtest smoke test passed at height $HEIGHT"
