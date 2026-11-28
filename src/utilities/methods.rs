use anyhow::{anyhow, Result};
use reqwest::{
    header::{HeaderName, HeaderValue, COOKIE},
    Client, Method, RequestBuilder,
};

use super::{definition::Args, general};

pub fn request(
    client: &Client,
    args: &Args,
    url: &str,
    pairs: &[(String, String)],
) -> Result<(RequestBuilder, Vec<(String, String)>)> {
    if url.is_empty() {
        return Err(anyhow!("empty URL"));
    }

    let method =
        Method::from_bytes(args.method.as_bytes()).map_err(|e| anyhow!("invalid method: {e}"))?;

    let mut req = client.request(method, url);
    let mut resolved_headers: Vec<(String, String)> = Vec::new();

    // ヘッダー名とヘッダー値を置換
    for header in &args.headers {
        let (name, value) = header
            .split_once(':')
            .ok_or_else(|| anyhow!("header must be Name: Value: {header}"))?;

        let name = general::replace_keywords(name.trim(), pairs)
            .trim()
            .to_string();

        let value = general::replace_keywords(value.trim(), pairs)
            .trim()
            .to_string();

        let header_name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|e| anyhow!("invalid header name '{name}': {e}"))?;

        let header_value = HeaderValue::from_str(&value)
            .map_err(|e| anyhow!("invalid header value for '{name}': {e}"))?;

        req = req.header(header_name, header_value);

        resolved_headers.push((name, value));
    }

    // Cookie値を置換
    if let Some(cookie) = &args.cookie {
        let cookie = general::replace_keywords(cookie, pairs);

        req = req.header(COOKIE, cookie.clone());

        resolved_headers.push(("Cookie".to_string(), cookie));
    }

    // POSTデータを置換
    if let Some(body) = &args.data {
        let body = general::replace_keywords(body, pairs);
        req = req.body(body);
    }

    Ok((req, resolved_headers))
}
