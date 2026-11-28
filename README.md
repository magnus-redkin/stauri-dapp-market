# Market dApp for Stauri

A Stauri dApp that replaces the built-in Market page: the coin list with prices, 24-hour
change, volume and market cap. A dApp is two parts — a WebAssembly module with the logic
and a static UI bundle — and Stauri runs both in a sandbox:

- the **module** has no network and no filesystem; the only way out is the host function
  `http_get_json`, which answers just one address (CoinGecko's coin list);
- the **UI** is a plain static document (Svelte 5 here, but any framework compiles to one)
  served by Stauri in an isolated webview; it reaches the module only through the host.

That is the whole contract: a WASM module exporting `market_list`, a `ui/` directory, and
a manifest with hashes and permissions. Nothing in Stauri reads this repository's source.

## Layout

```
plugin/       Rust + extism-pdk: market_list() -> JSON coin list
ui/           Svelte 5 + Vite: the one-page table, same columns as Stauri's Market
dev-host/     Rust host that runs the plugin and serves the UI locally, like Stauri does
manifest.json Extism manifest: module URL + SHA-256, memory cap, no allowed hosts
scripts/      build.sh — module, hash, manifest; ui.sh — bundle the page
```

## Build and run

```bash
cd plugin && cargo build --release --target wasm32-unknown-unknown
cd ../ui  && pnpm install && pnpm build
cd ../dev-host && cargo run --release -- --once      # the JSON the plugin returns
                    cargo run --release               # http://127.0.0.1:8099
```

`--once` prints exactly what Stauri would receive from `market_list`. The server mode
serves the built UI on the same origin and answers `/api/market` from the plugin, which
is the same division of labour Stauri uses.

`scripts/build.sh` does all of the above and writes `manifest.json` with the hash of the
built module.

## The host function

`http_get_json(url: string) -> string` is registered by the host, not by this dApp. It is
deliberately narrow: the dev host rejects every address except the coin list, and Stauri
does the same from the manifest's permission list. A dApp cannot use it to reach an
arbitrary server.

## Versioning

The manifest pins the module by SHA-256. Bump the version in `manifest.json` when the
module changes; Stauri shows the version and the hash before install and refuses a module
whose content does not match.

## Licence

MPL-2.0, the same as Stauri.
