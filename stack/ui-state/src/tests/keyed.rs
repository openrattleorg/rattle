use crate::keyed::Keyed;
use crate::runtime::{App, Outbox, Runtime};
use std::rc::Rc;
use ui::diff::{Patch, apply};
use ui::element::{BuildError, Element, Node};

struct Tasks;

impl App for Tasks {
    type State = Keyed<Rc<String>>;
    type Msg = Vec<&'static str>;

    fn update(rows: &mut Self::State, order: Self::Msg, _: &mut Outbox<Self::Msg>) {
        rows.sync(order, |key| Rc::new(key.to_string())).unwrap();
    }

    fn view(rows: &Self::State) -> Element {
        let list = Node::new("section")
            .unwrap()
            .child(Element::text("Tasks"))
            .unwrap();
        let fields = rows.rows().map(|(key, draft)| {
            let input = Node::new("input")
                .unwrap()
                .key(key)
                .attr("value", draft)
                .unwrap();
            Element::node(input)
        });
        Element::node(list.with_children(fields).unwrap())
    }

    fn message(_: &str) -> Option<Self::Msg> {
        None
    }
}

#[test]
fn reordering_preserves_every_row_and_its_state() {
    let mut rows = Keyed::default();
    rows.sync(["a", "b", "c"], |key| Rc::new(key.to_string()))
        .unwrap();
    Rc::make_mut(rows.get_mut("b").unwrap()).push_str(" edited");
    let original: Vec<_> = rows.rows().map(|(_, row)| row.clone()).collect();
    let mut app = Runtime::<Tasks>::new(rows);
    let mut view = app.shown().clone();

    let patches = app.dispatch(vec!["c", "a", "b"]).unwrap();
    assert_eq!(
        patches,
        [Patch::Move {
            path: vec![],
            from: 3,
            to: 1
        }]
    );
    apply(&mut view, &patches).unwrap();
    assert_eq!(&view, app.shown());
    for ((key, row), index) in app.state().rows().zip([2, 0, 1]) {
        assert!(Rc::ptr_eq(row, &original[index]), "rebuilt {key}");
    }

    let patches = app.dispatch(vec!["c", "d", "b"]).unwrap();
    assert!(matches!(
        patches.as_slice(),
        [
            Patch::Remove { index: 2, .. },
            Patch::Insert { index: 2, .. }
        ]
    ));
    apply(&mut view, &patches).unwrap();
    assert_eq!(&view, app.shown());
    assert_eq!(Rc::strong_count(&original[0]), 1);
    let drafts: Vec<_> = app.state().rows().map(|(_, row)| row.as_str()).collect();
    assert_eq!(drafts, ["c", "d", "b edited"]);
}

#[test]
fn duplicate_keys_do_not_partly_update_a_list() {
    let mut rows = Keyed::default();
    rows.sync(["old"], |_| 7).unwrap();
    let result = rows.sync(["new", "new"], |_| panic!("constructed a row"));
    assert_eq!(result, Err(BuildError::DuplicateKey("new".into())));
    assert_eq!(rows.rows().collect::<Vec<_>>(), [("old", &7)]);
}

#[test]
fn a_list_still_matches_its_keys_if_a_constructor_panics() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let mut rows = Keyed::default();
    rows.sync(["old"], |_| 7).unwrap();
    let attempt = catch_unwind(AssertUnwindSafe(|| {
        rows.sync(["first", "second"], |key| {
            assert_ne!(key, "second", "constructor failed");
            8
        })
    }));
    assert!(attempt.is_err());
    assert_eq!(rows.rows().collect::<Vec<_>>(), [("old", &7)]);
    assert_eq!(rows.get_mut("first"), None);
    rows.sync(["first"], |_| 9).unwrap();
    assert_eq!(rows.rows().collect::<Vec<_>>(), [("first", &9)]);
}
