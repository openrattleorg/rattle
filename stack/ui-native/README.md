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

Coordinates start at the top left of a plain, zero-margin body. Pass a viewport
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
This applies to inline and sheet declarations.
Used lengths, viewport sizes and edges range from zero to 1,000,000 CSS px.

`address`, `article`, `aside`, `div`, `footer`, `header`, `main`, `nav`
and `section` default to block boxes. The supported plain inline tags
(`a`, `b`, `cite`, `code`, `em`, `i`, `small`, `span`, `strong` and custom
tags with a hyphen) need `display: block`. `hidden` and `display: none`
omit a subtree. An explicit display override on a hidden node and
`hidden="until-found"` are refused. Nested anchors and unsupported tags are refused before pruning hidden
subtrees. HTML parsing can move nodes out of a hidden paragraph, and
a hidden style element can still apply CSS.

The inline reader keeps color, background color, per-side border colors,
border radius, opacity and cursor for later painting. It accepts the
metadata attributes `id`, `role`, `title`, `lang`, `type`, `tabindex`,
`href`, `for`, `alt`, `name`, `value`, `aria-*` and `data-*` except
`data-scope`. On elements visited by layout, `class` and `data-scope`
require at least one attached sheet. This includes the element that hides a subtree.

The box comparison uses pinned Chrome and a bound of 1/64 CSS px.
Properties, attributes and tags outside the layout subset produce
diagnostics when they could move a box. Layout returns no boxes if it
refuses the input. It keeps up to 100 diagnostics, reports whether
there are more, and stops at the first overflowing geometry.

On Linux x86-64 with Chrome for Testing 159.0.8154.112, set `CHROME` to
its executable and run `python3 -B stack/ui-web/test.py --native-boxes`.
The probe compiles its driver with Rattle and checks both rectangles by
fixture ID, including both browser rounding cases.

## Sheets

Parse a sheet once with `Sheet::parse`. Attach it with `Page::sheet` before
calling `layout`. Later sheets follow earlier sheets in source order.
Importance, inline style, matching selector specificity and source order
decide the cascade. The padding shorthand participates by side.

Selectors operate within the supplied element tree. Type, universal, ID,
class and attribute selectors, selector lists, descendant and child
combinators, `:first-child` and `:last-child` are supported. Attribute
values match the renderer's HTML, including its replacement of NUL with
U+FFFD. Write `\fffd` to match that character. Literal NUL in a selector is
refused. Matching uses HTML's default case rules and supports the explicit
`i` modifier. An `s` modifier produces a diagnostic at the rule's byte offset.
`:hover`, `:focus`, `:active` and `:disabled` always fail to match.
The document wrappers are outside this tree. Selectors that name `html`,
`head`, `body` or `style`, or that could start by matching a plain wrapper,
are diagnosed. For example, `main > *` can select the children of a supplied
`main`. A bare `*` or `* > main` can reach the omitted document. The `:root`
selector is also diagnosed. A single
`@media (min-width: ...)` or `@media (max-width: ...)` condition accepts
pixel boundaries representable in 1/64 px. The active range includes one
layout unit beyond the stated boundary, as in the pinned Chrome.

Matching has a budget of 1,000,000 steps for a layout, and `limit` is
diagnosed once it is spent. A test is a step, and so are 64 bytes of the
attributes that it reads.

Sheets refuse HTML comment tokens, unclosed blocks and at-rules other than
top-level media queries. Separated sheet comments preserve source offsets.
Comments inside parentheses or between adjacent tokens are refused.
Declarations in either source refuse unbalanced parentheses, semicolons
within parentheses, and bracket, brace, quote and escape tokens in values.
An optional trailing `!important` uses CSS whitespace and ASCII case.

The block geometry accepts width, height and padding in pixels, `em`,
`rem` and percentages. Width and padding percentages use the containing
content width. Relative factors accept up to six fractional decimal places.
Computed `em` and `rem` lengths and used percentages follow browser
binary32 rounding before snapping to 1/64 px. The conversion uses integers.
A percentage height with an auto containing height resolves
to auto. The omitted document root uses the browser's default 16 px font
size. An explicit `font-size` must resolve to an exact 1/64 px length from
zero through 10,000 CSS px. Chrome gives `small` a smaller font and may
adjust a non-absolute size for the monospace family on `code`. A box
length that needs an unknown `em` basis is refused at its winning
declaration. A definite font size restores `em` support. Box lengths in
`rem` still use the document root. Color and cursor inherit for later
painting.
A matching unsupported declaration at a visited node reports its sheet
index and byte offset. An omitted element's descendants skip declaration
matching. The structural HTML check still visits the entire tree.

The probe also counts a fixed corpus of ten unchanged `ui-primitives`
views inside a common utility-styled wrapper at 768 px. It generates the
sheet with `ui::utility::sheet` and checks the wrapper's responsive padding.
The corpus comprises spinner, skeleton, progress, separator, empty badge,
visible badge, avatar, breadcrumb, pagination and tabs. Five of the ten are expected to be accepted in this slice. The same command
compares the stylesheet fixtures' content and border boxes in Chrome. It
checks that Chrome drops the `s` rule and applies a rule matching U+FFFD
after HTML rendering.
