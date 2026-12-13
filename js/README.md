# npm package `ballistic-calculator`

The wasm facade (`crates/ballistic-calculator-wasm`) packaged for JavaScript and TypeScript.
Private for now (`"private": true`); the package name is a placeholder.

## Layout of the package

`build.sh` (run in WSL) fills `dist/`:

| Folder | Built by | Used for | Entry |
|---|---|---|---|
| `dist/node` | `wasm-pack --target nodejs` (CommonJS, reads the `.wasm` from disk) | Node | `"."`, `node` condition |
| `dist/esm` | a 3-line wrapper over `dist/web`: top-level `await init()` | bundlers (Vite, webpack 5, …) | `"."`, `default` condition |
| `dist/web` | `wasm-pack --target web` (ESM, `init()` fetches the `.wasm` by URL) | plain browsers, `<script type="module">` | `"./web"` |

```js
import { convertDistance } from "ballistic-calculator";          // Node, bundlers: ready on import
import init, { convertDistance } from "ballistic-calculator/web"; // plain browser: await init() first
```

No bundler configuration is needed: Vite and webpack 5 understand
`new URL("….wasm", import.meta.url)` and top-level await by themselves. wasm-pack's own
`--target bundler` is not used because it imports the `.wasm` as an ES module, which Vite
rejects without `vite-plugin-wasm` (checked with Vite 7.3).

Measurements cross the boundary as strings typed by template-literal types generated from the
Rust unit tables (`DistanceString = \`${number}${DistanceUnitName}\``, …). Errors are thrown as
`Error` objects with a `code` property (`INVALID_INPUT`, `INVALID_MEASUREMENT`, `UNKNOWN_UNIT`, …).

## Tests

All from `js/` in WSL, after `bash build.sh` and `npm install`:

- **Node**: `node --test test/node/` — ESM import and CommonJS `require` through the package
  `exports`, results, error codes, 20 000 failing calls without a leak.
- **TypeScript**: `npx tsc -p test/types` — the declarations compile, and the
  `@ts-expect-error` lines prove the template-literal types reject wrong units.
- **Plain browser**: `python3 -m http.server 8765` in `js/`, open
  `http://127.0.0.1:8765/test/browser/` — shows `PASS`.
- **Vite**: in `test/vite/`: `npm install`, `npx vite build`,
  `npx vite preview --port 8766 --host 127.0.0.1`, open `http://127.0.0.1:8766/` — shows `PASS`.

Last run 2026-12-13 (wasm-bindgen 0.2.130, wasm-pack 0.15.1, tsify 0.5.8, Node 26.14,
TypeScript 5, Vite 7.3.8, Chrome): all pass.
