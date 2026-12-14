# The browser sample

`index.html` is a small ballistic calculator that runs entirely in the browser: a form for the
load and the conditions, an ammunition file (`.ammo`, `.ammox`) loaded from the disk, the
trajectory table, and the Mil-Dot reticle with the bullet drop compensator labels for the load.
The engine is the WebAssembly build of the npm package (`dist/web`), loaded without a bundler.

The same page runs on the documentation site:
<https://nikolaygekht.github.io/BallisticCalculator.Rust/demo/>.

## Where the package comes from

An import map at the top of the page gives the package name a URL (a small classic script
writes it, so that the address can choose):

| Address | The package is loaded from |
|---|---|
| `index.html` | the **released** browser build of version 0.1.0 on GitHub Pages, `https://nikolaygekht.github.io/BallisticCalculator.Rust/web/0.1.0/` |
| `index.html?local` | the package installed into `examples/js/node_modules` (a local build) |

GitHub Pages sends the JavaScript and the `.wasm` file with the right types and with
`Access-Control-Allow-Origin: *`, so the released build loads into any page: one served by any
web server, and also `index.html` opened straight from the disk (double-click). The release
files attached to the GitHub release itself cannot be used this way: GitHub serves them as
downloads (`application/octet-stream`, no CORS), which browsers refuse to run as modules.

## Trying a local build (`?local`)

The local package must be loaded **from a web server** (`http://…`):

```sh
cd examples/js
npm install          # once: installs the package (linked from ../../js; build it first with
                     # `bash js/build.sh` in WSL if js/dist is missing)
npm run serve        # starts serve.mjs: http://127.0.0.1:8765, this folder only, local only
```

Then open <http://127.0.0.1:8765/browser/?local>. Stop the server with Ctrl+C.

Any other static server works the same way, started in `examples/js` (the page imports the
package from `../node_modules/`, so the server's root must be `examples/js`, not `browser/`):

```sh
python3 -m http.server 8765        # or: npx serve -l 8765
```

### Why `?local` does not work from a double-clicked file

A page opened from the disk has a `file://` address and, for the browser, no origin of its own
(`origin 'null'`). Browsers do not let such a page read other files of the disk:

- **JavaScript modules.** `import` from a `file://` address is refused. Chrome reports it as
  *"Access to script at 'file:///…/ballistic_calculator.js' from origin 'null' has been
  blocked by CORS policy: Cross origin requests are only supported for protocol schemes: …
  http, https …"*; Firefox and Safari block it as well.
- **The WebAssembly file.** The package loads `ballistic_calculator_bg.wasm` with `fetch()`,
  which does not read `file://` addresses either.

This is a security rule of the browsers, not a defect of the sample. Opened as a file with
`?local`, the page shows a red notice with the commands above instead of the calculator.

On your own web site, put the `dist/web` folder of the package (or the
`ballistic-calculator-web-<version>.tar.gz` of the GitHub release) next to your page and point
the import map at it. With a bundler (Vite, webpack) there is no import map:
`import { calculateTrajectory } from "@nikolaygekht/ballistic-calculator"` and the bundler
serves the `.wasm` itself.

## What to try

- Change the load or the conditions and press **Calculate**: every measurement is text with a
  unit (`2600ft/s` or `792m/s`, `100yd` or `91.44m`).
- **Load an ammunition file**: e.g. `../../data/308-amax-168gr.ammo` or
  `../../data/gp11.ammox`; its bullet fills the form.
- Switch the results to **m, cm, mrad**.
- Enter a wrong value (`2600fps!`): the error code and the property appear, and the field is
  marked.
