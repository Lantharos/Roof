use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use i18n::t;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, LOCATION};
use reqwest::{Client, Method, Url, redirect};
use serde::Deserialize;
use serde_json::json;
use tokio::runtime::{Builder, Runtime};
use tokio::task::AbortHandle;

use crate::inbox::{Message, Outbox};

const MAX_BYTES: usize = 4 << 20;
const MAX_REDIRECTS: usize = 20;
const MAX_IN_FLIGHT: usize = 32;

#[derive(Deserialize)]
pub(super) struct Request {
    url: String,
    hosts: Vec<String>,
    weather: bool,
    method: Option<String>,
    body: Option<String>,
    headers: Option<HashMap<String, String>>,
    timeout: Option<f64>,
}

struct Worker {
    runtime: Runtime,
    client: Client,
}

struct SafeResolver;

fn public_ipv4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();
    !(ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_unspecified()
        || ip.is_multicast()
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

fn allowed_ip(host: &str, ip: IpAddr) -> bool {
    if matches!(host, "localhost" | "127.0.0.1" | "::1") {
        return ip.is_loopback();
    }
    match ip {
        IpAddr::V4(v4) => public_ipv4(v4),
        IpAddr::V6(v6) => public_ipv6(v6),
    }
}

impl Resolve for SafeResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addrs: Vec<SocketAddr> = tokio::task::spawn_blocking(move || {
                let resolved = (host.as_str(), 0).to_socket_addrs()?;
                let mut filtered = Vec::new();
                for addr in resolved {
                    if !allowed_ip(&host, addr.ip()) {
                        return Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            "address is not reachable",
                        ));
                    }
                    filtered.push(addr);
                }
                if filtered.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::NotFound,
                        "no addresses resolved",
                    ));
                }
                Ok(filtered)
            })
            .await
            .map_err(|error| Box::new(error) as Box<dyn std::error::Error + Send + Sync>)?
            .map_err(|error| Box::new(error) as Box<dyn std::error::Error + Send + Sync>)?;
            let iter: Addrs = Box::new(addrs.into_iter());
            Ok(iter)
        })
    }
}

impl Worker {
    fn start() -> Result<Self, String> {
        let runtime = Builder::new_multi_thread()
            .worker_threads(1)
            .thread_name("extension-network")
            .enable_all()
            .build()
            .map_err(|err| err.to_string())?;
        let client = Client::builder()
            .user_agent("Luft")
            .redirect(redirect::Policy::none())
            .dns_resolver(Arc::new(SafeResolver))
            .build()
            .map_err(|err| err.to_string())?;
        Ok(Self { runtime, client })
    }
}

#[derive(Default)]
pub(super) struct Network {
    worker: Option<Worker>,
    active: HashMap<u64, AbortHandle>,
}

impl Network {
    pub fn fetch(&mut self, id: u64, request: Request, outbox: Outbox) -> Result<(), String> {
        if self.active.len() >= MAX_IN_FLIGHT {
            return Err(t!(crate::L10N, "extension-network-busy"));
        }
        let seconds = request.timeout.unwrap_or(20.0);
        let timeout = Duration::try_from_secs_f64(seconds).map_err(|e| e.to_string())?;
        if self.worker.is_none() {
            self.worker = Some(Worker::start()?);
        }
        let worker = self.worker.as_ref().expect("network worker started");
        let client = worker.client.clone();
        let task = worker.runtime.spawn(async move {
            let result = tokio::time::timeout(timeout, request.send(&client)).await;
            match result.unwrap_or_else(|_| Err(t!(crate::L10N, "extension-network-timeout"))) {
                Ok(reply) => outbox.send(Message::Event(id, reply)),
                Err(error) => outbox.send(Message::Failed(id, error)),
            }
        });
        self.active.insert(id, task.abort_handle());
        Ok(())
    }

    pub fn finish(&mut self, id: u64) {
        if let Some(task) = self.active.remove(&id) {
            task.abort();
        }
    }
}

