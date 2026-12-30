//! Resolve only the transport address. The caller must still authenticate
//! the pinned certificate for the configured voter slot.
use std::{io, net::{SocketAddr, ToSocketAddrs}};

#[derive(Clone, Debug)]
pub struct Seed(String);

impl Seed {
    pub fn parse(name: &str) -> io::Result<Self> {
        let bad = || io::Error::from(io::ErrorKind::InvalidInput);
        let (host, port) = name.rsplit_once(':').ok_or_else(bad)?;
        if host.is_empty() || name.len() > 260 || name.bytes().any(|c| c <= 32 || c >= 127)
            || port.parse::<u16>().map_err(|_| bad())? == 0 {
            return Err(bad());
        }
        Ok(Self(name.to_owned()))
    }

    pub fn resolve(&self) -> io::Result<Vec<SocketAddr>> {
        let mut result = Vec::new();
        for a in self.0.to_socket_addrs()?.take(16) {
            if !a.ip().is_unspecified() && !a.ip().is_multicast() && !result.contains(&a) {
                result.push(a);
            }
        }
        if result.is_empty() { return Err(io::ErrorKind::AddrNotAvailable.into()); }
        Ok(result)
    }

    pub fn select<T>(&self, mut authenticate: impl FnMut(SocketAddr) -> Option<T>) -> Option<T> {
        self.resolve().ok()?.into_iter().find_map(&mut authenticate)
    }
}

/// Each line defines one stable identity. Never sort or collapse voter slots.
pub fn voters(input: &str) -> io::Result<[Seed; 5]> {
    let mut lines = input.lines();
    let mut seeds = Vec::new();
    for _ in 0..5 {
        let line = lines.next().ok_or(io::ErrorKind::InvalidInput)?;
        if seeds.iter().any(|s: &Seed| s.0 == line) { return Err(io::ErrorKind::InvalidInput.into()); }
        seeds.push(Seed::parse(line)?);
    }
    if lines.next().is_some() { return Err(io::ErrorKind::InvalidInput.into()); }
    seeds.try_into().map_err(|_| io::ErrorKind::InvalidInput.into())
}

#[test]
fn identity_slots_survive_dns_and_failed_authentication() {
    let names = "localhost:4101\n127.0.0.1:4102\n[::1]:4103\nlocalhost:4104\nlocalhost:4105";
    let s = voters(names).unwrap();
    for (i, seed) in s.iter().enumerate() {
        assert_eq!(seed.select(|a| Some(a.port())), Some(4101+i as u16));
        assert_eq!(seed.select(|_| None::<()>), None);
    }
    assert!(voters(&names.replace("4105", "4101")).is_err());
    assert!(voters(&format!("{names}\nlocalhost:4106")).is_err());
    assert!(voters("localhost:4101").is_err());
    assert!(Seed::parse("localhost:0").is_err());
    for s in ["0.0.0.0:1","[::]:1","224.1.1.1:1"] {
        assert!(Seed::parse(s).unwrap().resolve().is_err());
    }
}
