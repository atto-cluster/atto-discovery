//! Contract model for discovery: authenticated peers, suspicion that is not
//! death, and incarnations that always win.
//!
//! Models the design constraints in README.md: authenticated peers,
//! suspicion not death, incarnation wins, and bounded membership state
//! (membership grows with peers, not with events).
use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Credential { Valid, Expired, Unknown }

#[derive(Debug, PartialEq, Eq, Clone)]
struct Peer {
    address: String,
    incarnation: u64,
    suspect: bool,
}

#[derive(Debug, PartialEq, Eq)]
enum RegisterError {
    Unauthenticated(Credential),
    Fenced(u64), // existing incarnation is newer than the claim
}

/// The peer table. A registration with a strictly newer incarnation
/// replaces the entry and clears suspicion; an equal or older incarnation
/// is fenced.
struct PeerTable {
    peers: BTreeMap<u64, Peer>,
}

impl PeerTable {
    fn register(&mut self, id: u64, address: &str, incarnation: u64, cred: Credential) -> Result<(), RegisterError> {
        if cred != Credential::Valid {
            return Err(RegisterError::Unauthenticated(cred));
        }
        if let Some(existing) = self.peers.get(&id) {
            if incarnation <= existing.incarnation {
                return Err(RegisterError::Fenced(existing.incarnation));
            }
        }
        // Newer incarnation wins: replaces the entry and clears suspicion.
        self.peers.insert(id, Peer { address: address.to_string(), incarnation, suspect: false });
        Ok(())
    }

    /// Suspicion marks a peer without removing it: a suspect peer is still
    /// reachable and still counted (suspicion is not death).
    fn suspect(&mut self, id: u64) -> bool {
        match self.peers.get_mut(&id) {
            Some(p) => { p.suspect = true; true }
            None => false,
        }
    }

    /// Reachability: suspects are alive. Only absence from the table (or a
    /// higher incarnation replacing the entry) removes a peer.
    fn reachable(&self, id: u64) -> bool {
        self.peers.get(&id).is_some()
    }

    fn incarnation(&self, id: u64) -> Option<u64> {
        self.peers.get(&id).map(|p| p.incarnation)
    }

    fn size(&self) -> usize {
        self.peers.len()
    }
}

#[test]
fn unauthenticated_peers_are_rejected() {
    let mut t = PeerTable { peers: BTreeMap::new() };
    assert_eq!(t.register(1, "a:1", 1, Credential::Unknown), Err(RegisterError::Unauthenticated(Credential::Unknown)));
    assert_eq!(t.register(1, "a:1", 1, Credential::Expired), Err(RegisterError::Unauthenticated(Credential::Expired)));
    assert!(!t.reachable(1));
    assert_eq!(t.register(1, "a:1", 1, Credential::Valid), Ok(()));
    assert!(t.reachable(1));
}

#[test]
fn newer_incarnation_wins_and_clears_suspicion() {
    let mut t = PeerTable { peers: BTreeMap::new() };
    t.register(1, "a:1", 1, Credential::Valid).unwrap();
    assert!(t.suspect(1));
    assert!(t.reachable(1)); // suspicion is not death
    // Re-registration with a newer incarnation: the peer is fresh again.
    assert_eq!(t.register(1, "a:2", 2, Credential::Valid), Ok(()));
    assert!(!t.peers[&1].suspect);
    assert_eq!(t.incarnation(1), Some(2));
    // An older or equal incarnation is fenced even with valid credentials.
    assert_eq!(t.register(1, "a:0", 1, Credential::Valid), Err(RegisterError::Fenced(2)));
    assert_eq!(t.register(1, "a:0", 2, Credential::Valid), Err(RegisterError::Fenced(2)));
    assert_eq!(t.incarnation(1), Some(2));
}

#[test]
fn suspicion_is_not_death_and_membership_stays_bounded() {
    let mut t = PeerTable { peers: BTreeMap::new() };
    for id in 0..10 {
        t.register(id, "x", id + 1, Credential::Valid).unwrap();
    }
    // Suspecting every peer does not evict any of them: membership grows
    // with peers, not with events.
    for id in 0..10 {
        assert!(t.suspect(id));
    }
    assert_eq!(t.size(), 10);
    for id in 0..10 {
        assert!(t.reachable(id));
    }
    // Only a re-registration with a newer incarnation replaces an entry —
    // repeated events for the same peer never grow the table.
    for _ in 0..100 {
        let _ = t.register(0, "x", 1, Credential::Valid); // fenced, no growth
        let _ = t.suspect(3);
    }
    assert_eq!(t.size(), 10);
}

#[test]
fn unknown_peers_fail_closed() {
    let mut t = PeerTable { peers: BTreeMap::new() };
    assert!(!t.reachable(99));
    assert_eq!(t.incarnation(99), None);
    assert!(!t.suspect(99));
}