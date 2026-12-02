use std::{collections::HashMap, env};

use anyhow::Result;
use reqwest::header::COOKIE;

pub async fn load_input(url: &str) -> Result<String> {
    let session_key = env::var("SESSION").expect("No SESSION env");

    let client = reqwest::Client::new();
    let resp = client
        .get(url)
        .header(COOKIE, format!("session={}", session_key))
        .send()
        .await?
        .text()
        .await?;

    Ok(resp)
}
