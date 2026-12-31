# ui-native

Browserless box layout for an [element tree](../ui/README.md). The crate uses
`ui` and the standard library.

```rust
use ui::element::{Element, Node};
use ui_native::{Page, Px, layout};

let root = Element::node(Node::new("div").unwrap().attr("style", "padding: 4px").unwrap());
let page = Page::new(&root, Px::whole(320), Px::whole(200));
let boxes = layout(&page).unwrap();
let root_box = boxes.find(&[]).unwrap();
assert_eq!(boxes.content_box(root_box).width, Px::whole(312));
```

Coordinates start at the top left of a zero-margin body. Pass a viewport
size excluding scrollbars. The parent's content width minus horizontal
padding gives auto width, with a minimum of zero. Auto height stacks the
children's border boxes. Children can extend past a specified height.
`BoxId` belongs to the layout that returned it. Paths count every child
in the input tree, including hidden nodes and whitespace.

Widths and heights support `auto` and decimal pixels. Padding takes one
to four decimal pixel lengths or the individual side declarations.
Unitless zero is accepted. CSS decimal lengths round to nearest-even
binary32, then down to 1/64 CSS px. The conversion uses integer arithmetic.
A length that lies next to the middle between two binary32 values, but not
on it, is refused, since a browser's rounding to binary64 could tip it.
A parenthesis that a declaration leaves open is refused.
Used lengths, viewport sizes and edges range from zero to 1,000,000 CSS px.

`address`, `article`, `aside`, `div`, `footer`, `header`, `main`, `nav`
and `section` default to block boxes. The supported plain inline tags
(`a`, `b`, `cite`, `code`, `em`, `i`, `small`, `span`, `strong` and custom
tags with a hyphen) need `display: block`. `hidden` and `display: none`
omit a subtree. An explicit `display: block` on a hidden node and
`hidden="until-found"` are refused. Nested anchors and unsupported tags are refused before pruning hidden
subtrees. HTML parsing can move nodes out of a hidden paragraph, and
a hidden style element can still apply CSS.

The inline reader keeps color, background color, per-side border colors,
border radius, opacity and cursor for later painting. It accepts the
metadata attributes `id`, `role`, `title`, `lang`, `type`, `tabindex`,
`href`, `for`, `alt`, `name`, `value`, `aria-*` and `data-*` except
`data-scope`. On elements visited by layout, `class` and `data-scope`
require stylesheet support. This includes the element that hides a subtree.

The box comparison uses pinned Chrome and a bound of 1/64 CSS px.
Properties, attributes and tags outside the layout subset produce
diagnostics when they could move a box. Layout returns no boxes if it
refuses the input. It keeps up to 100 diagnostics, reports whether
there are more, and stops at the first overflowing geometry.

On Linux x86-64 with Chrome for Testing 159.0.8154.112, set `CHROME` to
its executable and run `python3 -B stack/ui-web/test.py --native-boxes`.
The probe compiles its driver with Rattle and checks both rectangles by
fixture ID. It also checks stacked near-one-pixel heights and the tie
at 524288.03125 px.