fn allowed(url: &Url, hosts: &[String]) -> Result<(), String> {
    let host = url
        .host_str()
        .ok_or_else(|| t!(crate::L10N, "extension-network-invalid"))?;
    let with_port = format!(
        "{host}:{}",
        url.port_or_known_default()
            .ok_or_else(|| t!(crate::L10N, "extension-network-invalid"))?
    );
    let named = hosts
        .iter()
        .any(|name| name == &with_port || (url.port().is_none() && name == host));
    let secure = url.scheme() == "https"
        || (url.scheme() == "http" && matches!(host, "127.0.0.1" | "localhost"));
    if !named || !secure || !url.username().is_empty() || url.password().is_some() {
        return Err(t!(crate::L10N, "extension-network-blocked"));
    }
    Ok(())
}

fn headers(entries: HashMap<String, String>) -> Result<HeaderMap, String> {
    let mut result = HeaderMap::new();
    for (name, value) in entries {
        let name = HeaderName::try_from(name).map_err(|e| e.to_string())?;
        match name.as_str() {
            "host"
            | "connection"
            | "content-length"
            | "transfer-encoding"
            | "proxy-authorization"
            | "upgrade" => {
                return Err(t!(
                    crate::L10N,
                    "extension-network-header",
                    header = name.as_str()
                ));
            }
            _ => result.insert(
                name,
                HeaderValue::try_from(value).map_err(|e| e.to_string())?,
            ),
        };
    }
    Ok(result)
}

impl Request {
    async fn send(self, client: &Client) -> Result<String, String> {
        let mut url = Url::parse(&self.url).map_err(|e| e.to_string())?;
        allowed(&url, &self.hosts)?;
        let mut method = match self.method.as_deref().unwrap_or("GET") {
            "GET" => Method::GET,
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "PATCH" => Method::PATCH,
            "DELETE" => Method::DELETE,
            _ => return Err(t!(crate::L10N, "extension-network-method")),
        };
        let mut sent = headers(self.headers.unwrap_or_default())?;
        let mut body = self.body;
        let mut redirects = 0;
        loop {
            let mut request = client
                .request(method.clone(), url.clone())
                .headers(sent.clone());
            if let Some(text) = &body {
                request = request.body(text.clone());
            }
            let response = request
                .send()
                .await
                .map_err(|e| e.without_url().to_string())?;
            if self.weather {
                if response.status() != 200 {
                    return Err(t!(crate::L10N, "extension-network-weather"));
                }
                return read(response, 8192).await;
            }
            let status = response.status().as_u16();
            let as_get = status == 303
                || (status == 302 && method != Method::GET)
                || (status == 301 && method == Method::POST);
            let follow =
                as_get || (method == Method::GET && matches!(status, 301 | 302 | 307 | 308));
            let Some(location) = response.headers().get(LOCATION).filter(|_| follow) else {
                return read(response, MAX_BYTES).await;
            };
            if redirects == MAX_REDIRECTS {
                return Err(t!(crate::L10N, "extension-network-redirects"));
            }
            redirects += 1;
            let next = url
                .join(location.to_str().map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            allowed(&next, &self.hosts)?;
            if url.origin() != next.origin() {
                sent.remove("authorization");
                sent.remove("cookie");
            }
            if as_get {
                method = Method::GET;
                body = None;
                sent = sent
                    .into_iter()
                    .filter_map(|(name, value)| {
                        let name = name?;
                        (!name.as_str().starts_with("content-")).then_some((name, value))
                    })
                    .collect();
            }
            url = next;
        }
    }
}

async fn read(mut response: reqwest::Response, limit: usize) -> Result<String, String> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > limit {
            return Err(t!(
                crate::L10N,
                "extension-network-size",
                limit = limit.to_string()
            ));
        }
        bytes.extend_from_slice(&chunk);
    }
    let headers: HashMap<_, _> = response
        .headers()
        .iter()
        .map(|(name, value)| (name.as_str(), String::from_utf8_lossy(value.as_bytes())))
        .collect();
    Ok(json!({
        "status":response.status().as_u16(),
        "ok":response.status().is_success(),
        "headers":headers,
        "text":String::from_utf8_lossy(&bytes),
    })
    .to_string())
}
