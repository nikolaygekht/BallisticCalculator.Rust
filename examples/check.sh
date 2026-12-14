#!/bin/bash
# Builds and runs every sample (Rust, JavaScript, C) and checks them:
#   - each sample runs without an error (the measurement and TypeScript samples included);
#   - trajectory, ammunition, drag_table, tools, reticle print exactly examples/expected/*.txt
#     in all three languages, and write byte-identical files (.ammox, .drg, .reticle, .svg);
#   - the TypeScript sample type-checks (tsc), its @ts-expect-error lines included;
#   - the JS samples run against the packed npm package (npm pack -> npm install <tgz>), the
#     form the first release ships;
#   - together the samples call every C function, every JS function, and the listed Rust API.
# The plain-browser page (examples/js/browser) is checked by hand in a browser.
#
# Run in WSL from anywhere (see ../../CLAUDE.md): bash examples/check.sh
# After a deliberate change of an output: UPDATE_EXPECTED=1 bash examples/check.sh
set -euo pipefail
cd "$(dirname "$0")/.."   # the repository root
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/bsc-rust/ballistic}"
OUT=$(mktemp -d)
# after the JS samples: back to the link to ../../js that examples/js/package.json declares
restore_link() {
    if [ -n "${JS_INSTALLED:-}" ]; then (cd examples/js && npm install --no-audit --no-fund --silent) || true; fi
}
trap 'restore_link; rm -rf "$OUT"' EXIT
mkdir -p "$OUT/rust" "$OUT/js" "$OUT/c"
COMPARED=(trajectory ammunition drag_table tools reticle)
ALL=(trajectory measurements ammunition drag_table tools reticle)
failures=0
fail() { echo "FAIL: $*"; failures=$((failures + 1)); }

echo "=== Rust (cargo run --example)"
cargo build -q -p ballistic-calculator --examples
for s in "${ALL[@]}"; do
    cargo run -q -p ballistic-calculator --example "$s" -- "$OUT/rust" > "$OUT/rust/$s.txt" \
        || fail "rust $s"
done

echo "=== JavaScript (the packed npm package)"
bash js/build.sh > "$OUT/js-build.log" 2>&1 || { cat "$OUT/js-build.log"; exit 1; }
tgz=$(cd js && npm pack --pack-destination "$OUT" --silent)
JS_INSTALLED=1
(cd examples/js && npm install --no-save --no-audit --no-fund --silent "$OUT/$tgz")
[ ! -L examples/js/node_modules/@nikolaygekht/ballistic-calculator ] \
    || fail "examples/js uses the link to ../../js, not the packed .tgz"
for s in "${ALL[@]}"; do
    node "examples/js/node/$s.mjs" "$OUT/js" > "$OUT/js/$s.txt" || fail "js $s"
done
node examples/js/node/typescript.ts > "$OUT/js/typescript.txt" || fail "js typescript.ts"
(cd examples/js && npx tsc -p .) || fail "tsc"

echo "=== C (gcc, the shared library)"
# -p: the C library without the wasm-bindgen runtime (see crates/ballistic-calculator-ffi)
cargo build -q -p ballistic-calculator-ffi --release
make -s -C examples/c BUILD="$OUT/c-build" LIBDIR="$CARGO_TARGET_DIR/release"
for s in "${ALL[@]}"; do
    "$OUT/c-build/$s" "$OUT/c" > "$OUT/c/$s.txt" || fail "c $s"
done

echo "=== the same output in every language"
if [ -n "${UPDATE_EXPECTED:-}" ]; then
    mkdir -p examples/expected
    for s in "${COMPARED[@]}"; do cp "$OUT/rust/$s.txt" "examples/expected/$s.txt"; done
    echo "updated examples/expected/ from the Rust output"
fi
for s in "${COMPARED[@]}"; do
    for lang in rust js c; do
        diff -u "examples/expected/$s.txt" "$OUT/$lang/$s.txt" > /dev/null \
            || { fail "$lang $s differs from examples/expected/$s.txt"; diff -u "examples/expected/$s.txt" "$OUT/$lang/$s.txt" | head -20; }
    done
done
files=$(cd "$OUT/rust" && ls | grep -v '\.txt$')
for f in $files; do
    for lang in js c; do
        cmp -s "$OUT/rust/$f" "$OUT/$lang/$f" || fail "$lang $f differs from the Rust one"
    done
done
echo "$(wc -w <<< "$files") files written identically: $(echo $files)"

echo "=== every function is shown"
for f in $(grep -oE '\bbc_[a-z_]+\(' crates/ballistic-calculator-ffi/include/ballistic_calculator.h | tr -d '(' | sort -u); do
    grep -q "\b$f\b" examples/c/*.c || fail "no C sample calls $f"
done
for f in $(grep -oE '^export function [A-Za-z]+' js/dist/node/ballistic_calculator.d.ts | awk '{print $3}'); do
    grep -q "\b$f\b" examples/js/node/*.mjs examples/js/node/*.ts examples/js/browser/index.html \
        || fail "no JS sample calls $f"
done
for item in calculate_zero_parameters 'calculate(' 'shot.apply' convert_at_velocity \
    'ballistic_coefficient_converter::convert(' 'barrel_twist::stability' recommended_twist \
    'barrel_twist::recommend(' 'moving_target_lead::lead(' lead_angle 'point_blank_range::analyze' \
    'hit_probability::estimate' 'radar_drag_table_factory::create' 'DrgDragTable::parse' \
    to_drg_text 'xml::read_ammunition' 'xml::write_ammunition' AmmunitionCaliberDictionary \
    AmmunitionTypeDictionary mil_dot_reticle 'xml::read_reticle' 'xml::write_reticle' \
    ReticleDrawController draw_bullet_drop_compensator draw_target_with_line_width SvgCanvas \
    'Wind::up_to' 'Atmosphere::new' 'serde_json::to_string' 'Format::' ; do
    grep -qF "$item" crates/ballistic-calculator/examples/*.rs || fail "no Rust sample uses $item"
done

if [ "$failures" -ne 0 ]; then
    echo "FAILED: $failures"
    exit 1
fi
echo "PASS: ${#ALL[@]} samples x 3 languages + the TypeScript sample"
