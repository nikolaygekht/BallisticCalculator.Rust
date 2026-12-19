#!/bin/bash
# Builds the C library (release), checks what the shared library exports, compiles
# reference.c with gcc against the header, links it with the shared and with the static
# library, and runs both on the C# reference tables.
# Run in WSL (see ../../../../../CLAUDE.md): bash crates/ballistic-calculator-ffi/tests/c/run.sh
set -euo pipefail
cd "$(dirname "$0")/../../../.."   # the workspace root
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/bsc-rust/ballistic}"
FFI=crates/ballistic-calculator-ffi
LIB="$CARGO_TARGET_DIR/release"
OUT="$CARGO_TARGET_DIR/c-test"
mkdir -p "$OUT"

# -p: built alone, the facade crate has no `js` feature (no wasm-bindgen runtime in the library)
cargo build -p ballistic-calculator-ffi --release

echo "--- exports of libballistic_calculator_ffi.so"
exports=$(nm -D --defined-only "$LIB/libballistic_calculator_ffi.so" | awk '$2 == "T" { print $3 }')
others=$(grep -v '^bc_' <<< "$exports" || true)
if [ -n "$others" ]; then
    echo "unexpected exports:"; echo "$others"; exit 1
fi
count=$(grep -c '^bc_' <<< "$exports")
echo "$count bc_* functions, nothing else"
[ "$count" -eq 27 ] || { echo "expected 27"; exit 1; }

# the system libraries the static library needs, as rustc reports them
static_libs=$(cargo rustc -p ballistic-calculator-ffi --release --lib --crate-type staticlib -q \
    -- --print native-static-libs 2>&1 | sed -n 's/^.*native-static-libs: //p' | tail -1)

CFLAGS=(-std=c11 -Wall -Wextra -Wpedantic -Werror -O2 -I "$FFI/include")
gcc "${CFLAGS[@]}" "$FFI/tests/c/reference.c" -o "$OUT/reference-shared" \
    -L "$LIB" -lballistic_calculator_ffi -Wl,-rpath,"$LIB" -lm
gcc "${CFLAGS[@]}" "$FFI/tests/c/reference.c" -o "$OUT/reference-static" \
    "$LIB/libballistic_calculator_ffi.a" $static_libs -lm
# the header also compiles as C++
g++ -std=c++17 -Wall -Wextra -Werror -fsyntax-only -x c++ -I "$FFI/include" - <<'EOF'
#include "ballistic_calculator.h"
int main() { char *o = nullptr; BcStatus s = bc_mil_dot_reticle(&o); bc_free_string(o); return s; }
EOF

echo "--- shared library"
"$OUT/reference-shared" tests/data/reference
echo "--- static library ($static_libs)"
"$OUT/reference-static" tests/data/reference
