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
size excluding scrollbars. In block flow, the parent's content width minus
horizontal padding, borders and fixed margins gives auto width, with a
minimum of zero. Auto height stacks the children's border boxes with their
margins. Children can extend past a specified height.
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
and `section` default to block boxes. A plain inline element can use
`display: block` or `display: flex`, or participate as a direct flex item.
`display: none` omits a subtree. Structural checks run before pruning to
catch markup that could change the parsed tree or apply CSS.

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
fixture ID. The same runner covers browser rounding, flex and HTML defaults.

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
within parentheses, and brace and escape tokens in values. Strings there can't
be in parentheses, and brackets hold neither of the two.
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
views in block and flex wrappers at 768 px. It generates the sheet with
`ui::utility::sheet` and checks the wrapper's responsive padding.
The corpus comprises spinner, skeleton, progress, separator, empty badge,
visible badge, avatar, breadcrumb, pagination and tabs. Five of the ten are expected to be accepted in this slice. The same command
compares the stylesheet fixtures' content and border boxes in Chrome. It
checks that Chrome drops the `s` rule and applies a rule matching U+FFFD
after HTML rendering.

## HTML defaults

Paragraphs, `h1` through `h6`, lists and `hr` have their standards-mode
display and spacing. Heading sizes are relative to the inherited size
and keep their rank inside `section` and `article`. Paragraph, heading,
list and rule vertical margins use the element's own computed size.
Lists have a 40 CSS px inline-start indent and nested lists have zero
default block margins. An `hr` has auto inline margins and a 1 CSS px
border on each side. These values follow the [HTML rendering section](https://html.spec.whatwg.org/multipage/rendering.html#rendering).

Author styles override the defaults, including ordinary `hidden`.
`hidden="until-found"` gives an attribute diagnostic. The cascade accepts
nonnegative margins and `auto`, and uniform `border-width` and `border-style`
or a uniform width-and-style `border` shorthand. Adjacent block margins
collapse to the larger value. Layout diagnoses collapse at a parent edge
or through an adjoining empty box.

A visible list marker gives `list-marker`. Use `list-style: none` to lay out
the list item without a marker. Empty `span` and `label` with zero insets
and margins have zero-sized rectangles. Other inline line boxes give
`inline-line`. When a default needs an unknown font size, layout gives
`default-em`.

## Textless flex

Use `display: flex` on a supported element. Items are laid out
in rows or columns, with gaps, grow, shrink, basis,
min and max sizes, cross-axis alignment and main-axis justification.
The flex shorthand, `flex-basis: content` and explicit auto values
participate in the same cascade.

For textless block descendants, the intrinsic width is their largest
outer width and the intrinsic height is their stacked outer height.
Flex factors store the binary32 value of the CSS decimal. Line adjustment
distributes rounded 1/64 px shares and freezes items that hit their bounds.
The available-size and freezing rules follow the
[flexible-length algorithm](https://www.w3.org/TR/css-flexbox-1/#resolve-flexible-lengths).

Flex items accept nonnegative margins in pixels, `em`, `rem` and percentages
and accept `auto`. All four percentage margins use the container's content
width. Fixed margins count toward the outer size and reduce the space
available for stretch. Flex item margins never collapse. Auto margins
absorb positive space before alignment and use zero on overflow. Those in the
cross axis also prevent stretch, while those in the main axis don't. A fractional share of a layout unit for an auto
margin is diagnosed at the item. Intrinsic sizing still requires a known
basis for descendant margins.

Use `flex-wrap: wrap` or `flex-flow` to allow multiple lines. The outer
hypothetical main size, including fixed margins and the main-axis gap,
determines where each line ends. An oversized item starts its own line.
An indefinite-height column uses one line. A column whose auto height is
limited by `max-height` is diagnosed when that limit could cause wrapping.
Each line accepts up to 256 visible items.

`align-content` supports `normal`, `stretch`, `start`, `end`, `flex-start`,
`flex-end`, `center`, `space-between`, `space-around` and `space-evenly`.
Positional values accept `safe` or `unsafe`. On a block or list item that is
neither a flex nor a grid container any value but `normal` is diagnosed. A
`nowrap` container has a
single line that fills its cross size. A `wrap` container measures each
line from its items and aligns the lines even when there is only one.
Percentage gaps with an indefinite basis resolve to zero. A fractional
line offset or stretch share is diagnosed, as is stretch into extra
cross space from a minimum on an indefinite size.

`row-reverse`, `column-reverse` and `wrap-reverse` begin at the right or lower
edge. `flex-start` and `flex-end` turn with them, `start` and `end` don't.
Items follow each other by `order`, a whole number, and then by the document.
The boxes keep their paths and their order in the document.

Baseline values of `align-content`, negative margins and unresolved
intrinsic sizes are diagnosed. When a
subunit factor sum limits free space, the limit must be a whole layout unit.
A nonempty nested flex container with definite dimensions can participate when its automatic
minimum is available or it has an explicit main-axis minimum such as
`min-width: 0` in a row. An unresolved cross-axis percentage uses the item's
intrinsic size. Stretch applies to computed `auto` cross sizes. An unresolved
percentage minimum is zero. Overflowing `space-around` and `space-evenly`
align at `start`, as in Chrome. Geometry and work limits also apply.

## Grid

Use `display: grid` with `grid-template-columns`, `grid-template-rows`,
`grid-auto-columns`, `grid-auto-rows` and `grid-auto-flow`, `dense` included.
A track is a length, a percentage, `auto`, `min-content`, `max-content`, a share
such as `2fr`, or `minmax()` of these with a share only as the upper limit.
`fit-content()` with a length or percentage is a whole track: its content sizes
it up to that cap, or beyond if the items can't be smaller. `repeat()` writes up
to 1,000 tracks. Lines get names in brackets, or from the areas of
`grid-template-areas`.
Items go to the lines, spans or areas that `grid-column`, `grid-row`, `grid-area`
or their four parts give by number or name, and the others fill the free cells. Gaps,
`order` and the alignment of items and tracks work as for flex containers, with
`justify-items` and `justify-self` for the columns.

`repeat()` takes a number, `auto-fill` or `auto-fit`, and the last two need a
length or percentage in each of their tracks. These are diagnosed: escapes in
names, and percentages of a height that isn't given, also in `fit-content()`.

Without text, the narrowest and the widest content of an item are the same size.
A track that depends on its items needs to know their sizes. So an item that
holds a flex or grid container, or is an empty grid with tracks, needs a width
or height of its own there. In a track sized by its content the item can't have
a minimum or maximum size in percent either. The error names the track's keyword.
A grid takes up to 1,000 items, and far fewer if the flow is dense.

An item over several tracks widens them as in Chrome, which differs from CSS in
two cases. Shares that add up to less than one grow in proportion, and nothing is
split equally. And past the upper limits the tracks with an automatic minimum
grow on, even if another track under the item still has room.

The same `--native-boxes` run compares the flex and grid fixtures at the 1/64 px edge bound.
