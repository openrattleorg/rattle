# pdf

Write a PDF with pages, text, lines and images for a report or invoice.
The crate returns bytes; the caller decides where to send or save them.
It needs no other stack crate. See [#2335](https://github.com/openrattleorg/rattle/issues/2335).

```rust
use pdf::{Document, Rect};

let mut doc = Document::new();
let page = doc.add_page(612, 792)?;
page.text(36, 740, 18, "Invoice (A)")?;
page.line(36, 724, 576, 724, 1)?;
page.image(
    Rect { x: 540, y: 742, width: 36, height: 24 },
    2,
    1,
    &[255, 0, 0, 0, 0, 255],
)?;
let bytes = doc.write()?;
```

A point is 1/72 inch, and coordinates start at the page's lower left. Text
uses Helvetica and accepts printable ASCII only; parentheses and
backslashes are written as literal text. Images take 8-bit RGB bytes in
row order, starting at the top left. They have no row padding. A wrong
length or a zero page, font, line or image dimension is an error. Pages
and their marks are written in the order they were added.

**What it writes:** PDF 1.7 with an uncompressed content stream per page,
uncompressed RGB image streams and a classic cross-reference table.
There are no timestamps or random IDs: the same pages and drawing
operations give the same bytes. This crate does not lay out or wrap text,
embed fonts, read image files, handle alpha or compress streams. It does
not write PDF/A. It is tested, not proved.

The format is described in the
[PDF 1.7 reference](https://opensource.adobe.com/dc-acrobat-sdk-docs/pdfstandards/PDF32000_2008.pdf),
sections 7.3.4 (literal strings), 7.3.8 (streams), 7.5 (file structure),
7.7.3 (page tree), 8.9 (images) and 9.6.2 (Type 1 fonts).

`stack/test.sh pdf` checks the page and resource tree, text escaping and
drawing order, each cross-reference and stream's exact byte boundaries,
invalid inputs and byte-for-byte repeatability.
`python3 -B stack/controls.py pdf` checks that the tests catch the faults
the controls plant.
