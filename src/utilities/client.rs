use super::definition::Args;
use anyhow::{Context, Result};
use reqwest::{redirect::Policy, Client, ClientBuilder};
use std::time::Duration;

pub fn build(args: &Args) -> Result<Client> {
    let mut b = ClientBuilder::new()
        .timeout(Duration::from_secs(args.timeout.unwrap_or(10)))
        .redirect(if args.redirects {
            Policy::limited(10)
        } else {
            Policy::none()
        })
        .pool_idle_timeout(Duration::from_secs(30))
        .user_agent(concat!("GoogleCrawlBot/", env!("CARGO_PKG_VERSION")))
        .danger_accept_invalid_certs(args.insecure);

    if args.http2 {
        b = b.http2_prior_knowledge();
    }
    if let Some(proxy) = &args.proxy {
        b = b.proxy(reqwest::Proxy::all(proxy).context("invalid proxy URL")?);
    }
    if let (Some(cert), Some(key)) = (&args.client_cert, &args.client_key) {
        let cert = std::fs::read(cert).context("reading client certificate")?;
        let key = std::fs::read(key).context("reading client key")?;
        let mut pem = cert;
        pem.extend(key);
        b = b.identity(reqwest::Identity::from_pem(&pem).context("parsing client identity PEM")?);
    }
    Ok(b.build()?)
}
