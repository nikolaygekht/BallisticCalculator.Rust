# Samples

The same six samples in Rust, JavaScript and C, plus a TypeScript sample and a page that runs
the calculator in a plain browser. Together they use every function of the JS and C APIs and
the main parts of the Rust API.

| Sample | What it shows | Rust | JavaScript | C |
|---|---|---|---|---|
| trajectory | zeroing; a trajectory table with atmosphere, two wind zones, Coriolis, spin drift, output units, clicks | [trajectory.rs](../crates/ballistic-calculator/examples/trajectory.rs) | [trajectory.mjs](js/node/trajectory.mjs) | [trajectory.c](c/trajectory.c) |
| measurements | units: convert, compute, parse and format the text form, errors (Rust: also the JSON of the data model) | [measurements.rs](../crates/ballistic-calculator/examples/measurements.rs) | [measurements.mjs](js/node/measurements.mjs) | [measurements.c](c/measurements.c) |
| ammunition | `.ammo` / `.ammox` files of the C# application: read, write, the caliber and bullet type dictionaries, calculate with an entry | [ammunition.rs](../crates/ballistic-calculator/examples/ammunition.rs) | [ammunition.mjs](js/node/ammunition.mjs) | [ammunition.c](c/ammunition.c) |
| drag_table | a custom drag table from a `.drg` file vs a G7 coefficient; a table from Doppler radar readings, saved as `.drg` | [drag_table.rs](../crates/ballistic-calculator/examples/drag_table.rs) | [drag_table.mjs](js/node/drag_table.mjs) | [drag_table.c](c/drag_table.c) |
| tools | ballistic coefficient conversion, barrel twist and stability, moving target lead, point-blank range, hit probability | [tools.rs](../crates/ballistic-calculator/examples/tools.rs) | [tools.mjs](js/node/tools.mjs) | [tools.c](c/tools.c) |
| reticle | the Mil-Dot reticle as SVG with BDC labels and a target; a `.reticle` file; a reticle of every element kind defined in code, saved as `.reticle` | [reticle.rs](../crates/ballistic-calculator/examples/reticle.rs) | [reticle.mjs](js/node/reticle.mjs) | [reticle.c](c/reticle.c) |

Also: [js/node/typescript.ts](js/node/typescript.ts) — the TypeScript types (a wrong unit is a
compile error); [js/browser/index.html](js/browser/index.html) — a calculator page: a form, an
ammunition file loaded from the disk, the trajectory table, the Mil-Dot reticle with the BDC
for the load.

The trajectory, ammunition, drag_table, tools and reticle samples print the same text in all
three languages ([expected/](expected/)) and write byte-identical files: the three APIs are one
engine. The samples read their input files from [data/](data/) (a legacy `.ammo` and a
`.ammox` of the C# application, a radar `.drg` table, a `.reticle`) and write into the folder
given as the first argument (default: `<temp>/ballistic-calculator-examples/<language>`).

## Running

From the repository root (on Windows: in WSL, see `../CLAUDE.md`).

**Rust**

```sh
cargo run -p ballistic-calculator --example trajectory     # measurements, ammunition, drag_table, tools, reticle
```

**JavaScript** (the TypeScript sample needs a Node that runs `.ts` files by default: 22.18+ or
23.6+): `examples/js` is a project that
uses the npm package (here linked from `../../js`; build it first with `bash js/build.sh`).

```sh
cd examples/js && npm install
node node/trajectory.mjs                                  # and the other .mjs samples
node node/typescript.ts && npx tsc -p .                   # run, then type-check
```

The browser page loads the released browser build of the package from GitHub Pages, so it
opens from any web server and also as a file; it is online too:
<https://nikolaygekht.github.io/BallisticCalculator.Rust/demo/>. To run it with the local
package (`?local`), it must come over HTTP:

```sh
cd examples/js && npm install && npm run serve           # then open http://127.0.0.1:8765/browser/?local
```

`serve.mjs` is a static server without dependencies (the loopback interface only); any other
works too (`python3 -m http.server 8765` in `examples/js`). Where the package comes from, why
a `file://` page cannot load the local one, and what to try on the page:
[js/browser/README.md](js/browser/README.md). The page loads the plain-browser build (`/web`)
through an import map; with a bundler import `@nikolaygekht/ballistic-calculator` instead.

**C** (gcc; the samples use [cJSON](c/third_party/cjson/README.md) for the JSON):

```sh
cargo build -p ballistic-calculator-ffi --release
make -C examples/c                                        # the programs go to examples/c/build/
examples/c/build/trajectory                               # or: make -C examples/c run
```

`LIBDIR=<folder of libballistic_calculator_ffi.so>` when the library is elsewhere
(`$CARGO_TARGET_DIR/release` is used when the variable is set).

## Checking

`bash examples/check.sh` builds and runs every sample in all three languages (the JS ones
against the packed npm package), compares their output with `expected/` and their files with
each other, type-checks the TypeScript sample, and checks that every C and JS function is
called by some sample. `UPDATE_EXPECTED=1 bash examples/check.sh` rewrites `expected/` from the
Rust output after a deliberate change. The browser page is checked by hand.
