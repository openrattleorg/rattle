// Compile the same counter for the server and for each browser region.
include!("../examples/counter.rt");

impl ui_web::hydration::Hydrate for Counter {
    fn save(value: &u32) -> json::Value {
        json::Value::Number(*value as f64)
    }

    fn restore(data: &json::Value) -> Option<u32> {
        let json::Value::Number(n) = data else {
            return None;
        };
        let count = *n as u32;
        (count as f64 == *n).then_some(count)
    }
}

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn ui_hydrate() -> usize {
    ui_web::hydration::resume::<Counter>()
}

// A single test page. The browser decides when each load completes.
// If the response is buffered even the first request cannot happen.
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use http::{response::Response, router::Router};
    use server::Handler;
    use std::sync::{Mutex, mpsc};
    use std::time::Duration;
    use ui_web::stream::Page;

    let mut page = Page::new();
    let (first, slow) = page.region("slow", Element::text("Slow")).unwrap();
    let (second, fast) = page
        .region("fast\"&%\r\0雪", Element::text("Fast"))
        .unwrap();
    let script = Node::new("script")
        .unwrap()
        .attr("src", "/boot.js")
        .unwrap();
    let shell = Node::new("main")
        .unwrap()
        .child(first)
        .unwrap()
        .child(second)
        .unwrap()
        .child(Element::node(script))
        .unwrap();
    let limit = Duration::from_secs(15);
    let (done, wait) = mpsc::channel();
    let body = page
        .render(Element::node(shell), limit)
        .chain(std::iter::once_with(move || {
            // Keep --dump-dom from exiting before the last browser assertion.
            wait.recv_timeout(limit).map_err(std::io::Error::other)?;
            Ok(Vec::new())
        }));
    let response = Response::streaming(200, body)
        .header("Content-Type", "text/html; charset=utf-8")
        .unwrap();
    let response = Mutex::new(Some(response));
    let mut router = Router::<Handler>::new()
        .route(
            "GET",
            "/",
            Box::new(move |_| {
                response
                    .lock()
                    .unwrap()
                    .take()
                    .unwrap_or_else(|| Response::new(404))
            }),
        )
        .route(
            "POST",
            "/done",
            Box::new(move |_| Response::new(if done.send(()).is_ok() { 204 } else { 404 })),
        );
    for (path, pending, count) in [("/slow", slow, 8), ("/fast", fast, 41)] {
        let pending = Mutex::new(Some(pending));
        router = router.route(
            "POST",
            path,
            Box::new(move |_| {
                let handle = pending.lock().unwrap().take();
                let sent = handle.is_some_and(|h| h.resolve::<Counter>(&count));
                Response::new(if sent { 204 } else { 404 })
            }),
        );
    }
    let wasm = std::fs::read(std::env::args_os().nth(1).unwrap()).unwrap();
    for (path, bytes) in [
        ("/counter.wasm", wasm.as_slice()),
        ("/ui.js", include_bytes!("../src/ui.js")),
        ("/hydrate.js", include_bytes!("../hydrate.js")),
        ("/stream.js", include_bytes!("../stream.js")),
        ("/boot.js", b"import('/check.js')"),
        ("/check.js", include_bytes!("check.js")),
    ] {
        let ty = if path.ends_with(".js") {
            "text/javascript"
        } else {
            "application/wasm"
        };
        let mut asset = Response::new(200).header("Content-Type", ty).unwrap();
        asset.body = bytes.to_vec();
        router = router.route("GET", path, Box::new(move |_| asset.clone()));
    }
    let socket = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    println!("http://{}/", socket.local_addr().unwrap());
    server::serve(socket, router).unwrap();
}
