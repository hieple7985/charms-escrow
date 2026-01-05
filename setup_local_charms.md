# Local setup (Charms, Rust) — Unblock Checklist

Purpose: get to a **verifiable**, non-mock Charms flow (build app Wasm, verify a spell, and prepare txs) following the official Charms repo guides.

## Source of truth

- Repo: https://github.com/CharmsDev/charms
- Guide: https://github.com/CharmsDev/charms/blob/main/hello-world.md
- Examples: https://github.com/CharmsDev/charms/tree/main/example-projects

## 0) Install prerequisites

### Rust toolchain

Install Rust (via rustup), then verify:

- `rustc --version`
- `cargo --version`

Add WASI target used by Charms example apps:

- `rustup target add wasm32-wasip1`

### Bitcoin Core

Install Bitcoin Core v22+ (macOS example from Charms guide):

- `brew install bitcoin`

Verify:

- `bitcoind --version`
- `bitcoin-cli --version`

### jq

Already used by Charms workflows:

- `brew install jq`

## 1) Configure bitcoind for testnet4

Edit `bitcoin.conf`:

- macOS: `~/Library/Application Support/Bitcoin/bitcoin.conf`
- Linux: `~/.bitcoin/bitcoin.conf`

Required (per `hello-world.md`):

```
server=1
testnet4=1
txindex=1
addresstype=bech32m
changetype=bech32m
```

Convenience:

- `alias b=bitcoin-cli`

Create/load a wallet:

- `b createwallet testwallet`
- `b loadwallet testwallet`

## 2) Get test BTC (testnet4)

- `addr=$(b getnewaddress)`
- Faucet: https://mempool.space/testnet4/faucet

Get **>= 50,000 sats** and ensure you have **multiple UTXOs** (tap faucet multiple times or self-send).

### If the faucet is unreachable: use regtest (local mining)

If you can’t access the testnet4 faucet, you can still do a **non-mock** workflow locally on regtest (real tx
construction + signing + validation, but private network).

1) Stop any running node:
- `bitcoin-cli stop` (ignore errors if not running)

2) Start regtest:
- Prefer an isolated data dir so you never accidentally sync mainnet/testnet:
  - `mkdir -p "$HOME/bitcoin-regtest"`
  - `bitcoind -regtest -daemon -datadir="$HOME/bitcoin-regtest" -fallbackfee=0.0002 -txindex=1`

3) Use regtest RPC:
- `alias b='bitcoin-cli -regtest -datadir=$HOME/bitcoin-regtest'`

4) Create/load wallet:
- `b createwallet testwallet`
- `b loadwallet testwallet` (or ignore “already loaded”)

5) Mine coins to yourself:
- `addr=$(b getnewaddress)`
- `b generatetoaddress 101 $addr`

6) Verify UTXOs exist:
- `b listunspent | jq 'length'`

## 3) Install Charms CLI

From Charms README:

```
export CARGO_TARGET_DIR=$(mktemp -d)/target
cargo install --locked charms
```

Verify:

- `charms --help`

### Important: CLI version differences

The upstream guide `hello-world.md` references `charms wallet cast`, which exists in **Charms CLI v0.3.0**.
Newer Charms CLI versions (e.g. `0.10.x`) may not include the same subcommands.

On this machine we keep both:
- `charms` → current (v0.10.2)
- `charms03` → pinned v0.3.0 (has `wallet cast`)

## 4) Sanity check: run the official “hello world” flow

Follow `hello-world.md` to:

- `charms app new my-token`
- `charms app vk`
- `charms app build`
- `charms spell check` (fast local verification)
- `charms03 wallet cast ...` (creates + signs commit/execute txs)
- `b submitpackage ...` (broadcast package)

### Notes for this machine (important)

- `charms spell prove` / `charms03 wallet cast` target **Bitcoin testnet/mainnet** networks (address parsing rejects `bcrt...` regtest addresses).
  - Use **regtest** to unblock contract logic with `charms spell check`.
  - For real proving + tx packaging, you’ll need a **testnet** address/UTXO (or restore faucet access via VPN/hotspot or ask the community for testnet coins).
- `charms app new` template may require a small fix to compile against current `charms-sdk`:
  - If you see `UtxoId::from_str` compile error, add `use std::str::FromStr;` to the app’s `src/lib.rs`.

## 5) Apply to this project (Charms Escrow)

This repo has a starter contract crate:

- `programmes/04_the_bos_hackathon/3_dev/charms_ascrow/charms-escrow-app/`

Next:

1) Make it compile to Wasm (WASI P1) like the Charms examples.
2) Add `spells/` for escrow flows (create/fund/release/refund).
3) Use `charms spell check` and `charms wallet cast` to produce **verifiable artefacts** (txids, package hex).

## Notes / risks

- If `charms wallet cast` is too slow (Charms docs mention it may take long and require Docker), keep `spell check` working early, then run `cast` overnight.
