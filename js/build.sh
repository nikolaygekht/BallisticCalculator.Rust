#!/bin/bash
# Builds the npm package in js/dist from the wasm facade:
#   dist/web   wasm-pack --target web: ESM; `await init()` fetches the .wasm by URL
#                → plain browsers, the "./web" export
#   dist/esm   a self-initializing ESM entry over dist/web (top-level `await init()`)
#                → bundlers, the "default" condition of "."; no bundler plugin needed (Vite and
#                  webpack 5 handle `new URL("….wasm", import.meta.url)` and top-level await)
#   dist/node  wasm-pack --target nodejs: CommonJS, reads the .wasm from disk
#                → Node, the "node" condition of "."
# wasm-pack's own `--target bundler` is not used: it imports the .wasm as an ES module (the
# "ESM integration" proposal), which Vite rejects without vite-plugin-wasm (checked, Vite 7.3).
# Run in WSL (see ../../CLAUDE.md): bash js/build.sh
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/bsc-rust/ballistic}"

OUT=js/dist
rm -rf "$OUT"
for target in web nodejs; do
    dir=$target
    [ "$target" = nodejs ] && dir=node
    wasm-pack build crates/ballistic-calculator-wasm --release --target "$target" \
        --out-dir "../../$OUT/$dir" --out-name ballistic_calculator --no-pack
    rm -f "$OUT/$dir/.gitignore"
done

# npm packs the LICENSE of the package folder only: a copy of the repository's (git-ignored)
cp LICENSE js/LICENSE

# the package is "type": "module"; the nodejs build is CommonJS
echo '{ "type": "commonjs" }' > "$OUT/node/package.json"

# the bundler entry: the web build, initialized on import. Its API (everything but init) is
# the same as the nodejs build's, so it shares that declaration file.
mkdir -p "$OUT/esm"
cat > "$OUT/esm/index.js" <<'EOF'
// Self-initializing entry for bundlers: loads the wasm on import (top-level await).
import init from "../web/ballistic_calculator.js";
await init();
export * from "../web/ballistic_calculator.js";
EOF
cp "$OUT/node/ballistic_calculator.d.ts" "$OUT/esm/index.d.ts"

echo "built $OUT"
