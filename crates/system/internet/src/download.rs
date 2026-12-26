use reqwest::header::LOCATION;
use reqwest::{Client, Response};
use url::Url;

use crate::Error;
use crate::address::on_internet;

const MAX_REDIRECTS: usize = 10;

/// Downloads a file of up to `limit` bytes. An address on the computer or its network is refused,
/// also after a redirect.
pub async fn download(client: &Client, address: &str, limit: usize) -> Result<Vec<u8>, Error> {
    let mut url = Url::parse(address)?;
    for _ in 0..=MAX_REDIRECTS {
        if !on_internet(&url) {
            return Err("the address isn't on the internet".into());
        }
        let response = client
            .get(url.clone())
            .send()
            .await
            .map_err(reqwest::Error::without_url)?;
        let Some(location) = response
            .headers()
            .get(LOCATION)
            .filter(|_| response.status().is_redirection())
        else {
            return read(response, limit).await;
        };
        url = url.join(location.to_str()?)?;
    }
    Err("it redirects too often".into())
}

async fn read(response: Response, limit: usize) -> Result<Vec<u8>, Error> {
    let mut response = response
        .error_for_status()
        .map_err(reqwest::Error::without_url)?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(reqwest::Error::without_url)?
    {
        if bytes.len() + chunk.len() > limit {
            return Err("the file is too large".into());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}
