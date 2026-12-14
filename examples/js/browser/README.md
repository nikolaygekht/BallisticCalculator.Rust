# The browser sample

`index.html` is a small ballistic calculator that runs entirely in the browser: a form for the
load and the conditions, an ammunition file (`.ammo`, `.ammox`) loaded from the disk, the
trajectory table, and the Mil-Dot reticle with the bullet drop compensator labels for the load.
The engine is the WebAssembly build of the npm package (`dist/web`), loaded without a bundler.

## How to open it

The page must be loaded **from a web server** (`http://…`), not opened as a file:

```sh
cd examples/js
npm install          # once: installs the package (linked from ../../js; build it first with
                     # `bash js/build.sh` in WSL if js/dist is missing)
npm run serve        # starts serve.mjs: http://127.0.0.1:8765, this folder only, local only
```

Then open <http://127.0.0.1:8765/browser/>. Stop the server with Ctrl+C.

Any other static server works the same way, started in `examples/js` (the page imports the
package from `../node_modules/`, so the server's root must be `examples/js`, not `browser/`):

```sh
python3 -m http.server 8765        # or: npx serve -l 8765
```

## Why double-clicking `index.html` does not work

A page opened from the disk has a `file://` address and, for the browser, no origin of its own
(`origin 'null'`). Browsers refuse such a page two things this sample needs:

- **JavaScript modules.** `<script type="module">` and `import` are loaded with CORS rules,
  and CORS applies only to `http(s)` addresses. Chrome reports it as *"Access to script at
  'file:///…/ballistic_calculator.js' from origin 'null' has been blocked by CORS policy: Cross
  origin requests are only supported for protocol schemes: … http, https …"*; Firefox and
  Safari block it as well.
- **The WebAssembly file.** The package loads `ballistic_calculator_bg.wasm` with `fetch()`,
  which does not read `file://` addresses either.

This is a security rule of the browsers (a local page must not read other local files), not a
defect of the sample, and there is no setting in the page that lifts it. Opened as a file, the
page shows a red notice with the commands above instead of the calculator.

On a real web site nothing of this matters: the page and the package's `dist/web` folder are
served over HTTP(S). The import map at the top of `index.html` says where the package is
(`../node_modules/…` here; your server's path or a CDN there). With a bundler (Vite, webpack)
there is no import map: `import { calculateTrajectory } from "@nikolaygekht/ballistic-calculator"`
and the bundler serves the `.wasm` itself.

## What to try

- Change the load or the conditions and press **Calculate**: every measurement is text with a
  unit (`2600ft/s` or `792m/s`, `100yd` or `91.44m`).
- **Load an ammunition file**: e.g. `../../data/308-amax-168gr.ammo` or
  `../../data/gp11.ammox`; its bullet fills the form.
- Switch the results to **m, cm, mrad**.
- Enter a wrong value (`2600fps!`): the error code and the property appear, and the field is
  marked.
