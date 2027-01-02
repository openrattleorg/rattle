# ui-primitives

Accessible primitive components for the Rattle UI library ([#327](https://github.com/openrattleorg/rattle/issues/327)). It builds on [`ui`](../ui/README.md), and takes its calendar arithmetic from [`datetime`](../datetime/README.md).

Each component is a plain state value, with a `key` method for the keyboard on the ones that are operated (the read-only ones have none), and a view that builds an element tree with the roles, states and relations a screen reader needs. There is no styling: every part carries `data-part` (what it is) and `data-state` (`open`, `closed`, `on`, `off`, `active` ...) for any stylesheet to hook. The views are element trees, so every renderer shows them. Moving focus belongs to the renderer: a key method returns a `Reply` saying where focus goes (`Target::Trigger` or `Target::Item(n)`) and what was chosen.

| File | Owns |
|---|---|
| [`src/dialog.rt`](src/dialog.rt) | A modal dialog: Tab and Shift+Tab stay inside, Escape closes, focus goes back to the opener |
| [`src/sheet.rt`](src/sheet.rt) | A modal panel from an edge: Tab and Shift+Tab stay inside, Escape or a click outside or a drag closes it, a close button always does the same, and no movement for people who ask for less motion |
| [`src/alert_dialog.rt`](src/alert_dialog.rt) | A question that must be answered: starts on the cancel button, Tab stays on the buttons, Escape cancels only if there is a cancel button, a click outside leaves it open |
| [`src/popover.rt`](src/popover.rt) | A button and a panel; Escape or a click outside closes it |
| [`src/menu.rt`](src/menu.rt) | A menu button: arrows go round the items, Home/End, typeahead, Enter chooses, Escape and Tab close, even with every item disabled |
| [`src/menubar.rt`](src/menubar.rt) | A named row of menus: Left/Right move between names or open the next menu, Down opens at the first item, Up at the last |
| [`src/context_menu.rt`](src/context_menu.rt) | The menu of an area: opens by right click, a long press, the menu key or Shift+F10, and stays inside the window |
| [`src/tabs.rt`](src/tabs.rt) | Tabs: Left/Right select and go round, only the selected tab takes Tab, other panels hidden |
| [`src/accordion.rt`](src/accordion.rt) | Headings with buttons that show or hide named regions, one or several open |
| [`src/collapsible.rt`](src/collapsible.rt) | A button that shows or hides one region |
| [`src/slider.rt`](src/slider.rt) | A whole-number slider: arrows, Page Up/Down, Home/End, clamped and snapped to steps |
| [`src/range_slider.rt`](src/range_slider.rt) | Two slider thumbs for a low and a high value: each has its own label and limits, they can meet but not cross |
| [`src/switch.rt`](src/switch.rt) | An on/off switch: Space or Enter flips it |
| [`src/checkbox.rt`](src/checkbox.rt) | A checkbox: on, off or mixed; Space flips it, a mixed box becomes checked |
| [`src/tooltip.rt`](src/tooltip.rt) | A tip shown on focus or hover that describes its trigger; Escape hides it |
| [`src/hover_card.rt`](src/hover_card.rt) | A link with a panel about where it leads: opens on hover after a rest or on focus at once, stays while the pointer or focus is on it, Escape closes it |
| [`src/select.rt`](src/select.rt) | A combobox over a listbox: opens on the choice, Up/Down, typeahead, Enter chooses, Escape cancels |
| [`src/listbox.rt`](src/listbox.rt) | A multi-select list box: Up/Down and typeahead move focus, Space and Shift+arrows toggle choices, Control+A selects all enabled options |
| [`src/combobox.rt`](src/combobox.rt) | A text box that filters a list: matches any part of a label, arrows go round the matches, Enter chooses, Escape or leaving puts the choice back |
| [`src/command_palette.rt`](src/command_palette.rt) | A modal search for commands: named groups, a live match count, arrows move and Enter runs, Escape returns focus |
| [`src/number_field.rt`](src/number_field.rt) | A whole number typed or stepped by arrows and buttons: kept within its limits, half-typed text left alone until the user is done |
| [`src/search_field.rt`](src/search_field.rt) | A search box with a clear button that appears once there is text: Escape clears it, and clearing returns focus to the box |
| [`src/tags_input.rt`](src/tags_input.rt) | A field for tags: Enter or a comma adds one, empty and repeated ones are refused with a message, and Backspace selects the last tag before removing it |
| [`src/otp_field.rt`](src/otp_field.rt) | A one-time code in one named text box, with decorative slots, filtered paste and a completion signal |
| [`src/password_field.rt`](src/password_field.rt) | A password typed in a masked box, with a button that shows or hides it; submitting hides it again, and the browser fills a current or a new password as the caller says |
| [`src/calendar.rt`](src/calendar.rt) | A month as a grid: arrows by day and week, Page Up/Down by month, Home/End in the week, disabled days and limits |
| [`src/date_picker.rt`](src/date_picker.rt) | A button showing the chosen day that opens a calendar; choosing or Escape closes it |
| [`src/date_range_picker.rt`](src/date_range_picker.rt) | A button showing the chosen range that opens a calendar: the first choice sets one end, the second the other, and Escape gives back the old range |
| [`src/time_picker.rt`](src/time_picker.rt) | A time of day in spin buttons for the hours, minutes and optional seconds: 12-hour or 24-hour, within a smallest and largest time and with the minutes stepped |
| [`src/week.rt`](src/week.rt) | The day a week starts on, by the place or the language of a locale |
| [`src/color_picker.rt`](src/color_picker.rt) | A colour by hue, saturation and lightness sliders or typed as `#rrggbb`; greys keep the last hue |
| [`src/toggle_group.rt`](src/toggle_group.rt) | Buttons that stay pressed, one at most or any number, as one Tab stop |
| [`src/toolbar.rt`](src/toolbar.rt) | Buttons and toggle groups in a row as one Tab stop: Left/Right go round all of them, Tab comes back to the last one used |
| [`src/navigation_menu.rt`](src/navigation_menu.rt) | The links of a site, some behind buttons that open one panel at a time; the current page is marked, Escape goes back to the button |
| [`src/sidebar.rt`](src/sidebar.rt) | Navigation beside the page that folds away in a narrow window and gives focus back to its button |
| [`src/table_of_contents.rt`](src/table_of_contents.rt) | A table of contents: links to the headings of a long page, nested by level, marking the section in view as the page scrolls |
| [`src/virtual_list.rt`](src/virtual_list.rt) | A list of any length that builds only the rows near the visible part and the focused one; rows of different heights, measured as they show |
| [`src/feed.rt`](src/feed.rt) | A growing list of articles with paging keys, load announcements and a retry button |
| [`src/sortable_list.rt`](src/sortable_list.rt) | Reorder a list with a keyboard or pointer, with a preview and spoken positions |
| [`src/scroll_area.rt`](src/scroll_area.rt) | A part that scrolls, with a scroll bar to style: the thumb is dragged, a press beside it moves a page, and the area takes the keys |
| [`src/pull_to_refresh.rt`](src/pull_to_refresh.rt) | A list that loads again when a finger pulls it down from its top, or by its button |
| [`src/file_drop.rt`](src/file_drop.rt) | A drop zone with a real file button: drag or choose files, checked against type, count and size limits, with a remove button for each chosen file |
| [`src/rating.rt`](src/rating.rt) | A star-rating radio group with arrow keys, and a read-only display with half stars |
| [`src/resizable_panels.rt`](src/resizable_panels.rt) | Panels with dividers moved by dragging or the arrow keys, never below each panel's smallest size; another window size shares the room as before |
| [`src/carousel.rt`](src/carousel.rt) | Slides that move on by themselves, but not under the pointer or focus, nor for people who ask for less motion; a slide the user goes to stays |
| [`src/lightbox.rt`](src/lightbox.rt) | A picture shown large in a modal dialog, with Previous and Next, a position like '3 of 12', and focus back to the small picture last shown on close |
| [`src/data_table.rt`](src/data_table.rt) | A table whose column names sort up, down and not at all, with a filter under each; equal rows keep their order, empty cells come last |
| [`src/tree_grid.rt`](src/tree_grid.rt) | A tree with app-defined columns, row-first keyboard focus and one Tab stop |
| [`src/tree_view.rt`](src/tree_view.rt) | Names inside names: Right opens or goes in, Left closes or goes out, a letter finds a visible name |
| [`src/rich_text.rt`](src/rich_text.rt) and [`src/rich_text/`](src/rich_text/) | The document of a rich text editor: paragraphs, headings and lists with bold, italic and links, a selection, undo by the word, compositions, and pasted HTML read down to those. [Browser editing](#rich-text) |
| [`src/toast.rt`](src/toast.rt) | Toasts in a polite region, errors in an assertive one, closing on time, by button or by Escape |
| [`src/progress.rt`](src/progress.rt) | A read-only progress bar: a value in a range, or no value while it is indeterminate |
| [`src/meter.rt`](src/meter.rt) | A read-only meter: a value in a range marked as low, good or high, named in text as well as colour |
| [`src/loading.rt`](src/loading.rt) | A spinner and a skeleton: announced waits that take no focus |
| [`src/avatar.rt`](src/avatar.rt) | An avatar: the image, or the name's initials when it fails |
| [`src/avatar_group.rt`](src/avatar_group.rt) | A group of avatars: the first few, then one item for the rest |
| [`src/badge.rt`](src/badge.rt) | A badge: a count that caps at its maximum and hides at zero |
| [`src/separator.rt`](src/separator.rt) | A horizontal or vertical divider: announced when meaningful, ignored when decorative; never a Tab stop |
| [`src/breadcrumb.rt`](src/breadcrumb.rt) | A breadcrumb: the trail ending in the current page, with decorative separators |
| [`src/pagination.rt`](src/pagination.rt) | Pagination: page numbers with gaps, and Previous/Next that stop at the ends |
| [`src/stepper.rt`](src/stepper.rt) | The steps of a form of several pages, each done, current or still to come: the user can go to a done step and to the first that is not done, and to the others only when the caller allows skipping |
| [`src/roving.rt`](src/roving.rt) | The shared arrow, Home/End and typeahead model, skipping disabled items |
| [`src/key.rt`](src/key.rt) | `Key`, read from the platform's key names |
| `src/tests.rt` and [`src/tests/`](src/tests/) | Keyboard and accessibility-tree tests, one file per component |
| [`src/reply.rt`](src/reply.rt) | `Reply` and `Target`: what a key did, and where focus goes |

To have the source of one component in a project, to change it there, use [`ui-registry`](../ui-registry/README.md): it copies the component and the files it needs. That is why a file here names what it uses by module (`crate::key::Key`, not `crate::Key`).

## Example

```rust
use ui_primitives::{switch::Switch, Key};

let mut wifi = Switch::new(false);
wifi.key(Key::Space);               // on
let view = wifi.view("Wi-Fi")?;     // <button role="switch" aria-checked="true" data-state="on">Wi-Fi</button>
```

## Multi-select list boxes

`ListBox::new("fruit", &[("Apple", false), ("Banana", false)])` uses a
unique ID and pairs of the label and whether the option is disabled.
Call `view("Fruit")` with the accessible name. The list itself takes Tab;
move focus to that list on a `Target::Trigger` reply, and render again to
announce its active option. `click` takes the zero-based option index and
`selected` returns all selected indices. Pass `Key` and the Shift and Control
flags to `key`: cancel the default on a nonempty reply; leave other chords
(including Alt and Meta combinations) and Tab to the platform. Call `leave`
when focus exits the list so the next entry starts at the first selected or
first enabled option. Control+A selects all enabled choices without moving
focus; use `selected` rather than the single `Reply::chose` to read the result.

## Tree grids

Give `TreeGrid::new` column names in reading order and a tree of `Row` values.
Use `Element::text` for text and `Element::node` for markup in a cell. The
first cell displays the row name supplied to `Row::new`, which also names
that row for speech and typeahead. Every row must have exactly one cell
per column, even inside a closed folder. An empty grid takes Tab on the
table itself. Links, controls and explicit Tab stops supplied in a cell
are kept in its content and removed from the Tab sequence. Use a cell
for a single keyboard target and put independently operated controls
outside the grid. A cell containing `details` needs an authored
`summary` child. The constructor returns `CellContent` with the row and
column when the browser would generate its own disclosure control. Give a
box in a cell that scrolls `tabindex="-1"`: Chrome makes it a Tab stop
otherwise, and the grid can't see from a stylesheet that it scrolls.
For an `iframe`, `embed` or `object` in a cell, the grid sets `tabindex="-1"` on the embedding element and the embedded
document controls its own Tab stops.

Tab enters the last used row, or the first row on a new grid. Up/Down and
Home/End move among visible rows. Right opens a closed parent or enters
its first cell. Left closes an open parent or goes to the parent row.
A letter finds the next visible matching row. In a cell, Left/Right and
Home/End move along its row, Up/Down stay in the column, and Left from
the first cell returns to its row. Enter and Space choose the row from
either location. A click uses `click` with the row or cell target.
To open or close a parent from a pointer, call `toggle` and render again.
If it returns a focus target, move focus there after applying the update.

The stable, zero-based preorder row number is in `data-row`. Look up a
cell below that row by its zero-based `data-column`. Cell columns start
at the reading edge. On a right-to-left page pass keys through
`Key::in_direction` before calling `key`. When focus is on a managed
row or cell, cancel the default action for unmodified arrows, Home, End,
Enter and Space before dispatch. Dispatch typeahead letters on rows.
Render after dispatch even when the reply is empty, since an open or
close can keep focus on the same row. Let the platform handle Tab and
Shift+Tab. Once focus moves outside the whole grid, call `leave` and
render to put the next entry stop on a row. While focus stays inside,
including moves between a row and its cells, keep the current stop.

## Star ratings

`Rating::new("Review rating", 5)` starts with no choice. The first star takes Tab until a star is chosen. To show a saved selection, call `press` with its zero-based star index before the first view. Arrows move focus and choose the next or previous star, wrapping at the ends. Space or Enter chooses the focused star. Pass a star's zero-based index to `press` on a click. `value` gives the chosen number of stars, starting at one. Render the view again and move focus to the item in the returned `Reply`.

`RatingDisplay::new(5, 7)` shows 3.5 out of 5 stars with one accessible image label and no Tab stop. Its value is given in half-star units and capped at the maximum. Both constructors accept at most 255 stars and treat a maximum of zero as one. The marks are text glyphs. A renderer can style `data-part="star"` with the `empty`, `half`, and `full` states.

Both views take `&Words` to name the rating in the user's language. The formatter receives the value in half-star units and the maximum in whole stars. For example, these English words label seven half stars on a five-star scale as "3.5 out of 5".

```rust
use ui_primitives::rating::{RatingDisplay, Words};

let words = Words {
    value: &|half_stars, max| format!("{} out of {max}", f32::from(half_stars) / 2.0),
};
let view = RatingDisplay::new(5, 7).view(&words)?;
```

## What the app does

The components hold state and markup; the app passes them what happened. For those that need more than clicks and keys:

| Component | What to pass on |
|---|---|
| Alert dialog | A click on a button is `answer(Answer::Confirm)` or `answer(Answer::Cancel)`; a click elsewhere is `click_outside` |
| Hover card | Pointer and focus going in and out of the link and the card, and the time that passed (`tick`); `wait` says how long until it matters |
| Context menu | The `contextmenu` event with its default prevented (`open`), a `longpress` gesture (`hold`), every `pointerdown` on the page (`press`), and once the open menu is measured, `fit` with its size and the window's. In the stylesheet, turn off text selection and `-webkit-touch-callout` in the area, or a long press starts those as well |
| Combobox, number field, time picker | The text of the box after each edit (`type_text`), and focus going out (`leave`). A key they do not take is the text box's own: leave its default alone |
| Date picker | Today's date, the words of the user's language (`calendar::Words`), and `calendar().turn(±1)` for a click on the buttons beside the title |
| Date range picker | The same as the date picker; `range` gives the chosen start and end |
| Colour picker | The text of the box, and `drag` with the value under the pointer |
| Navigation menu | `leave` when focus or a click goes outside it, or a link is followed |
| Sidebar | The same, and the width of the window when it changes, with whether focus is in the sidebar |
| Tree grid | Pass keys and clicked rows or cells to the grid, render again, and move focus to the target in its reply. Call `leave` when focus exits the whole table |
| Data table | A click on a column name (`press`), and the text of a filter after each edit (`filter`); `shown` says which of its rows are shown |
| Stepper | A click on a step (`press`), and `finish` when the current page is filled in: it returns the page to show, or none after the last when all are done. Move focus to the current step, as the reply of `press` says, or into the new page. When `finish` returns none, no step is current: move focus to what the app shows next. When a done step has to be filled in again, build the stepper anew with that step not done, and with `skippable` again if it was set |
| Pagination | A click on a page number (`press`), on Previous (`previous`) and on Next (`next`). When the reply has a focus, render again and move it to the current page, the one with `aria-current` |
| Virtual list | How far it is scrolled (`scroll`), the height of the visible part (`set_view`) and of each row built (`measured`); after each change, scroll to `top` |
| Feed | Which post received focus (`focus_post`), the last visible post when the page scrolls and after each render (`visible_through`), and each load's result |
| Sortable list | Keys, handle focus and button activation, measured row heights and pointer positions, and cancellation on focus loss or pointer cancel. Apply a returned move to the app's rows after the drop. |
| Scroll area | The lengths of the content and the view (`resize`), the position when it scrolls (`scroll`), and the pointer on the bar: `press`, `drag`, `release`; after each change, scroll to `position` |
| Pull to refresh | The position when it scrolls (`scroll`), and the first finger: `press`, `drag`, `release`, or `cancel` when the platform takes the touch over. Load when `release` or `refresh` (the button) returns true, then call `done` |
| File drop | `drag_over` when a drag enters, `leave` or `cancel` when it leaves, and `drop` or `choose` with the files; `remove` for the button on a chosen file |
| Resizable panels | `drag` with the position of the pointer, and `resize` with the room for the panels, without the dividers |
| Carousel | Pointer and focus going in and out, the time that passed (`tick`), whether the user asks for less motion, and clicks: `press_play`, `previous`, `next`, `show` |
| Lightbox | The page and where it sits, the picture to show and the path of each small picture (`open`); `key` for Tab, Shift+Tab, Escape and arrows; `previous`, `next` or `show` for the buttons |
| Tree view | A click on a name (`click`) or beside it, where the stylesheet draws the open or closed mark (`toggle`) |
| Tags input | The text of the box after each edit (`type_text`); `leave` when focus leaves the whole field (not when it moves from the box to a tag); keys pressed on a tag (Backspace removes it) |

## Command palette

Pass the groups to `CommandPalette::new` in display order. Each group
gives its name and a list of (command label, disabled) pairs. The
returned command number is its zero-based index across all the groups,
before filtering, so keep the caller's actions in the same order.

Open it from a button or the app's chosen shortcut with `open`, render,
then move focus to the returned search field path. The app supplies
translated labels and a match-count formatter. While the palette is
open, make the rest of the app inert, pass the whole input value after
each edit to `type_text`, and pass unmodified keys (and Shift+Tab) to
`key`. Leave composition keys to the input method and pass modified
text editing keys to the renderer. Prevent the native action when
`Reply::handled` is true. Put DOM focus where `Reply::focus` says after
rendering and keep the active option in view; the input uses
`aria-activedescendant` for that option. If a click on a non-focusable
part leaves focus on the dialog, Up and Down return it to the input and
move the active option; Enter only returns focus. The count is in a
polite live region; a screen reader may not announce the initial count
when the dialog first appears.

Pass clicks on options to `click` with the original command index from
`data-command`; tie the close button's activation to `close`. Render
the closed state before restoring focus and running the returned
command, if any. If it opens another view or removes the opener, focus
may go to a suitable element there instead.

The [rendering example](examples/command_palette.rt) shows the whole
list with no argument, the filtered list with an argument such as
`open`, and the empty state with a query matching nothing.

## Menu bar

`Menubar::new` takes an ID prefix and the names of the menus, each with
its own list of (label, disabled) commands. Give `view` a name for the
whole bar. This is a widget in the app's view, not a platform menu bar.

Pass each key with the renderer's actual `Focus` (menu title or command)
and cancel the default key action when `Reply::handled` is true. In a
right-to-left view, swap the horizontal keys with `Key::in_direction`
before passing them on. Send title clicks to `click_menu` and command
clicks to `click_item`. Render before applying a returned focus target;
if `chose` is set, run the command at that zero-based (menu, item) pair.
Disabled commands can receive focus but cannot be chosen.

Tab and Shift+Tab use the renderer's default focus movement. The bar
keeps one Tab stop: the active command in an open popup, or the current
title when no command has focus. If focus lands on a title other than
the current Tab stop, Tab makes that title the stop and closes any
old popup. Report focus leaving the bar to `leave`. From a popup
command, the popup must stay open until focus moves, rather than
closing between keydown and the default action.
If a terminal page has no other Tab stop, focus may wrap to the same
command without a focus event. Escape then closes the popup and
returns focus to its title. Also call `leave` on an outside click.
Hovering over another title does not switch the open menu.

## Feed

`Feed::new(loaded)` starts with the posts the app already has. Give
`view` their names and bodies by zero-based index, and supply the feed's
name and status and button text in `feed::Words`. The app keeps the
earlier posts in place when it appends a page. Their indices are their
stable keys. Deduplicate results using the app's post IDs before giving
the feed the append count. If the list shrinks or changes order, mount
a new feed over the replacement list and restore focus to the retained
post or a suitable nearby target. One article takes Tab. Links and
buttons inside all articles keep their own Tab stops.

Report the index of a post when it or a descendant gains focus. Pass
the last post visible in the viewport to `visible_through`, when the page
scrolls and also after each render: on a tall screen all the posts may
fit, and then nothing scrolls. Either event can ask for one load when
there is at most one post beyond it.
`visible_through(None)` on an empty feed can ask for the first page.
For an app-started load, call `loading` and start it when that returns
true. Render the busy feed before starting a load. When it succeeds,
call `added` with the number of new posts and append their content if
accepted. An empty or duplicate-only batch keeps the load pending.
Continue with the next cursor within that load, call `ended` at the end,
or call `failed` if it could not finish. For a final page with posts, call
`ended` after adding them and before rendering. Deliver each load's
outcome once and discard callbacks from an earlier load.

Pass Page Down and Page Up with the index of the article containing
the event, or `None` for the feed itself. They move one post at a time.
At the last post, Page Down can ask for more while keeping focus there.
Appending a page leaves focus where it is. The app handles
Control+Home and Control+End with the same call and the control flag.
Move focus to the focusable element before or after the whole feed,
respectively, for `Focus::Before` and `Focus::After`. Cancel the native
key action when `Reply::handled` is true. Leave other keys to the
browser or the control inside the article, and scroll a newly focused
article into view.

After `failed`, focus stays where it was and the status announces the
failure. The retry button appears outside the feed. On its activation
call `retry`, render, then apply the returned focus before starting the
load. If the app removes a focused retry button for another reason,
the app also moves that focus to a surviving target. Focus returns to
the last article, or to the feed when it is empty. After `ended` the
status announces the end, with a separate app-supplied message when
there were no posts. The [example](examples/feed.rt) renders these
states for the [Chrome check](test_tree_grid.py).

## Sortable lists

Give `SortableList::new` the row names in the app's order. `view` builds a
named list and a polite live region. Give its row callback display content
without focusable elements so the list has one Tab stop. Use `ENGLISH` or
supply a `Words` formatter for the handle labels and announcements. The
formatter receives a one-based place. When a move is canceled, it receives
the original place and row count, even if the app removed the row.

Up, Down, Home and End focus handles. Space or Enter picks up the focused
row and sets the handle's pressed state. `ENGLISH` includes the move keys in
the pickup announcement. A custom `Words` formatter supplies its own
announcement. Up and Down preview the previous and next place in either
text direction. Left and Right are aliases while lifted. Home and End preview
the first and last place. Space or Enter drops the row. Escape or loss of focus cancels the move.
Move focus according to `Reply::focus`,
keep the handle visible, and prevent the key's default when `Reply::handled`
is true. Prevent the default on repeated Space and Enter keydowns at the
handle and skip passing them to `key`. Pass repeated arrow keys through.
Route button activation without a key or pointer event through the same
action. Pass a new handle's focus to `focus` and call `cancel` when focus
leaves a lifted handle.

For a pointer, pass a press on a handle and the primary pointer coordinates
relative to the viewport. Pass the row heights in the app's order, including
spacing, and the current scroll position to `drag`. The first movement past
the threshold lifts the row and previews its current place. Feed each tick's
`edge` result to the host's scroller, then pass the actual scroll position and
pointer back to `drag`. On pointer up call
`release`, and on pointer cancellation call `cancel`. Escape also cancels
a press before it reaches the drag threshold.

A returned `Move` supplies two zero-based indices. Remove the row at `from`,
insert it at `to`, then update the names with `set_names`. A change to the
names or row count during a lift cancels the move. Before replacing or
reordering rows with the same names in the same order, call `cancel` so
the pending move cannot apply to a different row. The preview does not
change the app's order. This component builds all its rows. Moving between
lists, moving several rows, and combining it with `virtual_list` are outside
its scope.

Run `python3 -B stack/ui-primitives/test_tree_grid.py --adapter` to check the
example's event adapter and its planted faults in Chrome without building the app.
Without `--adapter` the command runs that check and those of the tree grid and
the feed. Once Rattle supports the browser target, it also checks the compiled
example's keyboard, mouse and touch input, including a drag that scrolls.

## One-time codes

`OtpField::new("code", 6, Characters::Digits)` keeps ASCII digits. Choose `Characters::Alphanumeric` for ASCII letters and digits. The field has between 1 and 32 slots. Input such as `123 456` or `123-456` loses its separators and keeps any leading zeros. Digits from other scripts are omitted.

Pass the browser's whole input value to `type_text`, including for autofill. If the renderer knows the selection and the replacement text, use `replace` so a paste in the middle keeps the unselected suffix. An overlong edit fills only the available slots, and a nonempty edit with no allowed characters leaves the input alone. Backspace can use the native input, or call `replace` with the deleted range and empty text. Both methods return true only when an incomplete code becomes full. Read `text` and submit it from the app.

Give `view` the field label in the app's language. Style `data-part="slots"` and its `slot` children to draw boxes. Keep the native input focusable and give it a visible focus indication when drawing the slots over it. The field sets `autocomplete="one-time-code"`, with no native length limit so the browser passes an uncut paste. Browser support for filling codes depends on the platform. The renderer owns the caret, selection and input listeners. When an edit is refused, the text on the screen goes back to `text`: in [`ui-web`](../ui-web/README.md) the input's `data-ui-field` does that, and a renderer of your own has to do the same.

## Rich text

`RichText` holds the document, selection and undo history. The app tells it what the user did (`insert_text`, `split` for Enter, `backspace`, `toggle(Mark::Bold)`, `set_kind`, `set_link`, `paste_html`, `undo` ...) and can show the read-only `view`. Save the text from `document()`.

```rust
use ui_primitives::rich_text::{Mark, RichText};

let mut editor = RichText::default();
editor.paste_html("<h1 onclick='x()'>Plan</h1><p>See <a href='javascript:x()'>this</a><script>x()</script>").unwrap();
editor.toggle(Mark::Bold).unwrap();
editor.insert_text(" now").unwrap();  // a heading "Plan", and a paragraph "See this now" with "now" in bold
editor.undo();                        // without " now"
```

| Rule | What it means |
|---|---|
| HTML is read, never kept | The reader builds blocks, bold, italic and links from the few elements it knows. Scripts, styles, frames, SVG and drop-down lists go with their content; of any other element and attribute only the text inside stays. Of a `style` only `font-weight` and `font-style` are read |
| A link leads where it seems to | `Link::new` is the only way to make one, typed or pasted: `http`, `https` or `mailto`, with a host, and without a user, spaces, backslashes or characters that don't show. A pasted link that fails is its text |
| One undo is one word | With the spaces after it. So is a run of deleted letters, a whole composition of an input method, or one other edit. A cancelled composition leaves no step |
| There are limits | A document holds 1,000,000 characters and 20,000 blocks, runs and line breaks, pasted HTML 4 MiB, and an edit past that is refused: it returns `Refused` and leaves the text as it was. Undo keeps 100 steps and 16 MiB, and past that the oldest steps go |

Pass `text/plain` to `paste_text` when `paste_html` is refused or finds nothing. Plain text takes the marks at the insertion point. Each linked run counts its address against the character limit. In the middle of a composition, a paste that not even an empty document has room for is refused, and the composition goes on. Any other edit makes the text composed so far final first, also when it is then refused. Positions count characters. When the platform says which range a key deletes, pass that to `delete_range`: `backspace` and `delete` know letters with combining marks, joined emoji and flags, but not the vowel signs of every script.

For browser editing, pass the page's messages to
[`rich_text::browser::receive`](src/rich_text/browser.rt). It checks both
selection endpoints, any target range and each command argument before
applying the edit. Its patch describes the affected blocks. Render those
blocks with `block_html` and send them with the model selection.
[The ui-web example](../ui-web/README.md#edit-rich-text) shows the connection.

The browser bridge uses clipboard HTML when it yields supported blocks,
including explicit empty blocks. If it yields none, the bridge uses the
clipboard's plain text. It also tracks input-method drafts. Committing a draft
records one undo step. If an app sends undo while a draft is open, the
bridge finishes the draft before choosing what to undo. Redo also finishes
the draft. These commands repaint the document after settling a draft, even
when there is no history step to apply. A changed draft replaces the old redo history.
Browser drop inserts at the pointed-to caret. Lists have one level.
An empty paragraph immediately before a nested list adds no list item.

## Right to left

In a page from right to left, "on" is to the left. The components count from where lines start and take `Key::Right` as the way on, so the app turns what comes from the keyboard and the pointer, once, before it passes it on:

```rust
use ui::i18n::TextDirection;
use ui_primitives::{slider::Slider, Key};

let direction = TextDirection::of("ar"); // or `Translations::direction`
let mut volume = Slider::new(0, 10, 1, 5);
let key = Key::from_name("ArrowLeft", false).unwrap();
volume.key(key.in_direction(direction));
assert_eq!(volume.value(), 6);
assert_eq!(direction.from_start(30.0, 400.0), 370.0); // a pointer in a row 400 wide
```

A browser counts `scrollLeft` down from zero there: pass its absolute value to `scroll`, and scroll to minus `position`. A context menu opens at the pointer, with `left` and `top` as ever; an app that wants it to the left of the pointer places it so itself. [The example](examples/rtl.rt) is one page in English and Arabic.

## Tests

`stack/test.sh ui-primitives` runs them. Each component's tests read its view through `ui::a11y::tree` and `focus_order`, the tree and Tab order a screen reader and keyboard get. The dialog test checks that Tab and Shift+Tab go round inside it, that focus outside is pulled in, and that Escape returns focus to the opener and takes the dialog out of the tree. `stack/controls.py ui-primitives` breaks each behaviour on purpose and checks that exactly its test fails.

`python3 -B stack/ui-primitives/test_touch.py` builds [the touch example](examples/touch.rt) for the browser and touches it in a phone-sized Chrome or Chromium: a long press opens the menu and its lift chooses nothing, the scroll area follows the finger and flings while the page stays still, and a pull from the top loads again. Set `CHROME` to pick the browser. The example also shows how an app puts its listeners on the parts of a component.

`python3 -B stack/ui-primitives/test_rtl.py` does the same with [the page in English and Arabic](examples/rtl.rt): with real keys and a mouse, tabs, a divider and a scroll bar must go the way the arrow or the mouse goes, in both directions.

`python3 -B stack/ui-primitives/test_tree_grid.py` builds [the file example](examples/tree_grid.rt) with Rattle on Linux and opens six views in Chrome or Chromium. It checks the exposed roles, visible rows, column order and real Tab and Shift+Tab traversal. The crate tests cover the state changes between those views.
