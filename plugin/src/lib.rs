//! Stauri Market dApp: the coin list the Market page shows.
//!
//! The plugin has no network of its own. Stauri provides exactly one host function,
//! `http_get_json`, and it answers only the address below: see the host side in
//! `dev-host/` and, in Stauri itself, `src-tauri/src/dapps/`.
//!
//! Output matches `MarketCoin` in Stauri's `src/lib/status/api.ts`, so the UI bundle
//! can render it without a second conversion.

use extism_pdk::*;
use serde::{Deserialize, Serialize};

/// Narrow host-mediated HTTP, provided by Stauri.
///
/// The attribute takes the namespace from its argument; the default —
/// `extism:host/user` — is what the host registers under `with_function`.
#[host_fn]
extern "ExtismHost" {
    fn http_get_json(url: String) -> String;
}

/// The one address the host allows for this dApp.
const COINS_URL: &str = "https://api.coingecko.com/api/v3/coins/markets\
?vs_currency=usd&order=market_cap_desc&per_page=50&page=1&price_change_percentage=24h";

/// One row of the Market table. Field names are the wire format.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Coin {
    pub id: String,
    pub symbol: String,
    pub name: String,
    pub image: String,
    pub current_price: f64,
    pub market_cap: f64,
    pub total_volume: f64,
    pub price_change_percentage_24h: Option<f64>,
}

/// Exported to the host as `market_list`.
///
/// # Returns
/// The coin list as JSON, newest market data from the host's cached fetch.
#[plugin_fn]
pub fn market_list(_input: String) -> FnResult<Json<Vec<Coin>>> {
    // SAFETY: a host function call; the wrapper converts the payload both ways.
    let raw = unsafe { http_get_json(COINS_URL.to_string()) }?;
    let coins: Vec<Coin> = serde_json::from_str(&raw)
        .map_err(|e| Error::msg(format!("market payload is not a coin list: {e}")))?;
    Ok(Json(coins))
}
