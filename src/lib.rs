//! Public API for `atto-discovery`, promoted from the contract model in
//! `tests/model.rs`: authenticated peers, suspicion that is not death, and
//! incarnations that always win.

use std::collections::BTreeMap;

/// Peer credential state at registration time.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Credential {
    Valid,
    Expired,
    Unknown,
}

/// A membership entry. A suspect peer is still reachable and still counted.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Peer {
    pub address: String,
    pub incarnation: u64,
    pub suspect: bool,
}

/// Why a registration was refused.
#[derive(Debug, PartialEq, Eq)]
pub enum RegisterError {
    Unauthenticated(Credential),
    /// Existing incarnation is newer than the claim.
    Fenced(u64),
}

/// The peer table. A registration with a strictly newer incarnation
/// replaces the entry and clears suspicion; an equal or older incarnation
/// is fenced.
#[derive(Debug, Clone, Default)]
pub struct PeerTable {
    peers: BTreeMap<u64, Peer>,
}

impl PeerTable {
    /// An empty table.
    pub fn new() -> PeerTable {
        PeerTable {
            peers: BTreeMap::new(),
        }
    }

    /// Register or replace a peer. Unauthenticated claims are rejected
    /// first; then the incarnation fence applies.
    pub fn register(
        &mut self,
        id: u64,
        address: &str,
        incarnation: u64,
        cred: Credential,
    ) -> Result<(), RegisterError> {
        if cred != Credential::Valid {
            return Err(RegisterError::Unauthenticated(cred));
        }
        if let Some(existing) = self.peers.get(&id) {
            if incarnation <= existing.incarnation {
                return Err(RegisterError::Fenced(existing.incarnation));
            }
        }
        // Newer incarnation wins: replaces the entry and clears suspicion.
        self.peers.insert(
            id,
            Peer {
                address: address.to_string(),
                incarnation,
                suspect: false,
            },
        );
        Ok(())
    }

    /// Suspicion marks a peer without removing it: a suspect peer is still
    /// reachable and still counted (suspicion is not death).
    pub fn suspect(&mut self, id: u64) -> bool {
        match self.peers.get_mut(&id) {
            Some(p) => {
                p.suspect = true;
                true
            }
            None => false,
        }
    }

    /// Reachability: suspects are alive. Only absence from the table (or a
    /// higher incarnation replacing the entry) removes a peer.
    pub fn reachable(&self, id: u64) -> bool {
        self.peers.get(&id).is_some()
    }

    /// The recorded incarnation, if the peer is known.
    pub fn incarnation(&self, id: u64) -> Option<u64> {
        self.peers.get(&id).map(|p| p.incarnation)
    }

    /// Inspect a membership entry.
    pub fn peer(&self, id: u64) -> Option<&Peer> {
        self.peers.get(&id)
    }

    /// Membership grows with peers, not with events.
    pub fn size(&self) -> usize {
        self.peers.len()
    }
}
pub mod seeds;
