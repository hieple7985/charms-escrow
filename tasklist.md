# EC-04 — Tasklist (weekly)

## Week 1 — Product + skeleton

- Lock scope + demo narrative (Charms track)
- Define domain objects: escrow parties, states, transitions, authz rules
- Draft UI flow (Create → Detail → Actions) + API shape
- Use `https://github.com/CharmsDev/charms` as the source of truth (CLI + examples).
- Install the CLI and run the “hello world” flow (`hello-world.md`) end-to-end.
- Create the app contract crate (`charms-escrow-app/`) and build a Wasm binary (WASI P1).

## Week 2 — End-to-end escrow demo

- Implement create/deposit/release/refund flows
- Persist escrow metadata + audit events (SQLite)
- Add tx/proof references surfaced in UI + export (CSV/MD)
- Replace placeholders: enforce escrow transition rules inside the Charms app contract.

## Week 3 — Integration hardening (optional)

- Stabilize environment setup and deterministic demo
- Demo polish: empty states, error handling, one-click scenario reset

## Week 4 — Submission package

- Write final README + architecture diagram (simple)
- Record demo video + pitch deck
- Final consistency sweep (roadmap/status/links)
