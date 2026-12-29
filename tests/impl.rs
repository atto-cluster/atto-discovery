//! Implementation checks for `atto-discovery` under the public API: they
//! complement `tests/model.rs` (which owns the normative rules) by
//! exercising promotion-level behavior — check precedence, entry
//! replacement, bounded growth under suspicion, and a seeded membership
//! trace with replay.

use atto_discovery::{Credential, PeerTable, RegisterError};

/// Deterministic generator (fleet LCG), local to this test file: the
/// discovery model has no LCG of its own.
struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Lcg {
        Lcg(seed)
    }
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 33
    }
}

/// Authentication is checked before the incarnation fence: an expired
/// credential for a known peer is `Unauthenticated`, never `Fenced`.
#[test]
fn authentication_precedes_the_incarnation_fence() {
    let mut t = PeerTable::new();
    t.register(1, "a:1", 5, Credential::Valid).unwrap();
    assert_eq!(
        t.register(1, "a:1", 9, Credential::Expired),
        Err(RegisterError::Unauthenticated(Credential::Expired))
    );
    // The fence then applies to valid credentials: equal or older loses.
    assert_eq!(
        t.register(1, "a:1", 5, Credential::Valid),
        Err(RegisterError::Fenced(5))
    );
    assert_eq!(t.incarnation(1), Some(5));
}

/// A strictly newer incarnation replaces the whole entry: the address is
/// updated and suspicion is cleared.
#[test]
fn replacement_updates_address_and_clears_suspicion() {
    let mut t = PeerTable::new();
    t.register(2, "old:1", 1, Credential::Valid).unwrap();
    assert!(t.suspect(2));
    t.register(2, "new:2", 2, Credential::Valid).unwrap();
    let p = t.peer(2).unwrap();
    assert_eq!(p.address, "new:2");
    assert_eq!(p.incarnation, 2);
    assert!(!p.suspect);
}

/// Suspecting or fencing unknown peers never creates entries: membership
/// grows with peers, not with events.
#[test]
fn events_never_grow_the_table() {
    let mut t = PeerTable::new();
    assert!(!t.suspect(99));
    assert_eq!(t.size(), 0);
    for i in 0..5 {
        t.register(i, "x", 1, Credential::Valid).unwrap();
    }
    for _ in 0..50 {
        let _ = t.suspect(0);
        let _ = t.suspect(99);
        let _ = t.register(1, "x", 1, Credential::Valid); // fenced
    }
    assert_eq!(t.size(), 5);
    for i in 0..5 {
        assert!(t.reachable(i));
    }
}

/// Seeded trace: drive two identically seeded tables with the same LCG of
/// register/suspect operations and require the final membership states to
/// be identical — the API is deterministic.
#[test]
fn seeded_membership_traces_replay() {
    let mut a = Lcg::new(7);
    let mut ta = PeerTable::new();
    let mut tb = PeerTable::new();
    for _ in 0..40 {
        let id = a.next() % 8;
        let inc = 1 + a.next() % 3;
        let cred = if a.next() % 4 == 0 {
            Credential::Expired
        } else {
            Credential::Valid
        };
        let ra = ta.register(id, &format!("a:{id}"), inc, cred);
        let rb = tb.register(id, &format!("a:{id}"), inc, cred);
        assert_eq!(ra.is_ok(), rb.is_ok());
        if a.next() % 3 == 0 {
            assert_eq!(ta.suspect(id), tb.suspect(id));
        }
    }
    let state_a: Vec<_> = (0..8).map(|i| ta.peer(i).cloned()).collect();
    let state_b: Vec<_> = (0..8).map(|i| tb.peer(i).cloned()).collect();
    assert_eq!(state_a, state_b);
    assert_eq!(ta.size(), tb.size());
    assert!(ta.size() > 0);
}