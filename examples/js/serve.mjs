// A minimal static web server for the browser sample (no dependencies): browsers do not load
// ES modules and WebAssembly from file:// pages, so the page must come over HTTP.
//
//   npm run serve                 (in examples/js, after npm install)
//   node serve.mjs [port]         (default 8765)
//
// Then open http://127.0.0.1:8765/browser/. It serves this folder (examples/js) on the loopback
// interface only; any static server does the same job (python3 -m http.server, npx serve, ...).
import { createServer } from "node:http";
import { createReadStream, statSync } from "node:fs";
import { extname, join, normalize, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL(".", import.meta.url));
const port = Number(process.argv[2] ?? process.env.PORT ?? 8765);
const types = {
    ".html": "text/html; charset=utf-8",
    ".js": "text/javascript; charset=utf-8",
    ".mjs": "text/javascript; charset=utf-8",
    ".wasm": "application/wasm", // required for WebAssembly.instantiateStreaming
    ".json": "application/json; charset=utf-8",
    ".css": "text/css; charset=utf-8",
    ".svg": "image/svg+xml",
    ".ts": "text/plain; charset=utf-8",
};

createServer((request, response) => {
    // the path of the URL, inside this folder only
    let path = normalize(decodeURIComponent(new URL(request.url, "http://localhost").pathname));
    let file = join(root, path);
    if (!file.startsWith(root)) {
        response.writeHead(403).end("forbidden");
        return;
    }
    try {
        if (statSync(file).isDirectory()) {
            if (!path.endsWith(sep) && !path.endsWith("/")) {
                // /browser -> /browser/, so that the page's relative URLs resolve
                response.writeHead(301, { location: `${request.url}/` }).end();
                return;
            }
            file = join(file, "index.html");
        }
        statSync(file);
    } catch {
        response.writeHead(404, { "content-type": "text/plain" }).end("not found");
        return;
    }
    response.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream" });
    createReadStream(file).pipe(response);
}).listen(port, "127.0.0.1", () => {
    console.log(`Serving ${root} — open http://127.0.0.1:${port}/browser/ (Ctrl+C to stop)`);
});
