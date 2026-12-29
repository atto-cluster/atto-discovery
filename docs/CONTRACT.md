# Contract: atto-discovery

`src/lib.rs` promotes the contract model from `tests/model.rs` into the public
API. Semantics are identical to the model; this page records the public surface.

## Types

- `Credential` — `Valid`, `Expired`, `Unknown`. The credential state at
  registration time.
- `Peer` — `{ address: String, incarnation: u64, suspect: bool }`. A
  membership entry. A suspect peer is still reachable and still counted.
- `RegisterError` — `Unauthenticated(Credential)` or
  `Fenced(existing_incarnation)`. Why a registration was refused.

## PeerTable

The peer table, keyed by node id. Bounded membership: the table grows with
peers, not with events.

- `new()` — empty table.
- `register(id, address, incarnation, cred) -> Result<(), RegisterError>` —
  unauthenticated claims are rejected first (`Unauthenticated`); then the
  incarnation fence applies: a strictly newer incarnation replaces the entry
  and clears suspicion, an equal or older incarnation is `Fenced(existing)`.
- `suspect(id) -> bool` — mark a peer suspect without removing it.
  Suspicion is not death: the peer stays reachable and counted. `false` if
  the peer is unknown; suspecting an unknown peer creates nothing.
- `reachable(id) -> bool` — suspects are alive; only absence (or replacement
  by a higher incarnation) removes a peer.
- `incarnation(id) -> Option<u64>` — the recorded incarnation, if known.
- `peer(id) -> Option<&Peer>` — inspect a membership entry.
- `size()` — membership grows with peers, not with events.

## Tests

- `tests/model.rs` — the normative rules (unchanged).
- `tests/impl.rs` — promotion-level checks: authentication precedes the
  incarnation fence; replacement updates the address and clears suspicion;
  events never grow the table; a seeded dual-table membership trace replays
  identically.