# Ballistic Calculator for Rust, JavaScript and C

A ballistic calculator library: give it a bullet, a rifle, the weather and the wind, and it tells
you where the bullet goes. Drop and windage at every distance, the clicks to dial, the velocity
and energy left, the time of flight — and a few tools around it: where to aim at a moving target,
the point-blank range, how fast a barrel twist must be, the chance to hit a target.

It is a **Rust port of the C# library
[BallisticCalculator](https://github.com/gehtsoft-usa/BallisticCalculator1)** (1.1.14), and the same engine
is offered three ways:

| You write | You use | What you get |
|---|---|---|
| **Rust** | the crate `ballistic-calculator` | the engine itself, with typed units (`DistanceUnit::Yard.new(100.0)`) |
| **JavaScript / TypeScript** | the npm package `@nikolaygekht/ballistic-calculator` | the engine compiled to WebAssembly, for Node, bundlers (Vite, webpack) and plain browser pages; plain objects, units as text (`"100yd"`), complete TypeScript types |
| **C** (or C#, Python, anything with a C interface) | the library `ballistic-calculator-ffi` and `ballistic_calculator.h` | one C function per JavaScript function, the same objects as JSON |

All three give the same numbers: the samples print the same tables and write byte-identical files
in all three languages.

## What it calculates

- **Trajectories** with a 3DOF (point-mass) model: drop, windage, velocity, energy, time of flight,
  the angular corrections to dial or hold.
- **Zeroing**: the barrel angle for a zero distance, then the shot from it.
- **Air and wind**: altitude, pressure, temperature, humidity; several wind zones along the path.
- **The small things that add up**: spin drift, the aerodynamic jump of a crosswind, Coriolis and
  Eötvös (the Earth's rotation), uphill and downhill shots, cant.
- **Drag**: the standard G1, G2, G5, G6, G7, G8, GI, GS and RA4 tables, custom drag curves,
  radar-measured `.drg` tables, drag tables built from Doppler velocity readings.
- **Tools**: converting a ballistic coefficient between tables, barrel twist and stability,
  moving target lead, point-blank range, hit probability (Monte Carlo over the shooter's errors).
- **Files of the C# application**: ammunition (`.ammo`, `.ammox`), drag tables (`.drg`), reticles
  (`.reticle`), read and written byte-compatible with the C# library.
- **Reticles**: the reticle model, the Mil-Dot reticle, and drawing a reticle as SVG with the bullet
  drop compensator labels for your load and the targets where your bullet lands; the zeroing data
  a reticle keeps, and custom turret scales (marks plus clicks, as on a PSO-1 range drum).

How accurate is it? The engine is ported **literally** — the same formulas in the same order — and
it is accepted by the original C# tests with their original data and tolerances. Those tests
compare the calculator with JBM, Hornady 4DOF and Ballistic Explorer. Still, it is a model: read
the [risk notice](#license) before you trust a number with anything that matters.

## A taste

JavaScript:

```js
import { calculateTrajectory, calculateZero } from "@nikolaygekht/ballistic-calculator";

const ammunition = { weight: "168gr", ballisticCoefficient: "0.223G7", muzzleVelocity: "2700ft/s" };
const rifle = { sight: { sightHeight: "1.5in" }, zero: { distance: "100yd" } };

const zero = calculateZero({ ammunition, rifle });
const trajectory = calculateTrajectory({
    ammunition, rifle,
    shot: { ...zero, step: "100yd", maximumDistance: "1000yd" },
    wind: [{ velocity: "10mph", direction: "90°" }],
    options: { outputUnits: { distance: "yd", drop: "in", windage: "in" } },
});
// trajectory[5]: { distance: "499.99...yd", drop: "-60.8...in", windage: "22.9...in", ... }
```

Rust:

```rust
use ballistic_calculator::*;
use gehtsoft_measurements::*;

let calculator = TrajectoryCalculator::default();
let zero = calculator.calculate_zero_parameters(&ammunition, None, &rifle, &rifle.zero, None, &[], None, None)?;
let mut shot = ShotParameters::new(DistanceUnit::Yard.new(100.0), DistanceUnit::Yard.new(1000.0));
shot.apply(&zero);
let trajectory = calculator.calculate(&ammunition, &rifle, None, &shot, &wind, None)?;
```

C:

```c
char *output = NULL;
BcStatus status = bc_calculate_zero(json_input, &output);   /* JSON in, JSON out */
if (status != BC_STATUS_OK) fprintf(stderr, "%s: %s\n", bc_status_code(status), output);
bc_free_string(output);
```

Complete programs for every part of the API, in all three languages: [`examples/`](examples/README.md).

Try it in the browser, nothing to install: **[the calculator page](https://nikolaygekht.github.io/BallisticCalculator.Rust/demo/)**
(the browser sample, running the released WebAssembly build).

## Getting it

Version 0.1.1 is a [GitHub release](https://github.com/nikolaygekht/BallisticCalculator.Rust/releases/tag/v0.1.1)
(nothing is on crates.io or npmjs.com yet):

- **Rust**: a git dependency on the tag,
  `ballistic-calculator = { git = "https://github.com/nikolaygekht/BallisticCalculator.Rust", tag = "v0.1.1" }`.
- **JavaScript**: the npm package attached to the release,
  `npm install https://github.com/nikolaygekht/BallisticCalculator.Rust/releases/download/v0.1.1/nikolaygekht-ballistic-calculator-0.1.1.tgz`.
  A plain browser page can also load the browser build straight from the documentation site,
  `https://nikolaygekht.github.io/BallisticCalculator.Rust/web/0.1.1/ballistic_calculator.js`
  (served with CORS; see [Installing and loading](https://nikolaygekht.github.io/BallisticCalculator.Rust/js.install.html)).
- **C**: the library built for Linux x86-64 (header, `.so`, `.a`) attached to the release,
  `ballistic-calculator-c-0.1.1-x86_64-linux-gnu.tar.gz`; or build it from the sources (below).

## Documentation

The documentation site — a guide, the API references of all three languages, and *How We Calculate*,
the mathematics formula by formula — is in [`docs/`](docs/) and is published with GitHub Pages
at <https://nikolaygekht.github.io/BallisticCalculator.Rust/>. Its sources are in [`doc/`](doc/README.md).

Prefer to watch? **[How Ballistic Calculator 2 Works](https://www.youtube.com/playlist?list=PLT6PFXXzutKY)**
is a series of four animated videos about what the engine computes, with every formula on screen.

## What is in this repository

| Folder | What |
|---|---|
| `crates/ballistic-calculator/` | the engine (Rust); its `examples/` are the Rust samples |
| `crates/ballistic-calculator-wasm/` | the JavaScript facade, compiled to WebAssembly |
| `crates/ballistic-calculator-ffi/` | the C library and its header |
| `js/` | the npm package (`js/build.sh` builds it) |
| `examples/` | the samples in Rust, JavaScript, TypeScript and C, a calculator page for the browser |
| `tests/` | the C# tests, ported, with their reference data |
| `doc/`, `docs/` | the documentation: sources, and the built site |
| `tools/` | small C# programs that check .NET behaviour the port must reproduce |

The units (`100yd`, `2600ft/s`, `68°F`, ...) come from the companion library
[Gehtsoft.Measurements.Rust](https://github.com/nikolaygekht/Gehtsoft.Measurements.Rust), a port of
the C# [Gehtsoft.Measurements](https://github.com/gehtsoft-usa/Gehtsoft.Measurements).

## Building

Rust 1.100 or newer (`rust-toolchain.toml` pins it). The units crate comes from its release on
GitHub ([gehtsoft-measurements 0.1.1](https://github.com/nikolaygekht/Gehtsoft.Measurements.Rust/releases/tag/v0.1.1)),
so this repository builds on its own.

```sh
cargo test --workspace                                   # the engine and the facades
cargo run -p ballistic-calculator --example trajectory   # a Rust sample
cargo build -p ballistic-calculator-ffi --release        # the C library (Linux)
bash js/build.sh                                         # the npm package (needs wasm-pack)
bash examples/check.sh                                   # every sample in every language
```

The first release covers JavaScript and Linux; a Windows build of the C library comes later.

## The family

The same calculator lives in several languages:

- **C#** — [BallisticCalculator](https://github.com/gehtsoft-usa/BallisticCalculator1), the original
  this port follows (NuGet `BallisticCalculator`).
- **Go** — [go_ballisticcalc](https://github.com/gehtsoft-usa/go_ballisticcalc).
- **Java** — [ballistic.calculator.java](https://github.com/nikolaygekht/ballistic.calculator.java),
  an older port.
- **Rust, JavaScript, C** — this repository.

And a desktop application built on the C# library:
[Ballistic Calculator 2](https://github.com/nikolaygekht/ballistic.calculator.app.avalonia) for Windows,
Linux and macOS, with its [user guide](https://nikolaygekht.github.io/ballistic.calculator.app.avalonia/).

The 3DOF model is rooted in the old C sources of the public JBM calculator (version 2), extended
with the work of Bryan Litz (*Applied Ballistics for Long Range Shooting*) and ideas from
Alexandre Trofimov's projects — see the C# library for the history.

## License

LGPL 2.1 or later, like the C# library: use it in any software, including commercial; changes to the
library itself must be published. See [`LICENSE`](LICENSE).

**Risk notice.** The library simulates a complex physical process with many approximations. Its
results must not be treated as a reliable description of a real projectile where a wrong number
could cause a wrong decision, financial harm, or put a life at risk. The code is provided "as is",
without warranty of any kind.
