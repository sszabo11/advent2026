use std::collections::{HashMap, HashSet};

use advent2026::input::load_input;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let url = "https://adventofcode.com/2026/day/1/input";

    let input = load_input(url).await.unwrap();

    let mut counter = HashMap::new();

    let parsed: Vec<u32> = input
        .split("\n")
        .filter(|n| n.len() > 0)
        .map(|n| n.parse::<u32>().unwrap())
        .collect();

    for v in parsed.iter() {
        if let Some(val) = counter.get(v) {
            counter.insert(*v, val + 1);
        } else {
            counter.insert(*v, 1);
        }
    }

    let mut c: Vec<(&u32, &i32)> = counter.iter().collect();
    c.sort_by_key(|(_v, freq)| freq.abs());

    let len = c.len();
    let product = c[len - 1].0 * c[len - 2].0 * c[len - 3].0;
    println!("product: {:?}", product);

    Ok(())
}
