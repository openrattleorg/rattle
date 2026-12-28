//! Two editors with independent documents and an ordinary app patch.
use json::Value;
use ui::element::{Element, Node};
use ui_primitives::rich_text::{browser, Block, Document, Kind, Marks, Position, RichText, Run, MAX_HTML};
use ui_state::events::{Control, Event};
use ui_state::runtime::{App, Outbox};

struct Example;

struct State {
    first: RichText,
    second: RichText,
    count: usize,
}

fn publish(id: &str, editor: &RichText, patch: browser::Patch) {
    let selection = editor.selection();
    let number = |n: usize| Value::Number(n as f64);
    let point = [selection.anchor.block, selection.anchor.offset, selection.focus.block, selection.focus.offset];
    let blocks = editor.document().blocks()[patch.first..patch.first + patch.added].iter()
        .map(|block| Value::String(browser::block_html(block))).collect();
    let fields = [
        ("id", Value::String(id.to_owned())),
        ("first", number(patch.first)),
        ("removed", patch.removed.map_or(Value::Null, number)),
        ("blocks", Value::Array(blocks)),
        ("selection", Value::Array(point.into_iter().map(number).collect())),
        ("undo", Value::Bool(editor.can_undo())),
        ("redo", Value::Bool(editor.can_redo())),
    ];
    ui_web::emit::emit("rich-text-patch", Value::Object(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect()))
        .unwrap();
}

fn slot(id: &str, label: &str) -> Element {
    let mut node = Node::new("rattle-rich-text").unwrap().attr("id", id).unwrap()
        .attr("aria-label", label).unwrap().attr("data-on-rich-text", id).unwrap();
    if cfg!(rich_text_tests) {
        node = node.attr("data-max-html", &MAX_HTML.to_string()).unwrap();
    }
    Element::node(node)
}

impl App for Example {
    type State = State;
    type Msg = ();

    fn update(state: &mut State, _: (), _: &mut Outbox<()>) {
        state.count += 1;
    }

    fn on_event(state: &mut State, name: &str, event: Event<'_>, control: &mut Control, out: &mut Outbox<()>) {
        if cfg!(rich_text_tests) && name == "around-editor" {
            let value = match event {
                Event::KeyDown { key } => {
                    if matches!(key, "q" | "i") {
                        control.prevent_default();
                    }
                    key
                }
                _ => event.name(),
            };
            ui_web::emit::emit("editor-interaction", Value::String(value.to_owned())).unwrap();
            return;
        }
        if let Event::Click { .. } = event {
            if name == "patch" {
                Self::update(state, (), out);
            }
            return;
        }
        if cfg!(rich_text_tests) {
            let patch = match name {
                "edit-other-block" | "edit-same-block" | "repaint-same-block" => {
                    let first = if name == "edit-other-block" { 2 } else { 0 };
                    state.first.delete_range(Position::new(first, 0), Position::new(first, 1));
                    Some(if name == "repaint-same-block" {
                        browser::Patch::repaint(&state.first)
                    } else {
                        browser::Patch { first, removed: Some(1), added: 1 }
                    })
                }
                "insert-before-target" => browser::receive(&mut state.first, "enter 0 2 0 2").unwrap(),
                "repaint-inserted-block" => {
                    browser::receive(&mut state.first, "enter 0 2 0 2").unwrap();
                    Some(browser::Patch::repaint(&state.first))
                }
                "append-block" => browser::receive(&mut state.first, "enter 98 17 98 17").unwrap(),
                "edit-and-append-block" => {
                    browser::receive(&mut state.first, "enter 98 17 98 17").unwrap();
                    state.first.delete_range(Position::new(0, 0), Position::new(0, 1));
                    Some(browser::Patch::repaint(&state.first))
                }
                _ => None,
            };
            if let Some(patch) = patch {
                publish("first", &state.first, patch);
                return;
            }
        }
        let Event::Custom { name: "rich-text", detail } = event else { return };
        let editor = match name {
            "first" => &mut state.first,
            "second" => &mut state.second,
            _ => return,
        };
        let Ok(message) = json::from_str::<String>(detail) else { return };
        let patch = browser::receive(editor, &message)
            .unwrap_or_else(|_| Some(browser::Patch::repaint(editor)));
        if let Some(patch) = patch {
            publish(name, editor, patch);
        }
    }

    fn view(state: &State) -> Element {
        let patch = Node::new("button").unwrap().attr("id", "patch").unwrap()
            .attr("data-on-click", "patch").unwrap()
            .child(Element::text(&format!("Update label ({})", state.count))).unwrap();
        let mut section = Node::new("section").unwrap();
        if cfg!(rich_text_tests) {
            for event in ["keydown", "click", "pointerdown", "focusin", "focusout"] {
                section = section.attr(&format!("data-on-{event}"), "around-editor").unwrap();
            }
            section = section.attr("data-on-test-edit", "edit-other-block").unwrap()
                .attr("data-on-test-same", "edit-same-block").unwrap()
                .attr("data-on-test-repaint", "repaint-same-block").unwrap()
                .attr("data-on-test-insert", "insert-before-target").unwrap()
                .attr("data-on-test-insert-repaint", "repaint-inserted-block").unwrap()
                .attr("data-on-test-append", "append-block").unwrap()
                .attr("data-on-test-edit-append", "edit-and-append-block").unwrap();
        }
        Element::node(section.child(Element::node(patch)).unwrap()
            .child(slot("first", &format!("First document ({})", state.count))).unwrap()
            .child(slot("second", "Second document")).unwrap())
    }

    fn message(_: &str) -> Option<()> {
        None
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn ui_start() -> usize {
    let plain = |text: &str| Block::new(Kind::Paragraph, [Run::new(text, Marks::default())]);
    let mut blocks = vec![
        Block::new(Kind::Paragraph, [
            Run::new("bold", Marks { bold: true, ..Marks::default() }),
            Run::new("😀\ntail", Marks::default()),
        ]),
        plain(""),
        plain("שלום"),
    ];
    blocks.extend((0..96).map(|_| plain("Another paragraph")));
    ui_web::start::<Example>(State {
        first: RichText::new(Document::new(blocks).unwrap()),
        second: RichText::new(Document::new(vec![plain("Other editor")]).unwrap()),
        count: 0,
    })
}
