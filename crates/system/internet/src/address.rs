use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use url::{Host, Url};

use crate::Error;

const THIS_COMPUTER: &str = "localhost";

pub(crate) struct Resolver;

impl Resolve for Resolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addresses = tokio::task::spawn_blocking(move || resolve(&host)).await??;
            Ok::<Addrs, Error>(Box::new(addresses.into_iter()))
        })
    }
}

fn resolve(host: &str) -> io::Result<Vec<SocketAddr>> {
    let addresses: Vec<_> = (host, 0).to_socket_addrs()?.collect();
    if addresses.iter().all(|address| allowed(host, address.ip())) {
        Ok(addresses)
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "address is not reachable",
        ))
    }
}

fn allowed(host: &str, ip: IpAddr) -> bool {
    if host == THIS_COMPUTER {
        return ip.is_loopback();
    }
    match ip {
        IpAddr::V4(ip) => public_ipv4(ip),
        IpAddr::V6(ip) => public_ipv6(ip),
    }
}

/// Whether an address is on the internet, as far as it says. Names are checked again when they
/// are resolved.
pub(crate) fn on_internet(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && match url.host() {
            Some(Host::Domain(name)) => name != THIS_COMPUTER,
            Some(Host::Ipv4(ip)) => public_ipv4(ip),
            Some(Host::Ipv6(ip)) => public_ipv6(ip),
            None => false,
        }
}

fn public_ipv4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || octets[0] == 0
        || (octets[0] == 100 && (octets[1] & 0b1100_0000) == 64)
        || (octets[0] == 192 && octets[1] == 0 && octets[2] == 0)
        || (octets[0] == 198 && (octets[1] == 18 || octets[1] == 19))
        || octets[0] >= 240)
}

fn public_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = ip.to_ipv4_mapped() {
        return public_ipv4(v4);
    }
    let segments = ip.segments();
    !(ip.is_loopback()
        || ip.is_unspecified()
        || ip.is_multicast()
        || (segments[0] & 0xfe00) == 0xfc00
        || (segments[0] & 0xffc0) == 0xfe80
        || (segments[0] == 0x2001 && segments[1] == 0x0db8))
}

#[cfg(test)]
mod tests {
    use url::Url;

    use super::on_internet;

    #[test]
    fn only_the_internet_is_reached() {
        for (address, reached) in [
            ("https://i.scdn.co/image/cover", true),
            ("http://93.184.215.14/cover.png", true),
            ("http://localhost:8080/", false),
            ("http://127.1/", false),
            ("http://2130706433/", false),
            ("http://192.168.1.1/reboot", false),
            ("http://169.254.169.254/latest", false),
            ("http://[::1]/", false),
            ("http://[::ffff:10.0.0.1]/", false),
            ("http://[fe80::1]/", false),
            ("ftp://example.org/cover.png", false),
        ] {
            let url = Url::parse(address).expect("an address");
            assert_eq!(on_internet(&url), reached, "{address}");
        }
    }
}
