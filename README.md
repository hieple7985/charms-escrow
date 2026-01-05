# 3_dev/charms_ascrow

Charms Escrow (Rust) implementation workspace.

## Scope

- Build with Charms SDK in Rust (no mocked state transitions).
- Minimal UI + API for the end-to-end escrow flow.

## Quickstart (regtest)

1) Start an isolated regtest node:
   - `mkdir -p "$HOME/bitcoin-regtest"`
   - `bitcoind -regtest -daemon -datadir="$HOME/bitcoin-regtest" -fallbackfee=0.0002 -txindex=1`
2) Run the smoke test from repo root:
   - `bash programmes/04_the_bos_hackathon/3_dev/charms_ascrow/scripts/regtest_smoketest.sh`

## Next steps

- Build and run locally (once Rust deps are available):
  - `cargo run -p escrow-service` (starts on `127.0.0.1:8080`)
  - Open `http://127.0.0.1:8080/`
- Replace the placeholder in-memory flow with Charms SDK (Rust) transactions + verifiable artefacts (txid/proof).
- Use `charms-escrow-app/` for the onchain/contract layer (mirrors `CharmsDev/charms` example projects).
- Track execution in `tasklist.md` and `backlog.md`.
- Setup notes: `setup_local_charms.md`.

## Regtest development

Run a local contract/spell smoke-test (requires a running regtest node at `BITCOIN_REGTEST_DATADIR`):

- `bash scripts/regtest_smoketest.sh`
