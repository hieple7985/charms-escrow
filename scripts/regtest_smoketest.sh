#!/usr/bin/env bash
set -euo pipefail

DATADIR="${BITCOIN_REGTEST_DATADIR:-$HOME/bitcoin-regtest}"

btc() {
  bitcoin-cli -regtest -datadir="$DATADIR" "$@"
}

sha256_hex() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum | awk '{print $1}'
  else
    shasum -a 256 | awk '{print $1}'
  fi
}

ensure_wallet() {
  btc createwallet testwallet >/dev/null 2>&1 || true
  btc loadwallet testwallet >/dev/null 2>&1 || true
}

ensure_coinbase_utxo() {
  local count
  count="$(btc listunspent | jq 'length')"
  if [ "${count:-0}" -eq 0 ]; then
    local addr
    addr="$(btc getnewaddress)"
    btc generatetoaddress 101 "$addr" >/dev/null
  fi
}

new_confirmed_utxo() {
  # Create a new UTXO by sending to a fresh address and mining 1 block.
  # Prints: "<txid>:<vout>"
  local amount_btc="${1:?amount_btc}"
  local addr txid
  addr="$(btc getnewaddress)"
  txid="$(btc sendtoaddress "$addr" "$amount_btc")"
  btc generatetoaddress 1 "$(btc getnewaddress)" >/dev/null
  local vout
  vout="$(btc listunspent | jq -r --arg txid "$txid" '.[] | select(.txid==$txid) | .vout' | head -n 1)"
  echo "${txid}:${vout}"
}

rawtx_of_utxo() {
  local utxo_id="${1:?utxo_id}"
  local txid="${utxo_id%%:*}"
  btc getrawtransaction "$txid"
}

main() {
  ensure_wallet
  ensure_coinbase_utxo

  echo "regtest_chain=$(btc getblockchaininfo | jq -r .chain)"

  # Control + seed UTXOs (single wallet, but treated as different parties by using different UTXOs).
  seed_utxo="$(new_confirmed_utxo 0.10)"
  buyer_control_utxo="$(new_confirmed_utxo 0.11)"
  seller_control_utxo="$(new_confirmed_utxo 0.12)"

  export seed_utxo buyer_control_utxo seller_control_utxo
  export amount_sats=1000
  export expiry_height=999999

  # App binary (WASI Wasm).
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  pushd "$root/charms-escrow-app" >/dev/null
  cargo build --release --target wasm32-wasip1 >/dev/null
  APP_BIN="$root/charms-escrow-app/target/wasm32-wasip1/release/charms-escrow-app.wasm"
  popd >/dev/null

  export app_vk
  app_vk="$(charms app vk "$APP_BIN")"
  export app_id
  app_id="$(echo -n "$seed_utxo" | sha256_hex)"

  # Addresses (arbitrary; regtest address format is fine for spell check).
  export addr_escrow addr_escrow_next
  addr_escrow="$(btc getnewaddress)"
  addr_escrow_next="$(btc getnewaddress)"

  # For spell check, prev_txs must include transactions creating *every* input UTXO.
  prev_seed="$(rawtx_of_utxo "$seed_utxo")"
  prev_buyer="$(rawtx_of_utxo "$buyer_control_utxo")"
  prev_seller="$(rawtx_of_utxo "$seller_control_utxo")"

  echo "checking: create"
  envsubst < "$root/spells/create.yaml" | charms spell check --app-bins="$APP_BIN" --prev-txs="$prev_seed" >/dev/null
  echo "ok: create"

  # Note: on regtest we cannot validate multi-step state transitions via `charms spell check`
  # because the previous transactions creating Charms-bearing UTXOs are not available without
  # a full prove/cast + broadcast flow on a supported network.
  # We still validate transition rules via unit tests.
  echo "running: contract unit tests"
  pushd "$root/charms-escrow-app" >/dev/null
  cargo test -q
  popd >/dev/null

  echo "DONE"
  echo "seed_utxo=$seed_utxo"
  echo "buyer_control_utxo=$buyer_control_utxo"
  echo "seller_control_utxo=$seller_control_utxo"
}

main "$@"
