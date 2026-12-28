//! A desktop app that calls functions of its server, and that server: one source, two programs. Each function is
//! written once; the app calls it like a local one, and its body is only in the server.
//!
//! With `--cfg rpc_server` this is the server, which prints its address. Without, it is the app, which takes that
//! address: `server http://127.0.0.1:PORT`. `test.py` runs the app with `--check`: its page then presses for itself
//! and the program prints what the page shows.

#![cfg_attr(rpc_server, allow(dead_code))]

/// Why there is no price.
#[derive(Debug)]
pub struct Unknown {
    pub item: String,
}

rpc::wire_struct!(Unknown { item });

rpc::server_fn! {
    /// Coins for `item`. Waits until the shop is open.
    pub fn price(item: String) -> Result<u32, Unknown> {
        while !OPEN.load(Ordering::Acquire) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        match item.as_str() {
            "tea" => Ok(3),
            _ => {
                eprintln!("the shop has no such thing");
                Err(Unknown { item })
            }
        }
    }
}

rpc::server_fn! {
    pub fn open_shop() -> Result<bool, String> {
        Ok(OPEN.swap(true, Ordering::AcqRel))
    }
}

#[cfg(rpc_server)]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(rpc_server)]
static OPEN: AtomicBool = AtomicBool::new(false);

#[cfg(rpc_server)]
fn main() -> std::io::Result<()> {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    println!("http://{}", listener.local_addr()?);
    server::serve(listener, rpc::mount(http::router::Router::new(), vec![price::route(), open_shop::route()]))
}

#[cfg(not(rpc_server))]
fn main() -> Result<(), ui_desktop::Error> {
    desktop::main()
}

#[cfg(not(rpc_server))]
mod desktop {
    use super::{Unknown, open_shop, price};
    use rpc::HttpTransport;
    use std::net::{TcpListener, TcpStream};
    use std::time::Duration;
    use ui::element::{Element, Node};
    use ui_desktop::Config;
    use ui_desktop::task::{self, Panicked, Task};
    use ui_state::events::{Control, Event};
    use ui_state::runtime::{App, Outbox};

    type Answer = Result<u32, rpc::Error<Unknown>>;

    struct Shop;

    struct State {
        base: String,
        check: bool,
        /// What the page shows.
        shown: String,
        /// The question that waits for its answer.
        asked: Option<Task<Answer>>,
        /// For the check: how many of its steps are done, how often the page called since the last, and what opens
        /// the shop.
        step: u32,
        beats: u32,
        opened: Option<Task<bool>>,
        /// For the check: the connection whose near end is the port nobody answers at.
        closed: Option<(TcpListener, TcpStream)>,
    }

    impl State {
        /// Asks the server at `base` on another thread. "data-on-priced" on the root element hears when it answered.
        fn ask(&mut self, base: &str, item: &'static str) {
            let transport = HttpTransport::new(base);
            self.asked = task::start("priced", move || price::call(&transport, item.to_owned())).ok();
        }

        /// The next step of the check, once the page shows what the last one led to.
        fn next(&mut self) {
            let base = self.base.clone();
            (self.step, self.beats) = (self.step + 1, 0);
            match self.step {
                1 => self.ask(&base, "tea"),
                2 => self.ask(&base, "gold"),
                3 => {
                    // Nobody listens at the near end of a connection, and nobody else gets its port while it is held.
                    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
                    let held = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
                    let closed = held.local_addr().unwrap();
                    self.closed = Some((listener, held));
                    self.ask(&format!("http://{closed}"), "tea");
                }
                4 => self.asked = task::start("priced", || panic!("this message is part of the check")).ok(),
                5 => {
                    drop(task::start("priced", || ()).unwrap());
                    let transport = HttpTransport::new(&base);
                    let later = move || {
                        std::thread::sleep(Duration::from_millis(200));
                        price::call(&transport, "tea".to_owned())
                    };
                    self.asked = task::start("priced", later).ok();
                }
                _ => ui_desktop::quit(),
            }
        }

        /// The page of the check calls all the time, also while a question waits.
        fn beat(&mut self, page: &str) {
            self.beats += 1;
            if self.asked.is_none() && page == self.shown {
                println!("{page}");
                self.next();
            } else if self.step == 1 && self.beats == 3 {
                // Until now the server held the first answer back. If the page had to wait for it, nobody would get here.
                println!("the page goes on");
                let transport = HttpTransport::new(&self.base);
                self.opened = task::start("opened", move || open_shop::call(&transport).is_ok()).ok();
            }
        }
    }

    fn text(answer: Result<Answer, Panicked>) -> String {
        match answer {
            Ok(Ok(coins)) => format!("tea: {coins} coins"),
            Ok(Err(rpc::Error::Failed(Unknown { item }))) => format!("no {item} here"),
            Ok(Err(rpc::Error::Transport(_))) => "no server".to_owned(),
            Ok(Err(other)) => format!("{other:?}"),
            Err(panicked) => panicked.to_string(),
        }
    }

    impl App for Shop {
        type State = State;
        type Msg = ();

        fn update(_: &mut State, _: (), _: &mut Outbox<()>) {}

        fn on_event(state: &mut State, name: &str, event: Event<'_>, _: &mut Control, _: &mut Outbox<()>) {
            match (name, event) {
                ("ask", _) => {
                    let base = state.base.clone();
                    state.ask(&base, "tea");
                }
                ("priced", _) => match state.asked.as_ref().and_then(Task::take) {
                    Some(answer) => (state.asked, state.shown) = (None, text(answer)),
                    None => println!("an event without an answer"),
                },
                ("opened", _) => println!("opened: {:?}", state.opened.as_ref().and_then(Task::take)),
                ("beat", Event::Input { value }) if state.check => state.beat(value),
                _ => {}
            }
        }

        fn view(state: &State) -> Element {
            let node = |tag| Node::new(tag).unwrap();
            let button = node("button").attr("data-on-click", "ask").unwrap().child(Element::text("Ask for the price"));
            let shown = node("output").child(Element::text(&state.shown)).unwrap();
            let mut root = node("main").attr("data-on-priced", "priced").unwrap().attr("data-on-opened", "opened").unwrap();
            root = root.child(Element::node(button.unwrap())).unwrap().child(Element::node(shown)).unwrap();
            if state.check {
                let beat = node("input").attr("id", "beat").unwrap().attr("data-on-input", "beat").unwrap();
                root = root.child(Element::node(beat)).unwrap();
            }
            Element::node(root)
        }

        fn message(_: &str) -> Option<()> {
            None
        }
    }

    /// Tells the app all the time what the page shows.
    const CHECK: &str = r#"
setInterval(() => {
    const beat = document.getElementById("beat");
    if (!beat) return;
    beat.value = document.querySelector("output").textContent;
    beat.dispatchEvent(new Event("input", {bubbles: true}));
}, 10);
"#;

    pub fn main() -> Result<(), ui_desktop::Error> {
        let words: Vec<String> = std::env::args().skip(1).collect();
        let check = words.iter().any(|word| word == "--check");
        let base = words.into_iter().find(|word| word.starts_with("http")).unwrap_or_default();
        let mut config = Config::new("Shop").size(320.0, 200.0);
        if check {
            config = config.visible(false).head(&format!("<script type=\"module\">{CHECK}</script>"));
        }
        ui_desktop::run::<Shop>(&config, move || State {
            base: base.clone(),
            check,
            shown: "ready".to_owned(),
            asked: None,
            step: 0,
            beats: 0,
            opened: None,
            closed: None,
        })
    }
}
