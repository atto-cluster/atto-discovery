# Testing

This repo is qualified by a Rust contract model plus an Atto fixture, per
the mandatory language policy in README.md: Rust and Atto are the only
implementation and testing languages, negative cases are required, skipped
cases never count as passing, and runs record exact revisions and outcomes.

## How to run

```bash
cargo test --all-targets
```

The CI contract workflow (`.github/workflows/contract.yml`) runs the same
command on every push and pull request.

## Rust contract model — `tests/model.rs`

A std-only model of the discovery contract: expiring registrations, stale
eviction, renewal and scoped lookup. Each rule carries a positive and a
negative case:

- `registrations_expire` — every entry carries a deadline; liveness is
  proven by renewal.
- `stale_entries_are_evicted` — an expired entry is removed, not kept.
- `renewal_refreshes_without_duplicating` — a heartbeat refreshes the
  same entry.
- `lookup_is_scoped` — a lookup resolves only within its scope.

Seeded tests use a deterministic LCG so a failure is replayable from the
same seed.

## Atto fixture — `atto/discovery.atto`

The same rules expressed in Atto. Marked NOT_EXECUTED: the Atto backend
for this repo is not yet verified, so the fixture is a written contract,
not a passing test, until a backend runs it. Outcomes will be recorded
here with the exact revision.

## Qualification areas

README.md names: expiry, eviction, renewal and scoped lookup. All four
are covered by the cases above.