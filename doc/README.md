# The documentation

The documentation site of ballistic-calculator (Rust, JavaScript / TypeScript, C), written by
hand in the `.ds` format of Gehtsoft's docgen (0.1.35, NuGet package `Gehtsoft.Build.DocGen` from
the Gehtsoft MyGet feed, see `NuGet.config`). There is no extraction from the source code: the
API pages are written by hand, so keep them in step with the code.

## Building

Needs the .NET SDK (8 or newer); runs on Windows (or anywhere the SDK runs).

```bat
doc.bat          :: dotnet build project.proj /t:MakeDoc             -> doc/dst/
publish.bat      :: dotnet build project.proj /t:MakeDoc;PublishDoc  -> doc/dst/ and ../docs/
```

`../docs/` is committed and served by GitHub Pages (Settings → Pages → "Deploy from a branch",
branch `main`, folder `/docs`; `.nojekyll` makes Pages serve the files as they are). Run
`publish.bat` after changing the sources and commit `docs/` with them. The build is
deterministic: an unchanged source gives an unchanged `docs/`.

`docs/index.html` opened directly from the disk shows the start page with a collapsed table of
contents (browsers isolate `file://` frames); the site was checked over HTTP (the search box was not
tried).

## Sources (`src/`)

| File / folder | Content |
|---|---|
| `index.ds` | the start page; license, risk and no-warranty notices |
| `guide/guide.ds` | the Guide group, Getting started, Samples |
| `guide/concepts.ds` | measurements and units, the inputs, conventions, zeroing, the trajectory |
| `guide/topics.ds` | drag tables, files, reticles, tools, errors, differences from C# |
| `guide/howwecalculate.ds` | How We Calculate: the mathematics (from the C# documentation, with the links to the video series *How Ballistic Calculator 2 Works*); formulas via MathJax (`html/prolog-header.html`) |
| `rust/` | the Rust API (keys `rust.*`) |
| `js/` | the JavaScript / TypeScript API (keys `js.*`; `js.functions` and the types) |
| `c/` | the C API (keys `c.*`; `c.functions` and `c.BcStatus`) |

## Writing `.ds`: what this project ran into

- Write `&` as `&amp;` everywhere, also in code; `<` and `>` raw.
- BBCode is parsed inside code too: write `[i]`, `[b]`, `[c]`, `[s]`, `[u]` as `[[nil]i]` and so
  on; `**` is bold and `//text//` italic, also in code (keep one `//` comment per line).
- Code inside `@example` / `@tab`: `!`-prefixed lines (a ```` ``` ```` fence there renders
  empty); a fence works only directly in the body of an article or a member.
- A class `@type` must be one docgen knows (`struct`, `enum`, `interface`, `class`,
  `functions`, ...), or the class silently disappears; members are `function`, `method`,
  `field`, `property` with `@scope` and `@visibility`.
- `@declaration` languages: `rust`, `typescript`, `cpp` (for C), with `@prefix`, `@name`,
  `@params`, `@return` (`@name-suffix=?` for an optional TypeScript property).
- Keys are prefixed by language (`rust.`, `js.`, `c.`): Rust and JavaScript share type names.
- A link to a member is `[clink=<class key>.<member key>]`.

Checks before publishing: the build prints no `warning: the link ... points to unknown key`;
no duplicate keys (`grep -rhE '^    @key=' src | sort | uniq -d`); every `bc_` function of the
header and every `export function` / `export interface` of the `.d.ts` has a page.
