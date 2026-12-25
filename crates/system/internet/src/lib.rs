mod address;
mod download;

use std::sync::Arc;

use reqwest::{Client, redirect};

pub use download::download;

pub type Error = Box<dyn std::error::Error + Send + Sync>;

/// A client that refuses names leading to the computer's own network, and leaves redirects to the
/// caller to check.
pub fn client() -> reqwest::Result<Client> {
    Client::builder()
        .user_agent("Luft")
        .redirect(redirect::Policy::none())
        .dns_resolver(Arc::new(address::Resolver))
        .build()
}
