#!/bin/bash
# Builds the files of a GitHub release from the working tree:
#
#   $OUT/nikolaygekht-ballistic-calculator-<v>.tgz           the npm package (npm pack of js/)
#   $OUT/ballistic-calculator-web-<v>.tar.gz                  the plain-browser build alone
#                                                             (dist/web: .js, .wasm, .d.ts)
#   $OUT/ballistic-calculator-c-<v>-x86_64-linux-gnu.tar.gz   the C library: header, .so, .a
#   $OUT/SHA256SUMS
#
# and puts the same browser build into docs/web/<v>/, where GitHub Pages serves it to pages
# that load the package without npm (examples/js/browser/index.html does). docs/web/ keeps
# every released version: the documentation build (doc/publish.bat) leaves it alone.
#
# $OUT: the first argument, default ~/.cache/bsc-rust/release/<v>. <v> is the workspace version
# (Cargo.toml); js/package.json must have the same one.
# Run in WSL (see ../../CLAUDE.md): bash tools/release.sh
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/bsc-rust/ballistic}"

VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
JS_VERSION=$(node -p 'require("./js/package.json").version')
[ "$VERSION" = "$JS_VERSION" ] \
    || { echo "Cargo.toml has $VERSION, js/package.json has $JS_VERSION"; exit 1; }
[ ! -e .cargo/config.toml ] \
    || { echo ".cargo/config.toml (a local [patch] of the measurements crate) exists: remove it"; exit 1; }
OUT="${1:-$HOME/.cache/bsc-rust/release/$VERSION}"
rm -rf "$OUT"
mkdir -p "$OUT"
# reproducible archives: sorted names, no owner, the time of the last commit
MTIME=$(git log -1 --format=%ct)
pack() { # pack <folder in $OUT>: $OUT/<folder>.tar.gz
    find "$OUT/$1" -type d -exec chmod 755 {} +
    find "$OUT/$1" -type f -exec chmod 644 {} +
    find "$OUT/$1" -type f -name '*.so' -exec chmod 755 {} +
    tar -C "$OUT" --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$MTIME" -cf - "$1" \
        | gzip -n -9 > "$OUT/$1.tar.gz"
    rm -rf "${OUT:?}/$1"
}

echo "=== the npm package $VERSION"
bash js/build.sh
(cd js && npm pack --pack-destination "$OUT" --silent)

echo "=== the browser build"
WEB_FILES=(ballistic_calculator.js ballistic_calculator_bg.wasm ballistic_calculator.d.ts ballistic_calculator_bg.wasm.d.ts)
WEB="ballistic-calculator-web-$VERSION"
mkdir -p "$OUT/$WEB"
for f in "${WEB_FILES[@]}"; do cp "js/dist/web/$f" "$OUT/$WEB/"; done
cp LICENSE "$OUT/$WEB/"
rm -rf "docs/web/$VERSION"
mkdir -p "docs/web/$VERSION"
cp "$OUT/$WEB/"* "docs/web/$VERSION/"
pack "$WEB"

echo "=== the C library"
# -p: the library without the wasm-bindgen runtime (see crates/ballistic-calculator-ffi)
cargo build -q -p ballistic-calculator-ffi --release --locked
C="ballistic-calculator-c-$VERSION-x86_64-linux-gnu"
mkdir -p "$OUT/$C/include" "$OUT/$C/lib"
cp crates/ballistic-calculator-ffi/include/ballistic_calculator.h "$OUT/$C/include/"
cp "$CARGO_TARGET_DIR/release/libballistic_calculator_ffi.so" \
   "$CARGO_TARGET_DIR/release/libballistic_calculator_ffi.a" "$OUT/$C/lib/"
cp LICENSE "$OUT/$C/"
GLIBC=$(objdump -T "$OUT/$C/lib/libballistic_calculator_ffi.so" | grep -o 'GLIBC_[0-9.]*' | sort -uV | tail -n 1)
cat > "$OUT/$C/README.md" <<EOF
# ballistic-calculator $VERSION: the C library (Linux x86-64)

The C API of ballistic-calculator: JSON in, JSON out.
Documentation: https://nikolaygekht.github.io/BallisticCalculator.Rust/c.html
Sources and samples: https://github.com/nikolaygekht/BallisticCalculator.Rust

- \`include/ballistic_calculator.h\`: the header (C99 or newer; compiles as C++ too).
- \`lib/libballistic_calculator_ffi.so\`: the shared library (needs glibc ${GLIBC#GLIBC_} or newer).
- \`lib/libballistic_calculator_ffi.a\`: the static library.

\`\`\`sh
# shared: the program finds the library through its rpath
gcc app.c -I include -L lib -lballistic_calculator_ffi -Wl,-rpath,\$PWD/lib -lm
# static
gcc app.c -I include lib/libballistic_calculator_ffi.a -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc
\`\`\`

Every result is a string the library allocates: free it with \`bc_free_string\`.

License: LGPL-2.1-or-later (\`LICENSE\`).
EOF
pack "$C"

(cd "$OUT" && sha256sum -- *.tgz *.tar.gz > SHA256SUMS)
echo "=== $OUT (the .so needs $GLIBC)"
ls -l "$OUT"
cat "$OUT/SHA256SUMS"
