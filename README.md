# OotlePass
Private memberships and subscriptions on Tari Ootle (Patreon/Substack-style, no custodian).
- `src/lib.rs`: Rust/WASM template (current MVP: fixed-price pass purchase that mints a membership NFT; subscription claim/cancel logic is planned and shown in the simulation only).
- `docs/index.html`: static demo (simulation mode; GitHub Pages).
## Borrowed
Sapient wallet / ootle-sdk-ts for signing; capped allowance idea from Familiar; challenge-gate idea from Haunted Passport.
## New (demo shows; on-chain portion partial)
Recurring per-period pull-payment cap, cancel+refund, tiered membership badges, embeddable gate.
## Status
MVP: template compiles (`cargo check`); full tests and testnet deploy not completed. Demo is a simulation.
MIT licensed.
