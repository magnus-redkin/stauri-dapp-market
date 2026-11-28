//! Development host for the Market dApp.
//!
//! Reproduces what Stauri does when it runs a dApp, so the plugin and its UI can be
//! developed without rebuilding the application:
//!
//! * loads the plugin into an Extism sandbox with a memory cap and a fuel limit;
//! * registers one host function, `http_get_json`, which answers only CoinGecko's
//!   coin-list address — the plugin has no other way to reach the network;
//! * calls `market_list` and serves the result at `/api/market`;
//! * serves the built UI bundle from `ui/dist` on the same origin, which is how the
//!   isolated bundle works in Stauri too (the UI is a plain static document).
//!
//! Usage:
//!   cargo run --release -- --once            # print the JSON and exit
//!   cargo run --release -- --port 8099       # serve UI + /api/market
//!
//! Options: `--wasm PATH`, `--ui DIR`.

use extism::*;
use std::path::{Path, PathBuf};
use std::io::Read;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tiny_http::{Header, Response, Server};

/// The only address the host will fetch for this dApp.
const COINS_URL: &str = "https://api.coingecko.com/api/v3/coins/markets\
?vs_currency=usd&order=market_cap_desc&per_page=50&page=1&price_change_percentage=24h";

/// Coin data changes slowly enough for a one-minute cache; this is the same TTL as
/// Stauri's built-in Market page.
const CACHE_TTL: Duration = Duration::from_secs(60);

/// Fuel per plugin call: enough for parsing 50 coins, far from unbounded.
const FUEL_PER_CALL: u64 = 10_000_000;

/// Result cache shared between host-function calls. `UserData::get` hands out
/// `Arc<Mutex<Cache>>`, so the mutex is provided there and the type itself is the value.
type Cache = Option<(Instant, String)>;

host_fn!(http_get_json(user_data: Cache; url: String) -> String {
    if url != COINS_URL {
        return Err(Error::msg(format!(
            "host not allowed: {url} (this dApp may fetch only the coin list)"
        )));
    }
    let cache = user_data.get()?;
    {
        let guard = cache.lock().unwrap();
        if let Some((at, body)) = guard.as_ref() {
            if at.elapsed() < CACHE_TTL {
                return Ok(body.clone());
            }
        }
    }
    let body = fetch_coins()?;
    *cache.lock().unwrap() = Some((Instant::now(), body.clone()));
    Ok(body)
});

fn fetch_coins() -> Result<String, Error> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!(
            "Stauri-Market-dApp/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/magnus-redkin/stauri-market-dapp)"
        ))
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| Error::msg(format!("client: {e}")))?;
    let response = client
        .get(COINS_URL)
        .send()
        .map_err(|e| Error::msg(format!("request: {e}")))?;
    if !response.status().is_success() {
        return Err(Error::msg(format!("HTTP {}", response.status())));
    }
    response
        .text()
        .map_err(|e| Error::msg(format!("body: {e}")))
}

fn build_plugin(wasm: &Path) -> Result<Plugin, Error> {
    let manifest = Manifest::new([Wasm::file(wasm)]).with_memory_max(256);
    PluginBuilder::new(manifest)
        .with_fuel_limit(FUEL_PER_CALL)
        .with_function(
            "http_get_json",
            [ValType::I64],
            [ValType::I64],
            UserData::new(Cache::default()),
            http_get_json,
        )
        .with_wasi(false)
        .build()
}

/// Reads `{function, input}` from the request and calls that export.
fn call_function(plugin: &mut Plugin, request: &mut tiny_http::Request) -> Result<String, Error> {
    let mut raw = Vec::new();
    request
        .as_reader()
        .take(1 << 20)
        .read_to_end(&mut raw)
        .map_err(|e| Error::msg(format!("read: {e}")))?;
    let call: serde_json::Value =
        serde_json::from_slice(&raw).map_err(|e| Error::msg(format!("call: {e}")))?;
    let function = call
        .get("function")
        .and_then(|v| v.as_str())
        .ok_or_else(|| Error::msg("call: function is missing"))?;
    let input = call.get("input").and_then(|v| v.as_str()).unwrap_or_default();
    plugin.call::<&str, String>(function, input)
}

/// Calls `market_list`: the `--once` path prints this and exits.
fn market_json(plugin: &mut Plugin) -> Result<String, Error> {
    plugin.call::<&str, String>("market_list", "")
}

/// Content type for the files the UI bundle ships.
fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn respond(request: tiny_http::Request, body: Vec<u8>, mime: &str, status: u16) {
    let content_type = Header::from_bytes("Content-Type", mime).unwrap();
    let csp = Header::from_bytes(
        "Content-Security-Policy",
        "default-src 'self'; img-src 'self' https://coin-images.coingecko.com data:; \
         style-src 'self' 'unsafe-inline'; script-src 'self'",
    )
    .unwrap();
    let response = Response::from_data(body)
        .with_status_code(status)
        .with_header(content_type)
        .with_header(csp);
    let _ = request.respond(response);
}

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut once = false;
    let mut port = 8099u16;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut wasm = root.join("plugin/target/wasm32-unknown-unknown/release/stauri_market_plugin.wasm");
    let mut ui = root.join("ui/dist");

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--once" => once = true,
            "--port" => {
                i += 1;
                port = args.get(i).ok_or("--port needs a value")?.parse()?;
            }
            "--wasm" => {
                i += 1;
                wasm = PathBuf::from(args.get(i).ok_or("--wasm needs a path")?);
            }
            "--ui" => {
                i += 1;
                ui = PathBuf::from(args.get(i).ok_or("--ui needs a path")?);
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
        i += 1;
    }

    let mut plugin = build_plugin(&wasm)?;
    if once {
        println!("{}", market_json(&mut plugin)?);
        return Ok(());
    }

    let server = Server::http(("127.0.0.1", port))?;
    println!("market dApp on http://127.0.0.1:{port} (UI: {})", ui.display());
    let plugin = Arc::new(Mutex::new(plugin));
    for mut request in server.incoming_requests() {
        let url = request.url().to_string();
        let path = url.split('?').next().unwrap_or("/");
        if path == "/api/call" {
            // Same contract as Stauri's bridge: {function, input} in, the plugin's reply out.
            let mut body = plugin.lock().unwrap();
            match call_function(&mut body, &mut request) {
                Ok(json) => respond(request, json.into_bytes(), "application/json", 200),
                Err(e) => respond(
                    request,
                    format!("{{\"error\":\"{e}\"}}").into_bytes(),
                    "application/json",
                    502,
                ),
            }
            continue;
        }
        let relative = path.trim_start_matches('/');
        let relative = if relative.is_empty() { "index.html" } else { relative };
        let file = ui.join(relative);
        let file = if file.is_file() { file } else { ui.join("index.html") };
        match std::fs::read(&file) {
            Ok(bytes) => respond(request, bytes, content_type(&file), 200),
            Err(_) => respond(request, b"not found".to_vec(), "text/plain", 404),
        }
    }
    Ok(())
}
