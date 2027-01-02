import {define} from "./element.js";

// lazy.js: load a part of an app (a route, a heavy component) only when it is
// first shown. Build the part as its own Wasm app, and render
// <ui-lazy src="settings.wasm"></ui-lazy> where it goes (ui_web::lazy::chunk
// does this from Rust). The first such element fetches and compiles the
// chunk; every later one, and every return to the route, reuses that
// compiled module with a fresh instance. A failed fetch is forgotten, so the
// next element tries again. The element is an element.js element: its
// `ui-ready` event fires once the chunk shows, and removing it stops the
// chunk's app.
const modules = new Map();

export function chunk(url) {
    let module = modules.get(url);
    if (!module) {
        module = fetch(url)
            .then(response => {
                if (!response.ok) throw new Error(`ui-lazy: ${url}: HTTP ${response.status}`);
                return response.arrayBuffer();
            })
            .then(bytes => WebAssembly.compile(bytes));
        module.catch(() => modules.delete(url));
        modules.set(url, module);
    }
    return module;
}

// The rule of ui_web::lazy::chunk, checked again here: plain HTML can write
// the element with any src. A chunk runs as part of the app, so it is named by
// a relative path, never by another site, a data: URL, a query or `..`.
function isSource(src) {
    return src.endsWith(".wasm") && /^[A-Za-z0-9._~\/-]+$/.test(src)
        && src.split("/").every(part => part !== "" && part !== "..");
}

define("ui-lazy", async element => {
    const src = element.getAttribute("src") ?? "";
    if (!isSource(src)) throw new Error(`ui-lazy: ${src}: not a relative path to a .wasm file`);
    // Resolved against the page, as a link would be.
    const url = new URL(src, element.ownerDocument.baseURI).href;
    return new WebAssembly.Instance(await chunk(url)).exports;
});
