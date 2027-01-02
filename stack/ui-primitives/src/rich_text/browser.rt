//! The wire format used by ui-web/rich-text.js. An ASCII header names the
//! action, directed selection, and optional target range in Unicode scalars.
//! A newline separates the header from the verbatim argument.
//! For `paste-html`, a byte count follows the selection instead of a target.
//! The argument contains that many bytes of HTML, then the plain text.

use super::{block_view, fitting, html, Act, Block, Kind, Level, Link, List, Mark, Position, Refused, RichText, Run, Selection};
use super::{MAX_ADDRESS, MAX_CHARACTERS, MAX_HTML};
use ui::render::render_to_string;

/// Replace `removed` blocks at `first` with `added` blocks from the model.
/// An absent removal count repaints the entire surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patch {
    pub first: usize,
    pub removed: Option<usize>,
    pub added: usize,
}

impl Patch {
    pub fn repaint(editor: &RichText) -> Self {
        Patch { first: 0, removed: None, added: editor.document().blocks().len() }
    }
}

/// A malformed request, or an edit that did not fit in the document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejected {
    Message,
    Edit(Refused),
}

enum Action<'a> {
    Select,
    Type(&'a str),
    Replace(&'a str),
    PasteHtml(Vec<Block>),
    PasteText(&'a str),
    ComposeStart,
    Enter,
    Soft,
    Backspace,
    Delete,
    Cut,
    Mark(Mark),
    Kind(Kind),
    Link(Option<Link>),
}

fn kind(name: &str) -> Option<Kind> {
    Some(match name {
        "p" => Kind::Paragraph,
        "ul" => Kind::Item(List::Bulleted),
        "ol" => Kind::Item(List::Numbered),
        _ => {
            let suffix = name.strip_prefix('h')?;
            let level = suffix.parse::<u8>().ok()?;
            if suffix.len() != 1 || !(1..=6).contains(&level) {
                return None;
            }
            Kind::Heading(Level::new(level))
        }
    })
}

fn position(words: &mut std::str::Split<'_, char>, editor: &RichText) -> Option<Position> {
    let block = words.next()?.parse::<usize>().ok()?;
    let offset = words.next()?.parse::<usize>().ok()?;
    (offset <= editor.document().blocks().get(block)?.len()).then_some(Position::new(block, offset))
}

/// Apply a page message. Validate all coordinates, arguments and command
/// names before changing the selection or document. Selection echoes and
/// the end of an undo group send no block data.
pub fn receive(editor: &mut RichText, message: &str) -> Result<Option<Patch>, Rejected> {
    if message.len() > MAX_HTML + 128 && !message.starts_with("paste-html ") {
        if message.starts_with("compose-end\n") && editor.draft.is_some() {
            // As with a final candidate that does not fit, keep the last
            // accepted draft and finish the step without taking this text.
            editor.finish_draft();
            return Err(Rejected::Edit(Refused::DocumentFull));
        }
        return Err(Rejected::Message);
    }
    let end = message.bytes().take(129).position(|byte| byte == b'\n').unwrap_or(message.len());
    if end > 128 {
        return Err(Rejected::Message);
    }
    let header = &message[..end];
    let argument = message.get(end + 1..).unwrap_or("");
    let mut words = header.split(' ');
    let name = words.next().ok_or(Rejected::Message)?;
    let count = editor.document().blocks().len();
    match name {
        "compose-update" | "compose-end" => {
            if words.next().is_some() {
                return Err(Rejected::Message);
            }
            return composition(editor, name, argument);
        }
        _ if editor.draft.is_some() && !matches!(name, "sync" | "undo" | "redo") => return Err(Rejected::Message),
        "sync" | "close" | "undo" | "redo" => {
            if words.next().is_some() || !argument.is_empty() {
                return Err(Rejected::Message);
            }
            if name == "sync" {
                // A replacement slot can ask for the model while the old
                // editor has an unfinished draft.
                editor.compose_cancel();
                return Ok(Some(Patch::repaint(editor)));
            }
            if name == "close" {
                editor.end_step();
                return Ok(None);
            }
            // The page has never been painted with the draft's blocks, even
            // when finishing it leaves no undo or redo step to apply.
            let repaint_draft = editor.draft.is_some();
            editor.finish_draft();
            let redo = name == "redo";
            let affected = editor.history.affected(redo);
            if affected.is_some() {
                if redo { editor.redo(); } else { editor.undo(); }
            }
            return Ok(if repaint_draft {
                Some(Patch::repaint(editor))
            } else {
                affected.map(|(first, last)| changed(editor, count, first, last))
            });
        }
        _ => {}
    }
    let selection = Selection::new(
        position(&mut words, editor).ok_or(Rejected::Message)?,
        position(&mut words, editor).ok_or(Rejected::Message)?,
    );
    let html_length = if name == "paste-html" {
        Some(words.next().filter(|length| !length.is_empty() && length.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|length| length.parse::<usize>().ok()).filter(|&length| length <= MAX_HTML)
            .ok_or(Rejected::Message)?)
    } else {
        None
    };
    let target = if words.clone().next().is_some() {
        let start = position(&mut words, editor).ok_or(Rejected::Message)?;
        let end = position(&mut words, editor).ok_or(Rejected::Message)?;
        if start > end || words.next().is_some()
            || !matches!(name, "type" | "replace" | "enter" | "soft" | "backspace" | "delete" | "compose-start")
        {
            return Err(Rejected::Message);
        }
        Some(Selection::new(start, end))
    } else {
        None
    };
    let action = match name {
        "type" if !argument.is_empty() && argument.chars().count() <= MAX_CHARACTERS => Action::Type(argument),
        "replace" if target.is_some() && argument.chars().count() <= MAX_CHARACTERS => Action::Replace(argument),
        "paste-html" => {
            let length = html_length.ok_or(Rejected::Message)?;
            let html = argument.get(..length).ok_or(Rejected::Message)?;
            let blocks = fitting(html::read_clipboard(html).map_err(Rejected::Edit)?).map_err(Rejected::Edit)?;
            if blocks.is_empty() { Action::PasteText(&argument[length..]) } else { Action::PasteHtml(blocks) }
        }
        "paste-text" => Action::PasteText(argument),
        "kind" => Action::Kind(kind(argument).ok_or(Rejected::Message)?),
        "link" if argument.is_empty() => Action::Link(None),
        "link" if argument.len() <= MAX_ADDRESS => Action::Link(Some(Link::new(argument).ok_or(Rejected::Message)?)),
        _ if !argument.is_empty() => return Err(Rejected::Message),
        "select" => Action::Select,
        "compose-start" => Action::ComposeStart,
        "enter" => Action::Enter,
        "soft" => Action::Soft,
        "backspace" => Action::Backspace,
        "delete" => Action::Delete,
        "cut" => Action::Cut,
        "bold" => Action::Mark(Mark::Bold),
        "italic" => Action::Mark(Mark::Italic),
        _ => return Err(Rejected::Message),
    };

    editor.select(selection);
    let range = target.filter(|range| {
        !range.is_caret() || !matches!(name, "backspace" | "delete")
    }).unwrap_or(selection);
    let (start, end) = (range.start(), range.end());
    let (mut first, mut last) = (start.block, end.block);
    let result = match action {
        Action::Select => return Ok(None),
        Action::ComposeStart => {
            editor.compose_over(range);
            return Ok(None);
        }
        Action::Replace(text) => replace(editor, range, text),
        Action::Type(text) if start != selection.start() || end != selection.end() => replace(editor, range, text),
        Action::Type(text) => editor.insert_text(text),
        Action::PasteHtml(blocks) => editor.paste(blocks),
        Action::PasteText(text) => editor.paste_text(text),
        Action::Enter | Action::Soft => {
            if start != selection.start() || end != selection.end() {
                editor.select(range);
            }
            if matches!(action, Action::Enter) { editor.split() } else { editor.insert_text("\n") }
        }
        Action::Backspace | Action::Delete | Action::Cut => {
            if start != end {
                editor.delete_range(start, end);
            } else if matches!(action, Action::Backspace) {
                if selection.is_caret() && start.offset == 0 && editor.kind() == Kind::Paragraph {
                    first = first.saturating_sub(1);
                }
                editor.backspace();
            } else if matches!(action, Action::Delete) {
                if selection.is_caret() && end.offset == editor.document().blocks()[last].len() {
                    last = (last + 1).min(count - 1);
                }
                editor.delete();
            }
            Ok(())
        }
        Action::Mark(mark) => editor.toggle(mark),
        Action::Kind(kind) => {
            editor.set_kind(kind);
            Ok(())
        }
        Action::Link(link) => editor.set_link(link),
    };
    result.map_err(Rejected::Edit)?;
    Ok(Some(changed(editor, count, first, last)))
}

fn composition(editor: &mut RichText, name: &str, text: &str) -> Result<Option<Patch>, Rejected> {
    let draft = editor.draft.as_ref().ok_or(Rejected::Message)?;
    if name == "compose-update" {
        editor.compose(text).map_err(Rejected::Edit)?;
        return Ok(None);
    }
    // The browser has never received a paint of the draft. Express the
    // delta relative to the blocks that preceded the whole composition.
    let first = draft.start.block;
    let current = draft.end.block - first + 1;
    let before = draft.replaced.as_ref().map_or(current, Vec::len);
    let displayed = editor.document().blocks().len() - current + before;
    editor.compose_end(text).map_err(Rejected::Edit)?;
    Ok(Some(changed(editor, displayed, first, first + before - 1)))
}

fn changed(editor: &RichText, before: usize, first: usize, last: usize) -> Patch {
    let removed = last - first + 1;
    let added = editor.document().blocks().len() - (before - removed);
    Patch { first, removed: Some(removed), added }
}

fn replace(editor: &mut RichText, range: Selection, text: &str) -> Result<(), Refused> {
    let start = range.start();
    let block = &editor.document().blocks()[start.block];
    let marks = block.marks_at(start.offset, !range.is_caret());
    let replacement = Block::new(block.kind(), [Run::new(text, marks)]);
    editor.edit(start, range.end(), vec![replacement], Act::Other)
}

/// HTML of a single editable block, using the same renderer and escaped text
/// and links as the read-only view. Neighboring list items share a list in JS.
pub fn block_html(block: &Block) -> String {
    render_to_string(&block_view(block, true).expect("fixed rich text tags and attributes"))
}
