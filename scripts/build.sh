#!/usr/bin/env bash
# build.sh — builds the module, computes its hash and writes manifest.json.
#
#   ./scripts/build.sh            # module + ui + manifest
#   ./scripts/build.sh --module   # module + manifest only
#
# Output: dist/stauri-market-dapp.wasm, dist/ui/ and an updated manifest.json.

set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(python3 -c "import json; print(json.load(open('manifest.json'))['version'])")"
TARGET="wasm32-unknown-unknown"
REPO="stauri-dapp-market"
WASM_NAME="market.wasm"
UI_NAME="market-ui.tar.gz"
MANIFEST_NAME="market-manifest.json"

echo "=== Market dApp $VERSION ==="

echo "[1/3] module"
cargo build --release --target "$TARGET" --manifest-path plugin/Cargo.toml
mkdir -p dist
cp "plugin/target/$TARGET/release/stauri_market_plugin.wasm" "dist/$WASM_NAME"
HASH="$(sha256sum "dist/$WASM_NAME" | cut -d' ' -f1)"
echo "  dist/$WASM_NAME ($(du -h "dist/$WASM_NAME" | cut -f1))"
echo "  sha256: $HASH"

if [[ "${1:-}" != "--module" ]]; then
  echo "[2/3] ui"
  ( cd ui && pnpm install --silent && pnpm --silent build )
  rm -rf dist/ui
  cp -R ui/dist dist/ui
  rm -f "dist/$UI_NAME"
  tar -czf "dist/$UI_NAME" -C dist/ui .
  UI_HASH="$(sha256sum "dist/$UI_NAME" | cut -d' ' -f1)"
  echo "  dist/ui ($(find dist/ui -type f | wc -l) files)"
  echo "  dist/$UI_NAME ($(du -h "dist/$UI_NAME" | cut -f1)), sha256: $UI_HASH"
fi
UI_HASH="${UI_HASH:-}" 

echo "[3/3] manifest.json"
python3 - "$VERSION" "$HASH" "$WASM_NAME" "$UI_HASH" "$REPO" <<'PY'
import json, sys

version, digest, wasm_name = sys.argv[1:4]
ui_hash = sys.argv[4] if len(sys.argv) > 4 else ""
ui_name = "market-ui.tar.gz"
repo = sys.argv[5] if len(sys.argv) > 5 else "stauri-dapp-market"
path = 'manifest.json'
manifest = json.load(open(path, encoding='utf-8'))
manifest['version'] = version
manifest['wasm'][0]['url'] = (
    f"https://github.com/magnus-redkin/{repo}/releases/download/"
    f"v{version}/{wasm_name}"
)
manifest['wasm'][0]['hash'] = digest
if ui_hash:
    manifest.setdefault('stauri', {})['ui'] = {
        'url': (
            f"https://github.com/magnus-redkin/{repo}/releases/download/"
            f"v{version}/{ui_name}"
        ),
        'hash': ui_hash,
    }
with open(path, 'w', encoding='utf-8') as f:
    json.dump(manifest, f, indent=2, ensure_ascii=False)
    f.write('\n')
print('  manifest.json updated')
PY

echo
echo "Done. Artifacts in dist/."
cp manifest.json "dist/$MANIFEST_NAME"
echo "  dist/$MANIFEST_NAME"
