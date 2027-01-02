// Copyright 2026 Anthropic PBC
// SPDX-License-Identifier: Apache-2.0

//! The report's data (docs/elaborator/s7-report-and-formatter.md §7.1–§7.2): what one run of
//! the checker says about each declaration — the goals its holes left, the obligations its
//! undetermined metavariables left, its errors — as plain values built while the declaration is
//! elaborated, and their two renderings: the JSON document `antt report` writes (the `*_json`
//! functions) and the text `antt check` and the editor show (the `*_text` functions). The text is
//! derived from the same values: there is nothing in it that is not in the JSON (principle 4).
//!
//! The shapes follow §7.2 with the differences the chapter's "As built" paragraph lists — among
//! them: a goal's `id` is `<declaration>/?<k>` (`k`: its hole's number),
//! not the full syntactic path; `Shown.normal` is filled for a GOAL's type
//! only, after the declaration, in a small task of its own (`TaskCx::normal_forms`), and the
//! size cap counts bytes of the printed text; a constraint's sides and a probe's
//! error are strings, not `Shown`/`Error`; `first_difference`, `mentions`, `lowering` and the
//! info tree are not built.

use crate::span::{LineMap, Span};

/// Writes `line` and a newline on standard error, in one write. `eprintln!` panics where standard error cannot be written, and a panic would lose a run's verdict.
/// Outside its tests this crate may not use it: `clippy::print_stderr` is denied at the crate's head. Here the failure is dropped: it can be said nowhere, and it decides nothing.
pub(crate) fn say(line: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let _ = std::io::stderr()
        .lock()
        .write_all(format!("{line}\n").as_bytes());
}

/// The most bytes of one printed term that a message carries (§7.2: "size-capped at 4 KiB with an explicit
/// marker"); the rest is replaced by `…[+N bytes]`. It is also what `antt check`'s text shows of a term of a goal's record that is too long to be shown
/// whole ([`WHOLE_IN_TEXT`]). A goal's record itself holds more: [`GOAL_CAP`].
pub const SHOWN_CAP: usize = 4096;

/// Where a display's PRINTER stops (`Printer::with_output_cap`): under [`SHOWN_CAP`] by the
/// printer's marker and the space before it, so that the text it cuts — at most this many bytes
/// plus those — is exactly within the cap and [`cap`] leaves it as it is. Printing stops there rather than being
/// cut afterward because printing a huge type whole is what cost: showing a goal is now linear in
/// its type, with the text bounded by the cap (a hole under a 100,000-arrow signature: 48 s to
/// check, now under a second).
pub const PRINT_CAP: usize = SHOWN_CAP - 1 - antt_text::print::CUT_MARKER.len();
const _: () = assert!(PRINT_CAP == antt_text::print::SHOWN_BYTES);

/// The most bytes that a goal's record holds of one of its texts: the type as stated, computed and unfolded, a line of the context, a face of the
/// boundary. A text that is cut cannot be pasted back, and a name that cannot be written at the hole is printed unfolded only if the whole print then fits
/// (`elab/seen.rs`), so a small cap costs marks as well as cuts. A bound is needed: a term is printed as a tree, whatever it shares.
/// `antt report` gives the record as it is. `antt check` shows less: [`WHOLE_IN_TEXT`].
pub const GOAL_CAP: usize = 16 * SHOWN_CAP;

/// [`PRINT_CAP`] for a text of a goal's record: where its printer stops, so that the text with the printer's marker is within [`GOAL_CAP`].
pub const GOAL_PRINT_CAP: usize = GOAL_CAP - 1 - antt_text::print::CUT_MARKER.len();

/// Where the printer stops the two sides of a refusal when they are printed once more, for the question where they part alone
/// ([`where_they_differ_further_on`], [`what_they_compute_to`]). As far as a goal's text goes, less one byte: a copy that is told a goal's own cap shows what cannot be named unfolded wherever that
/// fits a goal's room (`elab/seen.rs`, `one_line_of`), and this print is to read as the message's own does, only further.
pub const MATCHED_PRINT_CAP: usize = GOAL_PRINT_CAP - 1;

/// Where the printer stops the computed form of a term that a refusal quotes, which is shown only if it is short. It has a goal's room for what cannot be named (`elab/seen.rs`, `one_line_of`).
pub const COMPUTED_PRINT_CAP: usize = GOAL_PRINT_CAP / 4;

/// The most bytes of one text of a goal's record that `antt check` shows whole. Its reader pays for every word. A
/// longer text is shown as far as [`SHOWN_CAP`], with its length and where the whole is to be had ([`in_text`]).
pub const WHOLE_IN_TEXT: usize = 4 * SHOWN_CAP;

/// Where the printer stops a type that is given to a program as data and not shown to a person (`antt tokens`;
/// [`crate::session::CheckOptions::whole_types`]). It is there against a term that prints exponentially.
pub const DATA_CAP: usize = 16 << 20;

/// How many bytes all such types of one checked file may take together. A type stops where they are spent, though
/// never before the display's cap. It is there against a file with many types that print exponentially.
pub const DATA_ROOM: usize = 256 << 20;

/// The bounds on hover types that are printed whole, for a program ([`crate::session::CheckOptions::whole_types`]),
/// besides [`DATA_CAP`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WholeTypes {
    /// the bytes that all the types of the checked file may take together: [`DATA_ROOM`] for `antt tokens`
    pub room: usize,
    /// the caller's own bound on one type's bytes, if it sets one (`antt tokens --type-limit`)
    pub limit: Option<usize>,
}

/// Which bound stopped the printing of a hover's type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CutBy {
    /// the display's cap ([`PRINT_CAP`])
    Display,
    /// [`DATA_CAP`]
    Type,
    /// [`WholeTypes::room`]
    Answer,
    /// [`WholeTypes::limit`]
    Caller,
}

/// A term or type as the report shows it (§7.2 `Shown`): `glued` is the term as the elaborator
/// holds it — definitions folded, solved metavariables looked through — printed in the goal's
/// context and capped at [`GOAL_CAP`]; `normal`, §7.2's β-normal form with every definition
/// unfolded, is computed for a goal's type only, after the declaration's task in a small task
/// with its own budget (unbounded work that must not cost the declaration its steps), and kept
/// only when it differs from `glued`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub glued: String,
    pub normal: Option<String>,
    /// a text kept here is not the whole of what would print: the printer stopped it or [`cap`]
    /// cut it (the report's `"abridged": true` on this object)
    pub cut: bool,
    /// the text as it was stated, where `glued` is its computed form ([`Entry::ty`], [`FieldLine::ty`])
    pub stated: Option<String>,
}

impl Shown {
    /// A shown term with no distinct normal form (text the elaborator wrote itself, a sort).
    pub fn text(s: impl Into<String>) -> Shown {
        let (glued, cut) = capped(s.into(), GOAL_CAP);
        Shown {
            glued,
            normal: None,
            cut,
            stated: None,
        }
    }

    /// `glued` and `normal` as printed, each capped; `normal` is dropped when it then equals
    /// `glued`.
    pub fn pair(glued: String, normal: String) -> Shown {
        let mut shown = Shown::text(glued);
        shown.set_normal(normal);
        shown
    }

    /// Replaces the glued text, before any normal form is added: capped as the first was.
    pub(crate) fn set_glued(&mut self, glued: String) {
        debug_assert!(self.normal.is_none(), "set_glued comes before set_normal");
        let (glued, cut) = capped(glued, GOAL_CAP);
        self.glued = glued;
        self.cut = cut;
    }

    /// Adds the normal form to a `Shown` that has none yet: capped, and left out when it then
    /// reads as `glued`.
    pub(crate) fn set_normal(&mut self, normal: String) {
        debug_assert!(self.normal.is_none(), "set_normal is called once");
        let (normal, cut) = capped(normal, GOAL_CAP);
        if normal != self.glued {
            self.cut |= cut;
            self.normal = Some(normal);
        }
    }
}

/// `s` cut to [`SHOWN_CAP`] bytes (at a character boundary) with the marker — unless the
/// printer already stopped it ([`PRINT_CAP`]): that text carries its own marker and the count of
/// what follows is not known.
pub fn cap(s: String) -> String {
    capped(s, SHOWN_CAP).0
}

/// [`cap`] for a text of a goal's record: to [`GOAL_CAP`] bytes.
pub fn cap_of_a_goal(s: String) -> String {
    capped(s, GOAL_CAP).0
}

/// `s` cut to `most` bytes as [`cap`] cuts, and whether the text it returns is cut short, here or by the printer before.
fn capped(mut s: String, most: usize) -> (String, bool) {
    if s.ends_with(antt_text::print::CUT_MARKER) {
        return (s, true);
    }
    if s.len() <= most {
        return (s, false);
    }
    let mut cut = most;
    while !s.is_char_boundary(cut) {
        cut -= 1;
    }
    let rest = s.len() - cut;
    s.truncate(cut);
    s.push_str(&format!("…[+{rest} bytes]"));
    (s, true)
}

/// The most bytes one backtick-quoted span keeps inside a message shown as TEXT (`antt check`,
/// the editor's diagnostics): a kernel rejection can quote a whole `hcom` system or a printed type
/// tens of kilobytes long; past this the span keeps its head and its tail around a marker, so the
/// place where two long quoted types differ at the end still shows (the JSON report abridges
/// its messages alike: [`message_json`]). An ordinary unfolded telescope is well under it.
pub const SPAN_CAP: usize = 1200;

/// How much of an over-long span's END is kept (the rest of the budget is its head).
const SPAN_TAIL: usize = 300;

/// The most bytes a [`summary`] keeps.
pub const SUMMARY_CAP: usize = 320;

/// `message` as an error's is shown on every surface: a backtick-quoted span longer than [`SPAN_CAP`] bytes keeps its
/// head and tail around `…[N bytes]…`, and the whole is then capped at [`SHOWN_CAP`]. Messages
/// with nothing long in them come back unchanged. (A backtick is an ordinary name character, so
/// a name containing one mispairs the spans after it: the text is then cut in other places, never
/// lost beyond the caps.)
pub fn abridged(message: &str) -> String {
    cap(with_long_spans_elided(message))
}

/// How many bytes of a line many readers see. They cut each line of a check's output about there (`cut -c1-200`, which counts bytes), to keep
/// antt's long lines out of what they have to read.
pub const LINE: usize = 200;

/// Whether `c` is a space or punctuation that joins two pieces of a message on one line.
fn joins(c: char) -> bool {
    c.is_whitespace() || matches!(c, '—' | ';' | ',' | ':')
}

/// `piece` without what joined it to its neighbors on one line.
fn bare(piece: &str) -> &str {
    piece.trim_start_matches(joins).trim_end_matches(joins)
}

/// What stands for a backtick inside a term while a text is laid out, which takes backticks for quotation marks. No print holds it.
const BACKTICK_IN_A_TERM: &str = "\u{1}";

/// `words` with [`BACKTICK_IN_A_TERM`] for each backtick in a quoted text, `"…"`, that stands between backticks.
fn with_its_texts_masked(words: &str) -> String {
    let (mut out, mut rest, mut quoted) = (String::with_capacity(words.len()), words, false);
    while let Some(at) = rest.find(['`', '"']) {
        let text = antt_text::quoted::extent(&rest[at..]).filter(|_| quoted);
        let end = at + text.unwrap_or(1);
        quoted ^= rest[at..].starts_with('`');
        out += &rest[..at];
        match text {
            Some(_) => out += &rest[at..end].replace('`', BACKTICK_IN_A_TERM),
            None => out += &rest[at..end],
        }
        rest = &rest[end..];
    }
    out + rest
}

fn unmasked(lines: Vec<String>) -> Vec<String> {
    (lines
        .iter()
        .map(|line| line.replace(BACKTICK_IN_A_TERM, "`")))
    .collect()
}

/// `text` cut at each `at` that stands outside backticks.
fn split_outside_quotes<'s>(text: &'s str, at: &str) -> Vec<&'s str> {
    let (mut pieces, mut from, mut quoted) = (Vec::new(), 0, false);
    for (i, c) in text.char_indices() {
        quoted ^= c == '`';
        if !quoted && i >= from && text[i..].starts_with(at) {
            pieces.push(&text[from..i]);
            from = i + at.len();
        }
    }
    pieces.push(&text[from..]);
    pieces
}

/// `message` in lines, for a reader who may see only the first [`LINE`] bytes of each. `around`: how many bytes the caller writes on the
/// first line besides: the place and the kind, and the declaration's name before or after.
///
/// A message whose every line fits is given as [`abridged`] gives it, with each later line indented. Any other is taken apart into pieces, in this order:
/// 1. what to write or do: the parts that say so ([`crate::message::Part::ToDo`]), then the advice;
/// 2. each clause in front, on where two printed terms differ or on what they compute to. The sentence (4) comes before them where each of them shows nothing
///    ([`shows_nothing`]); and where none of them begins "as printed" and the sentence fits its line, unless the first says "differ only where" and fits its line too;
/// 3. each hint that may not bear on what was found ([`crate::message::Part::MayDo`]), and advice that may not
///    ([`crate::message::Message::advice_may_not_bear`]). They do not lead: with none of 1 and 2 they change places with 4;
/// 4. the message's own sentence;
/// 5. each remark that follows the sentence after a dash, and each aside.
///
/// Each piece begins a line, the first at the margin and the others two spaces in. But where there is 1 and no 2, the sentence follows 1 on the first line after a dash, whole or its
/// beginning ([`main_clause`]), if there is room. A piece that does not fit its line is broken after a long
/// backtick-quoted span, where what follows would pass the end of the line. So a line is some words and the long term that they lead up to,
/// and the first line of a piece that is broken holds a term too. Long is over 20 bytes in a clause, whose two quoted halves are its point, and over 60 in a sentence, a
/// remark or an aside, so that a name or a few words to write stay in their sentence. What to do, and a hint that may not bear, are not broken so. Last, each line but the first is [`filled`].
///
/// It shows what [`abridged`] shows, but for the punctuation that joined the pieces: a very long span loses its middle, and after
/// [`SHOWN_CAP`] bytes in all the rest is counted and not shown. What the cap drops is the end of the last pieces; the line of [`to_paste`] stands after them.
pub fn laid_out(message: &crate::message::Message, around: usize) -> Vec<String> {
    let as_antt_writes_it = |place: &crate::message::Place| {
        crate::message::antt_syntax::part(&(*place).into()).into_owned()
    };
    laid_out_placing(message, around, &as_antt_writes_it)
}

/// [`laid_out`] with each place that the message names written as `written` writes it
/// ([`crate::message::antt_syntax::message_placing`]).
pub fn laid_out_placing(
    message: &crate::message::Message,
    around: usize,
    written: &dyn Fn(&crate::message::Place) -> String,
) -> Vec<String> {
    laid_out_spelling(message, around, &|part| match part {
        crate::message::Part::Place(place) => Some(written(place)),
        _ => None,
    })
}

/// [`laid_out`] with each part spelled as `spelled` spells it, and as antt does where that gives `None`
/// ([`crate::message::antt_syntax::message_spelling`]).
pub fn laid_out_spelling(
    message: &crate::message::Message,
    around: usize,
    spelled: &dyn Fn(&crate::message::Part) -> Option<String>,
) -> Vec<String> {
    use crate::message::{Part, antt_syntax};
    let masked = |part: &Part| {
        let text = spelled(part).map_or_else(|| antt_syntax::part(part), Into::into);
        match part {
            Part::Term(_) | Part::Clipped(..) => text.replace('`', BACKTICK_IN_A_TERM),
            _ => with_its_texts_masked(&text),
        }
    };
    let text = |parts: &[Part]| -> String { parts.iter().map(masked).collect() };
    let whole = antt_syntax::message_spelling(message, &|part| Some(masked(part)));
    let whole = abridged(&whole).replace(BACKTICK_IN_A_TERM, "`");
    let set_in = |(k, line): (usize, &str)| match k == 0 || line.is_empty() || line.starts_with(' ')
    {
        true => line.to_string(),
        false => format!("  {line}"),
    };
    let whole: Vec<String> = whole.split('\n').enumerate().map(set_in).collect();
    if (whole.iter().enumerate()).all(|(k, line)| line.len() + [around, 0][k.min(1)] <= LINE) {
        return whole;
    }
    // The pieces, each with how long a span must be to end its line.
    let (mut to_do, mut may_do, mut rest) = (Vec::new(), Vec::new(), String::new());
    for part in message.found() {
        match part {
            Part::ToDo(_) => to_do.push(bare(&text(std::slice::from_ref(part))).to_string()),
            Part::MayDo(_) => {
                may_do.push((
                    bare(&text(std::slice::from_ref(part))).to_string(),
                    usize::MAX,
                ));
            }
            part => rest.push_str(&text(std::slice::from_ref(part))),
        }
    }
    // (an aside is put after the advice, where there is advice: `Message::add_aside`)
    let advice = message.advice().map(text).unwrap_or_default();
    let (mut advice, mut found) = (advice.split('\n'), rest.split('\n'));
    let advised = advice.next().map(|advice| bare(advice).to_string());
    match message.advice_may_not_bear() {
        true => may_do.extend(advised.map(|advice| (advice, usize::MAX))),
        false => to_do.extend(advised),
    }
    to_do.retain(|what| !what.is_empty());
    let mut pieces = vec![(to_do.join("; "), usize::MAX)];
    let (mut clauses, mut sentence) = (Vec::new(), found.next().unwrap_or_default());
    while let Some((clause, after)) = Some(sentence)
        .filter(|sentence| begins_with_a_clause(sentence))
        .and_then(clause_in_front)
    {
        clauses.push((clause.to_string(), 20));
        sentence = after;
    }
    let mut prose = split_outside_quotes(sentence, " — ").into_iter();
    // (Clauses that show nothing give nothing to work from: the sentence comes before them. So it does where none is on the printed sides and it fits its
    // line, but for a clause that says all that differs between the computed sides, whole on its line.)
    let none_as_printed = !clauses
        .iter()
        .any(|(clause, _)| clause.starts_with(AS_PRINTED));
    let before = if to_do.is_empty() { around } else { 2 };
    let fits = |piece: &str| before + piece.len() <= LINE;
    // (one that a line holds goes before a clause that no line holds)
    let alone = |it: &(String, usize)| says_where_alone_they_differ(&it.0) && it.0.len() < LINE;
    if let Some(k) = clauses
        .iter()
        .position(alone)
        .filter(|_| clauses[0].0.len() > LINE)
    {
        clauses[..=k].rotate_right(1);
    }
    let names_the_one_place = (clauses.first())
        .is_some_and(|(clause, _)| says_where_alone_they_differ(clause) && fits(clause));
    if !clauses.is_empty()
        && (clauses.iter().all(|(clause, _)| shows_nothing(clause))
            || (none_as_printed
                && !names_the_one_place
                && prose
                    .as_slice()
                    .first()
                    .is_some_and(|sentence| fits(sentence))))
    {
        pieces.extend(prose.next().map(|sentence| (sentence.to_string(), 60)));
    }
    // (Many readers see the first line alone, and advice alone seldom says what it is about. So the sentence follows it there, if the line has room.)
    if let (false, true, Some(&sentence)) = (
        to_do.is_empty(),
        clauses.is_empty(),
        prose.as_slice().first(),
    ) {
        let begins = main_clause(sentence);
        let has_room = |it: &&str| around + pieces[0].0.len() + " — ".len() + it.len() <= LINE;
        if let Some(said) = [sentence, begins].into_iter().find(has_room)
            && !bare(said).is_empty()
        {
            pieces[0].0 += &format!(" — {}", bare(said));
            pieces.push((sentence[said.len()..].to_string(), 60));
            prose.next();
        }
    }
    pieces.extend(clauses);
    // (a hint that may not bear does not lead: with nothing before it, the sentence goes first)
    if pieces.iter().all(|(piece, _)| bare(piece).is_empty()) {
        pieces.extend(prose.next().map(|sentence| (sentence.to_string(), 60)));
    }
    pieces.extend(may_do);
    let is_to_paste = |line: &&str| line.get(1..).is_some_and(|it| it.starts_with(TO_PASTE));
    let (to_paste, found): (Vec<_>, Vec<_>) = found.partition(is_to_paste);
    pieces.extend(
        prose
            .chain(found)
            .chain(advice)
            .map(|piece| (piece.to_string(), 60)),
    );
    let mut lines = unmasked(pieces_in_lines(&pieces, around, true, None));
    // (where the text was cut, the `use` lines name only what it still shows)
    let was_cut = lines
        .iter()
        .any(|line| line.contains("…[") || line.contains("…`"));
    let supposed = (message.added().iter()).find_map(|added| match added {
        crate::matter::Added::NamesAsWithTheseLines { lines } if was_cut => Some(lines),
        _ => None,
    });
    let to_paste: Vec<String> = match supposed {
        Some(all) => Some(lines_needed(all, lines.iter().map(String::as_str)))
            .filter(|needed| !needed.is_empty())
            .map(|needed| format!("({})", self::to_paste(&needed)))
            .into_iter()
            .collect(),
        None => unmasked(to_paste.into_iter().map(str::to_string).collect()),
    };
    for line in to_paste {
        lines.extend(filled(&format!("  {line}")).lines().map(str::to_string));
    }
    lines
}

/// `sentence` up to its first colon or full stop, or up to the bracket with which it ends. A colon in brackets does not count, nor one behind a single word, as in "`rw`: ".
fn main_clause(sentence: &str) -> &str {
    let (mut quoted, mut depth, mut opens) = (false, 0usize, sentence.len());
    for (i, c) in sentence.char_indices() {
        match c {
            '`' => quoted = !quoted,
            _ if quoted => {}
            '(' => (opens, depth) = (if depth == 0 { i } else { opens }, depth + 1),
            ')' => depth = depth.saturating_sub(1),
            ':' if depth == 0 && sentence[i..].starts_with(": ") && sentence[..i].contains(' ') => {
                return sentences(&sentence[..i])[0];
            }
            _ => {}
        }
    }
    match bare(sentence).ends_with(')') {
        true => sentences(&sentence[..opens])[0],
        false => sentences(sentence)[0],
    }
}

/// A note in lines, for the reader of [`laid_out`]. `before`: how many bytes the caller writes on the first line before it. `label`: what the caller
/// wants after the note's first sentence, " (in \`t\`)". A note that fits its line, label and all, is that line. Of any other, each sentence begins a
/// line, the first at the margin and the others two spaces in. A sentence that does not fit its line is taken apart at each dash and each
/// semicolon, and each part begins a line; and a part that does not fit is broken as a refusal's piece is. Where a sentence quotes
/// a refusal after a colon, each clause in front of that refusal begins a line too, as it does in the refusal. So a reader who cuts the
/// lines sees how each sentence and each part begins. **Nothing is left out**: a note may show what its reader is to write. A note is a plain
/// text, of which antt does not know which part says what to do: whoever writes a long one puts first what its reader needs first.
///
/// It is for printing. A program reads the note itself, whose first words may be fixed ([`note_kind`]).
pub fn note_laid_out(note: &str, before: usize, label: &str) -> Vec<String> {
    if !note.contains('\n') && before + note.len() + label.len() <= LINE {
        return vec![format!("{note}{label}")];
    }
    let (mut pieces, mut first_ends): (Vec<(String, usize)>, _) = (Vec::new(), None);
    let note = with_its_texts_masked(note);
    for sentence in note.split('\n').flat_map(sentences) {
        let (mut from, mut rest) = (
            0,
            quoted_refusal(sentence).map_or(sentence, |at| &sentence[at..]),
        );
        while let Some((clause, after)) = Some(rest)
            .filter(|rest| begins_with_a_clause(rest))
            .and_then(clause_in_front)
        {
            // (the first clause is one piece with the words before it, "That run's refusal: ")
            let end = sentence.len() - rest.len() + clause.len();
            pieces.push((sentence[from..end].to_string(), 20));
            (from, rest) = (sentence.len() - after.len(), after);
        }
        // (what is left of it, whole if that fits a line)
        let left = &sentence[from..];
        let beside = if pieces.is_empty() {
            before + label.len()
        } else {
            2
        };
        match beside + left.len() <= LINE {
            true => pieces.push((left.to_string(), 60)),
            false => pieces.extend(parts(left).into_iter().map(|part| (part.to_string(), 60))),
        }
        first_ends.get_or_insert(pieces.len() - 1);
    }
    let label = first_ends.map(|at| (at, label));
    unmasked(pieces_in_lines(&pieces, before, false, label))
}

/// The parts of a sentence: it is cut at each " — " and "; " outside backticks, brackets and quotation marks. Not at a
/// colon, which often follows a note's fixed first words. A bracket or a mark that has no partner in the sentence leaves the rest of it whole.
/// No part is empty, unless the sentence is.
fn parts(sentence: &str) -> Vec<&str> {
    let (mut all, mut from, mut quoted, mut said, mut depth) = (Vec::new(), 0, false, false, 0);
    for (i, c) in sentence.char_indices() {
        match c {
            '`' => quoted = !quoted,
            '"' if !quoted => said = !said,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            _ => {}
        }
        let joint = [" — ", "; "]
            .into_iter()
            .find(|joint| sentence[i..].starts_with(joint));
        if let Some(joint) = joint.filter(|_| !quoted && !said && depth == 0 && i >= from) {
            all.push(&sentence[from..i]);
            from = i + joint.len();
        }
    }
    all.push(&sentence[from..]);
    if all.iter().any(|part| !bare(part).is_empty()) {
        all.retain(|part| !bare(part).is_empty());
    }
    all
}

/// Where in `sentence` a refusal is quoted: after the first ": " outside backticks that a clause follows ([`begins_with_a_clause`]).
fn quoted_refusal(sentence: &str) -> Option<usize> {
    let mut quoted = false;
    sentence.char_indices().find_map(|(i, c)| {
        quoted ^= c == '`';
        let after = sentence[i..].strip_prefix(": ").filter(|_| !quoted)?;
        begins_with_a_clause(after).then_some(i + 2)
    })
}

/// The sentences of `text`. One ends at a full stop outside backticks that a space follows, or a `)` or a `"` and then a space, which it takes
/// along; but not at the stop of "e.g." or "i.e.".
fn sentences(text: &str) -> Vec<&str> {
    let (mut all, mut from, mut quoted) = (Vec::new(), 0, false);
    for (i, c) in text.char_indices() {
        quoted ^= c == '`';
        if quoted || c != '.' {
            continue;
        }
        let after = &text[i + 1..];
        let closing = after.chars().next().filter(|c| matches!(c, ')' | '"'));
        let end = i + 1 + closing.map_or(0, char::len_utf8);
        let abbreviated = ["e.g", "i.e"].iter().any(|a| text[from..i].ends_with(a));
        if text[end..].starts_with(' ') && !abbreviated {
            all.push(&text[from..end]);
            from = end + 1;
        }
    }
    all.push(&text[from..]);
    all
}

/// `pieces` in lines. Each piece begins a line, the first at the margin and the others two spaces in, and a piece that does not fit its line is broken
/// after a long span ([`laid_out`] says where). With each piece: how long a span must be to end its line, `usize::MAX` for a piece that is
/// never broken. `abridged`: whether a very long span loses its middle and the whole is capped, as there. `label`: what is written after one
/// of the pieces, on that piece's last line. It is no part of the piece, and no line is broken before it.
fn pieces_in_lines(
    pieces: &[(String, usize)],
    around: usize,
    abridged: bool,
    label: Option<(usize, &str)>,
) -> Vec<String> {
    let mut pieces: Vec<(String, usize, &str)> = (pieces.iter().enumerate())
        .map(|(k, (piece, long))| {
            let piece = match abridged {
                true => with_long_spans_elided(bare(piece)),
                false => bare(piece).to_string(),
            };
            let label = label
                .filter(|(at, _)| *at == k)
                .map_or("", |(_, label)| label);
            (piece, *long, label)
        })
        .filter(|(piece, _, label)| !piece.is_empty() || !label.is_empty())
        .collect();
    // One cap for them all.
    let mut left = if abridged { SHOWN_CAP } else { usize::MAX };
    for k in 0..pieces.len() {
        let piece = &pieces[k].0;
        if piece.len() > left {
            let mut cut = left;
            while !piece.is_char_boundary(cut) {
                cut -= 1;
            }
            let dropped: usize = pieces[k..].iter().map(|(piece, ..)| piece.len()).sum();
            pieces[k].0.truncate(cut);
            pieces[k].0 += &format!("…[+{} bytes]", dropped - cut);
            pieces.truncate(k + 1);
            break;
        }
        left -= piece.len();
    }
    let mut lines: Vec<String> = Vec::new();
    for (piece, long, label) in &pieces {
        let (margin, taken) = if lines.is_empty() {
            ("", around)
        } else {
            ("  ", 2)
        };
        if piece.is_empty() || taken + piece.len() <= LINE || *long == usize::MAX {
            lines.push(format!("{margin}{piece}{label}"));
            continue;
        }
        // A line goes on until it holds a long span and what comes next would pass its end. What comes next is some words together with the
        // span that they lead up to, so that a span is not parted from them.
        let (mut line, mut holds_a_long_span) = (margin.to_string(), false);
        let chunks: Vec<&str> = piece.split('`').collect();
        for (n, words) in chunks.iter().enumerate().step_by(2) {
            // (every other chunk is a quoted span; a last backtick with no partner quotes nothing)
            let span = chunks.get(n + 1).filter(|_| n + 2 < chunks.len());
            let mut next = match (span, chunks.get(n + 1)) {
                (Some(span), _) => format!("{words}`{span}`"),
                (None, Some(rest)) => format!("{words}`{rest}"),
                (None, None) => words.to_string(),
            };
            let taken = if lines.is_empty() { around } else { 0 };
            // (Punctuation alone begins no line. What closes the words before it stays with them: a sentence's full stop, a bracket, a quotation
            // mark, which right after a span can only close.)
            let says_something = next.chars().any(|c| c.is_alphanumeric() || c == '`');
            if holds_a_long_span && taken + line.len() + next.len() > LINE && says_something {
                let closes = next.len() - next.trim_start_matches(['.', ')', '"']).len();
                line += &next[..closes];
                next.drain(..closes);
                lines.push(line.trim_end().to_string());
                (line, holds_a_long_span) = ("  ".to_string(), false);
            }
            line += match line.trim().is_empty() {
                true => next.trim_start_matches(joins),
                false => &next,
            };
            holds_a_long_span |= span.is_some_and(|span| span.len() > *long);
        }
        if !line.trim().is_empty() {
            lines.push(line.trim_end().to_string());
        }
        if let Some(last) = lines.last_mut() {
            last.push_str(label);
        }
    }
    // (not the first: many readers take a refusal's first line alone)
    let later = filled(&lines.split_off(lines.len().min(1)).join("\n"));
    lines.extend(later.lines().map(str::to_string));
    lines
}

/// How many bytes of a line most of those readers see who keep the lines under a first one: three in four cut at this or later (docs/elaborator/s7-report-and-formatter.md).
pub const LATER_LINE: usize = 400;

/// `text` with each line that is wider than [`LATER_LINE`] broken at spaces, the lines that go on from it two spaces further in, and four at least. What is quoted in backticks is kept on
/// one line if it fits one. A quoted text, `"…"`, and a mark, `‹…›` or `…[…]`, are one word each. Only a word that is wider than a line passes it.
pub fn filled(text: &str) -> String {
    let lines = text.split('\n').map(|line| match line.len() > LATER_LINE {
        true => line_filled(line),
        false => line.to_string(),
    });
    lines.collect::<Vec<_>>().join("\n")
}

fn line_filled(line: &str) -> String {
    use antt_text::lines::{Break, Joint, Lines, Style, Word};
    let margin = line.len() - line.trim_start_matches(' ').len();
    // where each word begins, and for a word that opens a quote the word that closes it
    let (mut begins, mut closes_at) = (vec![margin], vec![None]);
    let (mut at, mut opened, mut texts_close) = (margin, None, true);
    while let Some(c) = line[at..].chars().next() {
        let rest = &line[at..];
        let near = &rest[..rest.floor_char_boundary(LINE)];
        let upto = |close: char| Some(near.find(close)? + close.len_utf8());
        let whole = match c {
            '"' if texts_close => {
                let text = antt_text::quoted::extent(rest);
                texts_close = text.is_some();
                text
            }
            '‹' => upto('›'),
            '…' if rest.starts_with("…[") => upto(']'),
            _ => None,
        };
        at += whole.unwrap_or(c.len_utf8());
        match (c, opened) {
            ('`', None) => opened = Some(begins.len() - 1),
            ('`', Some(word)) => (closes_at[word], opened) = (Some(begins.len() - 1), None),
            (' ', _) if line[at..].starts_with(|next| next != ' ') => {
                begins.push(at);
                closes_at.push(None);
            }
            _ => {}
        }
    }
    let end = |k: usize| begins.get(k + 1).copied().unwrap_or(line.len());
    let further = (margin + 2).max(4);
    let word = |k: usize| Word {
        width: end(k) - begins[k],
        before: Break::May(Joint::Argument),
        depth: 0,
        closes_at: closes_at[k],
        item_start: false,
    };
    let words: Vec<Word> = (0..begins.len()).map(word).collect();
    let style = Style {
        width: LATER_LINE,
        max_indent: 0,
        max_levels: 0,
        item: 0,
        piece: further - margin,
    };
    let mut lines = Lines::new(&words, style, antt_terms::StackBudget::UNLIMITED);
    lines.fill(margin);
    let mut out = line[..margin].to_string();
    for k in 0..words.len() {
        if k > 0 && lines.of(k) != lines.of(k - 1) {
            out.truncate(out.trim_end_matches(' ').len());
            out += &format!("\n{:further$}", "");
        }
        out += &line[begins[k]..end(k)];
    }
    out
}

/// Whether [`abridged`] shows `message` to its end: long spans may lose their middles, and nothing is cut off.
pub(crate) fn keeps_its_end(message: &str) -> bool {
    with_long_spans_elided(message).len() <= SHOWN_CAP
}

/// Whether [`abridged`] shows a backtick-quoted `span` whole.
pub fn is_quoted_whole(span: &str) -> bool {
    elide_middle(span).len() == span.len()
}

/// `message` with the middle taken out of each backtick-quoted span of over 1,224 bytes: [`abridged`] is this, and then [`cap`].
fn with_long_spans_elided(message: &str) -> String {
    if message.len() <= SPAN_CAP {
        return message.to_string();
    }
    let mut out = String::with_capacity(message.len().min(SHOWN_CAP));
    let mut rest = message;
    while let Some(open) = rest.find('`') {
        out.push_str(&rest[..=open]);
        rest = &rest[open + 1..];
        match rest.find('`') {
            Some(close) => {
                out.push_str(&elide_middle(&rest[..close]));
                out.push('`');
                rest = &rest[close + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

/// `s` if it fits [`SPAN_CAP`], else its head and its last [`SPAN_TAIL`] bytes around a marker
/// counting what was dropped (cuts at character boundaries).
fn elide_middle(s: &str) -> String {
    elide_middle_at(s, SPAN_CAP, SPAN_TAIL)
}

/// [`elide_middle`] for a span that may keep `most` bytes, `end` of them its last.
fn elide_middle_at(s: &str, most: usize, end: usize) -> String {
    // (also not worth it when the marker would be longer than what it replaces)
    if s.len() <= most + 24 {
        return s.to_string();
    }
    let mut head = most - end;
    while !s.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = s.len() - end;
    while !s.is_char_boundary(tail) {
        tail += 1;
    }
    format!("{}…[{} bytes]…{}", &s[..head], tail - head, &s[tail..])
}

/// How every clause of [`where_they_differ`] begins.
pub(crate) const AS_PRINTED: &str = "as printed, the";

/// How a clause of [`what_they_compute_to`] begins that shows something.
const COMPUTED: &str = "computed as far as they go, the";

/// How the clause begins that shows one side as a goal is computed ([`crate::matter::a_long_side`]).
pub(crate) const AS_A_GOAL: &str = "computed as a goal is, one side reads";

/// How the clause of [`where_conversion_refused`] begins.
const PART_BY_PART: &str = "compared part by part, the two types first differ";

/// How the clause of [`what_they_compute_to`] begins that shows nothing, because a side could not be computed.
const NOT_COMPUTED: &str = "what the two";

/// Whether `clause`, a clause in front of a refusal's own sentence ([`clause_in_front`]), shows nothing of the two sides: a side could not be computed,
/// whatever the reason in its brackets quotes; or the two texts agree as far as they are printed, "the first 4096 bytes of the two types are identical".
/// (That two types are identical as printed, from end to end, is a finding.)
pub(crate) fn shows_nothing(clause: &str) -> bool {
    clause.starts_with(NOT_COMPUTED)
        || clause.contains("could not be written out within the step limit")
        || clause.contains("neither side could be written out within the step limit")
        || agree_as_far_as_read(clause)
}

/// Whether `clause` says only that the two texts agree as far as they were read.
pub(crate) fn agree_as_far_as_read(clause: &str) -> bool {
    [AS_PRINTED, COMPUTED].iter().any(|lead| {
        (clause.strip_prefix(lead)).is_some_and(|rest| {
            rest.starts_with(" first ")
                && rest.contains(" bytes of the two ")
                && rest.contains(" identical")
        })
    })
}

/// Whether `message`, a type mismatch's, says nothing of where its two types differ: a side could not be computed
/// ([`what_they_compute_to`]); or the two computed texts agree as far as they are printed; or the two printed ones do
/// ([`where_they_differ`]), and nothing is said of what they compute to. `alike_as_quoted`: the two printed ones do as far as the message quotes them, and its clause was
/// made of longer prints (`elab::error::Sides::alike_as_quoted`): that counts as if the clause said so.
pub(crate) fn says_nothing_of_where_they_differ(message: &str, alike_as_quoted: bool) -> bool {
    // (the clause that begins with `lead` says that the two texts agree as far as they are printed)
    let alike = |lead: &str| {
        (message.find(&format!("{lead} first "))).is_some_and(|at| {
            (message[at..].split(": ").next())
                .is_some_and(|clause| clause.contains(" bytes of the two types are identical"))
        })
    };
    message.contains(&format!(
        "{NOT_COMPUTED} types compute to is not shown, because"
    )) || alike(COMPUTED)
        || ((alike(AS_PRINTED) || alike_as_quoted) && !message.contains(COMPUTED))
}

/// Whether both types of a mismatch print long, and `message` does not say what they compute to.
pub(crate) fn are_long_and_not_computed(message: &str, types: &[String; 2]) -> bool {
    are_long(types) && !message.contains(COMPUTED)
}

pub(crate) fn are_long(types: &[String; 2]) -> bool {
    types.iter().all(|it| it.len() > 1000)
}

/// What a second run heard of where conversion found a mismatch's two types different ([`crate::elab::refused`]): a clause of
/// the message. The two halves are terms, which a front end spells in its own syntax.
pub(crate) fn where_conversion_refused(
    pointed: &crate::elab::refused::Pointed,
) -> crate::message::Parts {
    use crate::message::words;
    const FIRST: &str = PART_BY_PART;
    let names = match &pointed.stuck_on[..] {
        [] => None,
        [one] => Some(format!("`{one}`, which does not unfold here")),
        [one, other, ..] => Some(format!("`{one}` and `{other}`, which do not unfold here")),
    };
    // (one string, not terms of the message: a binder's type may name the binders before it, so it cannot be pasted alone)
    let beneath = match &*pointed.beneath_said {
        "" => String::new(),
        typed if typed.contains(" : ") => format!(", beneath `{typed}`,"),
        // (names alone would read like an application)
        names => format!(", beneath the binders `{names}`,"),
    };
    match (&pointed.pair, names) {
        (Some((expected, found)), names) => crate::m![
            words(format!("{FIRST} where{beneath} one has `")),
            expected,
            words("` (expected) and the other has `"),
            found,
            words(match names {
                Some(names) => format!("` (found): the comparison waits for {names}"),
                None => "` (found)".to_string(),
            })
        ],
        (None, Some(names)) => {
            crate::m![words(format!(
                "{FIRST} at a computation that waits for {names}"
            ))]
        }
        (None, None) => crate::message::Parts::default(),
    }
}

/// What [`differ`] says of two texts that go on differing after the parts that it quotes, or of which one is cut, or that differ before them in implicit arguments.
const FIRST_DIFFER: &str = "first differ";

/// What stands before the one part that [`differ`] quotes where one text ends and the other does not.
const GOES_ON: &str = "and the other goes on with ";

/// Two texts together shorter than this get no clause that says where they differ. (Texts that
/// are identical still get theirs.)
const DIFFERENCE_WORTH_SAYING: usize = 120;

/// Two printed calls ([`crate::elab::FailedAttempt`]) that together take no more bytes than this are quoted in a limit's refusal whatever
/// else the message holds. Two longer ones are quoted, or their definition named, only where that costs the reader nothing of the
/// rest ([`keeps_its_end`]).
pub(crate) const CALLS_WORTH_SHOWING: usize = 600;

/// The most bytes [`where_they_differ`] quotes of the longer of two differing parts, and how many of them are its end.
const DIFFERENCE_CAP: (usize, usize) = (160, 60);

/// The same for the shorter of the two parts: two terms of unlike shape differ from their first word on, and then the shorter one read whole says more than the two ends of
/// each.
const SHORTER_PART_CAP: (usize, usize) = (400, 60);

/// The caps of two differing parts of `one` and `other` bytes, in that order: [`SHORTER_PART_CAP`] for the shorter, the first where they are equally long, and
/// [`DIFFERENCE_CAP`] for the other.
fn caps_of_a_pair(one: usize, other: usize) -> [(usize, usize); 2] {
    match one <= other {
        true => [SHORTER_PART_CAP, DIFFERENCE_CAP],
        false => [DIFFERENCE_CAP, SHORTER_PART_CAP],
    }
}

/// About how many bytes it quotes of the text before the difference.
const BEFORE_DIFFERENCE_CAP: usize = 80;

/// A printed term as tokens: a bracket, a comma or a semicolon alone, or a run without spaces, brackets,
/// commas and semicolons. A string is one token, whatever it holds. A GROUP is what a pair of brackets encloses, or the whole text. A PART is a group with
/// its brackets and the projections behind them, or one token.
struct Printed<'s> {
    text: &'s str,
    /// each token's first byte and the byte after its last
    spans: Vec<(usize, usize)>,
    /// the tokens are not the whole term: the printer cut the text, or it is longer than is read
    cut: bool,
    /// the text ends in the mark for what a read-back did not reach, and the tokens are what stands before the mark: where that is says nothing of the term
    not_reached: bool,
    /// of a text that is cut: the last token of the term itself, of which the cut may have left a part; after it come the printer's mark's own tokens, if it is there
    last_before_the_cut: usize,
    /// for each position, and for the one after the last token: [`Self::group_start`] and [`Self::group_end`]. Made once: looked for anew at each asking, they made the
    /// comparison quadratic in how deep the brackets nest
    groups: Vec<(usize, usize)>,
    /// for each token: where the name that it binds is in scope, if it binds one ([`binders`])
    bound: Vec<Option<Bound>>,
}

/// Where the name that a token of a printed term binds is in scope.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Bound {
    /// the position from which it is in scope, and the first position where it no longer is
    scope: (usize, usize),
    /// The token is a label of a record type. The later fields' types can name it, but it is no bound variable: two labels that are spelled unlike differ.
    label: bool,
}

/// For each position of a printed term, and for the one after its last token: where the item of a list that it stands in ends, or its group does. What stands between a
/// `let` and its `in` ends at that `in`. A whole `let … in` further on ends nothing. `token` gives the token at a position; `groups` is [`Printed::groups`].
fn item_ends<'s>(token: &dyn Fn(usize) -> &'s str, groups: &[(usize, usize)]) -> Vec<usize> {
    let n = groups.len() - 1;
    let mut items = vec![n; n + 1];
    for i in (0..n).rev() {
        items[i] = match token(i) {
            ")" | "}" | "]" | "," | ";" | "|" | "in" => i,
            "(" | "{" | "[" => match groups[i + 1].1 {
                closed if closed < n => items[closed + 1],
                _ => n,
            },
            // (what follows the `let` ends at its `in`, and what stands before it goes on behind that)
            "let" => match items[i + 1] {
                its_in if its_in < n && token(its_in) == "in" => items[its_in + 1],
                end => end,
            },
            _ => items[i + 1],
        };
    }
    items
}

/// For each token of a printed term: where the name that it binds is in scope, if it binds one. `token` gives the token at a position; `groups` is
/// [`Printed::groups`]. A scope ends where its item does ([`item_ends`]). The binders are those of the surface syntax as antt prints it (`antt_text::show`):
/// - `λ x {A} {B = b} (y : T) z. t`. In braces the binder is the last word: `{A}` binds `A`, and `{B = b}` binds `b` at the label `B`.
/// - `(x y : A) → B`, `(x : A) × B` and `{x : A} → B`, in scope after the bracket, so not in `A`. So too a λ's binder in brackets or braces.
/// - `let x : A = d in u`, in scope in `u`; `elim e as P [ c x {l = y} (z → h) ↦ t ]`, where `x`, `y`, `z` and `h` are in scope in `t`.
/// - A line, `(i. A)`; a tube, `φ ↦ j. u`; a label of a record type, `record {x : A; y : B}`, in scope in the later fields' types ([`Bound::label`]), or the name behind it, `0 as x : A`.
fn binders<'s>(token: &dyn Fn(usize) -> &'s str, groups: &[(usize, usize)]) -> Vec<Option<Bound>> {
    let items = item_ends(token, groups);
    let n = items.len() - 1;
    let is = |i: usize, what: &str| i < n && token(i) == what;
    // (no bracket, no sign of the syntax, and no reserved word that can stand where a binder could)
    let a_name = |i: usize| {
        const NO_NAME: [&str; 20] = [
            "(", ")", "{", "}", "[", "]", ",", ";", ":", "=", ".", "|", "↦", "→", "λ", "let", "in",
            "elim", "as", "record",
        ];
        i < n && !NO_NAME.contains(&token(i))
    };
    let part_end = |i: usize| match token(i) {
        "(" | "{" | "[" => (groups[i + 1].1 + 1).min(n),
        _ => i + 1,
    };
    let from = |at: usize| {
        Some(Bound {
            scope: (at, items[at.min(n)]),
            label: false,
        })
    };
    let mut bound: Vec<Option<Bound>> = vec![None; n];
    // A λ's binders run to the full stop. A binder with its type is told by its bracket, below. What stands in the brackets is read by itself, and the run goes on behind them.
    let (mut in_the_run, mut around) = (false, Vec::new());
    for (i, bound) in bound.iter_mut().enumerate() {
        match token(i) {
            "λ" => in_the_run = true,
            "(" => around.push(std::mem::take(&mut in_the_run)),
            ")" => in_the_run = around.pop().unwrap_or(false),
            _ if !in_the_run => {}
            "{" | "}" | "=" => {}
            "." | "[" | "]" | "," | ";" => in_the_run = false,
            word => {
                if !is(i + 1, "=") {
                    *bound = from(if is(i + 1, "}") { i + 2 } else { i });
                }
                in_the_run = !word.ends_with('.');
            }
        }
    }
    // How far an `elim e as P [` has been read at each level of brackets: nothing of it, the `elim`, the `as`. So an `elim`'s cases are told from a system.
    let mut elims = vec![0u8];
    for i in 0..n {
        let level = elims.len() - 1;
        match token(i) {
            "(" => {
                let mut k = i + 1;
                while a_name(k) && !token(k).ends_with('.') {
                    k += 1;
                }
                if k > i + 1 && is(k, ":") {
                    bound[i + 1..k].fill(from(groups[i + 1].1 + 1));
                } else if a_name(k) {
                    bound[i + 1..=k].fill(from(k + 1));
                }
            }
            "{" if a_name(i + 1) && (is(i + 2, ":") || is(i + 2, "as")) => {
                let close = groups[i + 1].1;
                let after_record = i > 0 && token(i - 1) == "record";
                if !after_record && items[i + 1] == close && is(close + 1, "→") {
                    bound[i + 1] = from(close + 1);
                } else {
                    let mut at = i + 1;
                    while at < close {
                        let end = items[at];
                        let label = !is(at + 1, "as");
                        let binder = if label { at } else { at + 2 };
                        // (a bare number binds no word of the text: its mention is `«0»`)
                        let a_word =
                            a_name(binder) && !antt_text::atoms::is_a_number(token(binder));
                        if a_word && is(binder + 1, ":") && end < close {
                            let scope = (end + 1, close);
                            bound[binder] = Some(Bound { scope, label });
                        }
                        at = end + 1;
                    }
                }
            }
            "[" if elims[level] == 2 => {
                let (close, mut at) = (groups[i + 1].1, i + 1);
                while at < close {
                    let (end, mut arrow) = (items[at], at);
                    while arrow < end && token(arrow) != "↦" {
                        arrow = part_end(arrow);
                    }
                    // (the constructor comes first)
                    let mut k = part_end(at);
                    while arrow < end && k < arrow {
                        let two_names = a_name(k + 1) && a_name(k + 3);
                        match token(k) {
                            "(" if two_names && is(k + 2, "→") && is(k + 4, ")") => {
                                bound[k + 1] = from(arrow + 1);
                                bound[k + 3] = from(arrow + 1);
                            }
                            "{" if two_names && is(k + 2, "=") && is(k + 4, "}") => {
                                bound[k + 3] = from(arrow + 1);
                            }
                            _ if a_name(k) => bound[k] = from(arrow + 1),
                            _ => {}
                        }
                        k = part_end(k);
                    }
                    at = end + 1;
                }
            }
            "let" if a_name(i + 1) && (is(i + 2, ":") || is(i + 2, "=")) => {
                let its_in = items[i + 1];
                if is(its_in, "in") {
                    bound[i + 1] = from(its_in + 1);
                }
            }
            "↦" if a_name(i + 1) && token(i + 1).ends_with('.') => bound[i + 1] = from(i + 2),
            _ => {}
        }
        match token(i) {
            "(" | "{" => elims.push(0),
            "[" => {
                elims[level] = 0;
                elims.push(0);
            }
            ")" | "}" | "]" if level > 0 => drop(elims.pop()),
            ")" | "}" | "]" | "," | ";" | "|" => elims[level] = 0,
            "elim" => elims[level] = 1,
            "as" if elims[level] == 1 => elims[level] = 2,
            _ => {}
        }
    }
    bound
}

/// The token of a printed term at these bytes. `⦃ ⦄` bind and label as braces do, and are read as braces.
fn token_at(text: &str, (from, to): (usize, usize)) -> &str {
    match &text[from..to] {
        "⦃" => "{",
        "⦄" => "}",
        token => token,
    }
}

impl<'s> Printed<'s> {
    /// Reads the first `most` bytes at most: a caller's text can be of any size, and the
    /// comparison takes more than linear time.
    fn of(text: &'s str, most: usize) -> Printed<'s> {
        // (a text that ends in the mark for what a read-back did not reach is read up to the mark)
        let whole = text;
        let text = (text.strip_suffix(antt_text::show::NOT_REACHED)).map_or(text, str::trim_end);
        let mut spans = Vec::new();
        let mut start = None;
        // (a string is one token: a `;` or a `)` in it ends nothing)
        let (mut in_string, mut escaped) = (false, false);
        for (i, c) in text.char_indices().take_while(|(i, _)| *i < most) {
            if in_string {
                match c {
                    _ if std::mem::take(&mut escaped) => {}
                    '\\' => escaped = true,
                    '"' => in_string = false,
                    _ => {}
                }
                continue;
            }
            in_string = c == '"';
            // (A `;` ends a record's field. Alone, it leaves the word before it whole, so that a bound variable there still reads as that variable.)
            // (behind a qualifier's dot a square bracket is a part of the name, `List.[]`)
            let in_a_name = || start.is_some_and(|b| text[b..=i].contains(".["));
            let alone = "(){}⦃⦄,;".contains(c) || "[]".contains(c) && !in_a_name();
            if c.is_whitespace() || alone {
                if let Some(b) = start.take() {
                    spans.push((b, i));
                }
                if alone {
                    spans.push((i, i + c.len_utf8()));
                }
            } else if start.is_none() {
                start = Some(i);
            }
        }
        let not_reached = text.len() < whole.len();
        let cut = text.len() > most || not_reached || text.ends_with(antt_text::print::CUT_MARKER);
        if let Some(b) = start.filter(|_| text.len() <= most) {
            spans.push((b, text.len()));
        }
        let mark = match text.ends_with(antt_text::print::CUT_MARKER) {
            true => text.len() - antt_text::print::CUT_MARKER.len(),
            false => text.len(),
        };
        let last_before_the_cut = (spans.partition_point(|span| span.0 < mark)).saturating_sub(1);
        let token = |i: usize| token_at(text, spans[i]);
        let n = spans.len();
        let mut groups = vec![(0, n); n + 1];
        // (forward: the brackets that are open at each position)
        let mut open: Vec<usize> = Vec::new();
        for (i, group) in groups.iter_mut().enumerate() {
            group.0 = open.last().map_or(0, |at| at + 1);
            match (i < n).then(|| token(i)) {
                Some("(" | "{" | "[") => open.push(i),
                Some(")" | "}" | "]") => drop(open.pop()),
                _ => {}
            }
        }
        // (backward: a bracket that opens is closed by the end of the group that begins after it, and its own group ends as the one after that bracket does)
        for i in (0..n).rev() {
            groups[i].1 = match token(i) {
                ")" | "}" | "]" => i,
                "(" | "{" | "[" => match groups[i + 1].1 {
                    closed if closed < n => groups[closed + 1].1,
                    _ => n,
                },
                _ => groups[i + 1].1,
            };
        }
        let bound = binders(&token, &groups);
        Printed {
            text,
            spans,
            cut,
            not_reached,
            last_before_the_cut,
            groups,
            bound,
        }
    }

    fn len(&self) -> usize {
        self.spans.len()
    }

    fn at(&self, i: usize) -> &'s str {
        token_at(self.text, self.spans[i])
    }

    /// The token at `i` without the full stop that ends a `λ`'s binders.
    fn name(&self, i: usize) -> &'s str {
        self.at(i).strip_suffix('.').unwrap_or(self.at(i))
    }

    /// [`Self::name`], or the variable at its head if it is a chain, `x.f`.
    fn head(&self, i: usize) -> &'s str {
        head_and_labels(self.name(i)).0
    }

    fn opens(&self, i: usize) -> bool {
        matches!(self.at(i), "(" | "{" | "[")
    }

    /// Whether the token at `i` is a closing bracket.
    fn closes(&self, i: usize) -> bool {
        matches!(self.at(i), ")" | "}" | "]")
    }

    /// Whether the group around position `i`, or an item of a list in it, ends at `i`.
    fn over(&self, i: usize) -> bool {
        i >= self.len() || self.closes(i) || self.separates(i)
    }

    /// Whether the token at `i` stands between two items of a list.
    fn separates(&self, i: usize) -> bool {
        matches!(self.at(i), "," | ";")
    }

    /// Whether the token at `i` is a label of a record type or value, or of a named argument. A label is not bound, so two that are spelled unlike differ.
    fn label(&self, i: usize) -> bool {
        i > 0
            && matches!(self.at(i - 1), "{" | ";")
            && !self.over(i + 1)
            && matches!(self.at(i + 1), ":" | "=" | "as")
            && self.binds(i).is_none()
    }

    /// If the token at `i` is a variable bound there, as in `λ x y. t` and `(x : A) → B` ([`binders`]): the position from which it is in scope, and the first position where it no longer is.
    fn binds(&self, i: usize) -> Option<(usize, usize)> {
        self.bound[i].filter(|b| !b.label).map(|b| b.scope)
    }

    /// Whether the part at `i` is an unsolved `?N`, alone or applied.
    fn unsolved(&self, i: usize) -> bool {
        let head = (i..self.len()).find(|k| !self.opens(*k));
        head.is_some_and(|k| self.at(k).starts_with('?'))
    }

    /// The text from token `from` up to token `to`, its middle left out past `most` bytes.
    fn quote(&self, from: usize, to: usize, (most, end): (usize, usize)) -> String {
        match from < to {
            true => elide_middle_at(
                &self.text[self.spans[from].0..self.spans[to - 1].1],
                most,
                end,
            ),
            false => String::new(),
        }
    }

    /// The end of the text before token `from`, which is not the first: whole tokens, and as many
    /// as fit in `most` bytes, but at least one. It begins after the last name in it whose binder it would leave out: a reader of the stretch alone could not tell what
    /// such a name is. `None` if that leaves nothing, or a part of the text with no word in it: the stretch is there to be searched for, and `… (` finds every bracket.
    fn before(&self, from: usize, most: usize) -> Option<String> {
        let end = self.spans[from - 1].1;
        let mut first = (self.spans[..from - 1]).partition_point(|span| end - span.0 > most);
        // (each turn leaves more binders out, whose names may stand further on)
        let mut binders = 0;
        while binders < first {
            // (a `_` further on is a blank, and no use of a binder `_`)
            let left_out: Vec<(&str, (usize, usize))> = (binders..first)
                .filter_map(|at| Some((self.name(at), self.bound[at]?.scope)))
                .filter(|(name, _)| *name != "_")
                .collect();
            binders = first;
            let cut_off = |at: &usize| {
                (left_out.iter()).any(|(name, (from, end))| {
                    (*from..*end).contains(at) && *name == self.head(*at)
                })
            };
            first = (first..from).rev().find(cut_off).map_or(first, |at| at + 1);
        }
        let more = if first > 0 { "… " } else { "" };
        // (all that stands before the difference is a place by itself, whatever it holds)
        let a_word = |at: usize| self.at(at).chars().any(char::is_alphanumeric);
        ((first == 0 && first < from) || (first..from).any(a_word))
            .then(|| format!("{more}{}", &self.text[self.spans[first].0..end]))
    }

    /// The names in the tokens from `from` up to `to` whose binders stand before `from`, each once, the outermost binder's first. A reader of those tokens alone could not tell
    /// what such a name is, and it is not in scope where the whole term stands.
    fn bound_further_out(&self, from: usize, to: usize) -> Vec<&'s str> {
        // Where each scope that reaches into those tokens ends and begins, with its name and whether its binder stands before them. In the order of the text, so that one
        // walk tells what is in scope at each token: a text may bind thousands of names.
        let mut edges: Vec<(usize, bool, &str, bool)> = Vec::new();
        for at in 0..to {
            if let Some((begins, ends)) = self.bound[at].map(|bound| bound.scope)
                && begins < ends.min(to)
                && from < ends
            {
                edges.push((begins, true, self.name(at), at < from));
                edges.push((ends, false, self.name(at), at < from));
            }
        }
        edges.sort_unstable();
        let mut edges = edges.into_iter().peekable();
        // (for each name: how many binders before those tokens have it in scope, and how many binders inside those tokens do, which hide the others)
        let mut in_scope: crate::hash::Map<&str, [usize; 2]> = Default::default();
        let mut used: crate::hash::Set<&str> = Default::default();
        for at in from..to {
            while let Some((_, begins, name, outer)) = edges.next_if(|edge| edge.0 <= at) {
                let count = &mut in_scope.entry(name).or_default()[usize::from(!outer)];
                *count = if begins { *count + 1 } else { *count - 1 };
            }
            // (a binder, a label and a blank are no uses of a name)
            if self.bound[at].is_none()
                && !self.label(at)
                && self.at(at) != "_"
                && matches!(in_scope.get(self.head(at)), Some([outer, 0]) if *outer > 0)
            {
                used.insert(self.head(at));
            }
        }
        let mut found: Vec<&str> = Vec::new();
        // (only a binder whose scope reaches those tokens counts: an earlier one of the same spelling, whose scope has ended, has no place in the order)
        let reaches = |at: &usize| self.bound[*at].is_some_and(|bound| from < bound.scope.1);
        for at in (0..from).filter(reaches) {
            if used.contains(self.name(at)) && !found.contains(&self.name(at)) {
                found.push(self.name(at));
            }
        }
        found
    }

    /// The first token of the group around position `i`.
    fn group_start(&self, i: usize) -> usize {
        self.groups[i.min(self.len())].0
    }

    /// The bracket that closes the group around position `i`, or the text's end.
    fn group_end(&self, i: usize) -> usize {
        self.groups[i.min(self.len())].1
    }

    /// The position after the part that begins at `i`.
    fn part_end(&self, i: usize) -> usize {
        match self.opens(i) {
            true => {
                let after = (self.group_end(i + 1) + 1).min(self.len());
                let a_label = after < self.len()
                    && self.spans[after].0 == self.spans[after - 1].1
                    && self.at(after).len() > 1
                    && self.at(after).starts_with('.');
                after + usize::from(a_label)
            }
            false => i + 1,
        }
    }

    /// The projections right behind the brackets that open at `i`, or `""` for none. `None` if the text was cut before them.
    fn projected(&self, i: usize) -> Option<&'s str> {
        let after = self.group_end(i + 1) + 1;
        let labels = (after < self.part_end(i)).then(|| self.at(after));
        (!self.cut || after < self.last_before_the_cut).then(|| labels.unwrap_or(""))
    }

    /// Whether the group around position `i` is a list of items and no one expression: a tuple, a record value or type, a binder with its type, a named
    /// argument, a system, an `elim`'s cases. There an operator stands in one item, and where the items end is not read here.
    fn list(&self, i: usize) -> bool {
        let (mut at, end) = (self.group_start(i), self.group_end(i));
        while at < end {
            let token = self.at(at);
            if matches!(token, "," | ";" | "=" | ":" | "↦" | "|") {
                return true;
            }
            at = self.part_end(at);
        }
        false
    }

    /// The positions of the OPERATORS of the group around position `i`, those of its inner groups left aside; none for a [`Self::list`]. An operator is
    /// a token with no letter and no digit that stands between two parts of the group. Not a name in prefix form, `◌+◌`; not a string; not a hole or a mark that
    /// something is left out. (An operator that is spelled with letters is not known for one. A constant with no letter that stands between two
    /// parts is taken for one: `⊤` in `f ⊤ x`, `∅` in `s ≡ ∅ ∪ t`. So is each piece of a mixfix name, `^⟦` and `⟧`.)
    fn operators(&self, i: usize) -> Vec<usize> {
        if self.list(i) {
            return Vec::new();
        }
        let (start, end) = (self.group_start(i), self.group_end(i));
        let (mut at, mut found) = (start, Vec::new());
        while at < end {
            let spelled = |c: char| c.is_alphanumeric() || matches!(c, '_' | '◌' | '?' | '…' | '"');
            let between = at > start && at + 1 < end;
            if between && !self.opens(at) && !self.at(at).chars().any(spelled) {
                found.push(at);
            }
            at = self.part_end(at);
        }
        found
    }

    /// The OPERAND around position `i`: what stands between two operators of the group around `i`, or between one and the group's start or end; the
    /// whole group if it has no operator. At an operator, or at the group's end: the operand that ends there. Binders that stand before `i`, with the full
    /// stop that ends them, are no part of it: in `λ x y. a + b` the first operand is `a`. Its first position, and the one after its last.
    fn operand(&self, i: usize) -> (usize, usize) {
        let operators = self.operators(i);
        let start = operators.iter().rev().find(|at| **at < i);
        let end = operators.iter().find(|at| **at >= i);
        let mut start = start.map_or(self.group_start(i), |at| at + 1);
        let end = end.map_or(self.group_end(i), |at| *at);
        // (the operators are the body's)
        let mut at = start;
        while at < i.min(end) {
            if self.at(at).ends_with('.') {
                start = at + 1;
            }
            at = self.part_end(at);
        }
        (start, end)
    }

    /// What ends the operand around position `i`: an operator as it is spelled, or `""` for the group's end. `None` if that is not known, since the text
    /// was cut there.
    fn ended_by(&self, i: usize) -> Option<&'s str> {
        let (_, end) = self.operand(i);
        match end < self.group_end(i) {
            true => Some(self.at(end)),
            false if self.cut && end >= self.len() => None,
            false => Some(""),
        }
    }

    /// The operators of the group around position `i` from position `from` on, as they are spelled.
    fn later(&self, i: usize, from: usize) -> Vec<&'s str> {
        (self.operators(i).into_iter())
            .filter(|at| *at >= from)
            .map(|at| self.at(at))
            .collect()
    }

    /// The groups around position `i`, the outermost first, each by a position in it: for the innermost `i` itself, for another the bracket that
    /// opens the next.
    fn around(&self, mut i: usize) -> Vec<usize> {
        let mut all = vec![i];
        while self.group_start(i) > 0 {
            i = self.group_start(i) - 1;
            all.push(i);
        }
        all.reverse();
        all
    }

    /// How many parts stand from `from` up to `to`.
    fn parts(&self, mut from: usize, to: usize) -> usize {
        let mut n = 0;
        while from < to {
            (from, n) = (self.part_end(from), n + 1);
        }
        n
    }
}

/// A word of a print up to its first dot, and from there on. A label, `.f`, a quoted text and a word that ends in its one dot are all head.
fn head_and_labels(word: &str) -> (&str, &str) {
    match word.find('.') {
        Some(dot) if dot > 0 && dot + 1 < word.len() && !word.starts_with('"') => {
            word.split_at(dot)
        }
        _ => (word, ""),
    }
}

/// The names bound at the same place in two printed terms, where a comparison by spelling would go wrong: they are spelled differently, or an outer renaming has one of them.
#[derive(Clone, Default)]
struct Renamed<'s> {
    /// the two spellings, and the positions in the first text from which and before which they are in scope ([`Printed::binds`]); the innermost last
    bound: Vec<(&'s str, &'s str, (usize, usize))>,
    /// where in `bound` each spelling stands, of the first text and of the second, the innermost last: two texts may bind thousands of names
    of_the_first: crate::hash::Map<&'s str, Vec<usize>>,
    of_the_second: crate::hash::Map<&'s str, Vec<usize>>,
    /// the position in the first text that the comparison has come to
    at: usize,
    /// whether any renaming was made, even one whose scope has ended: the clause says so
    any: bool,
    /// whether a level that is not solved yet was passed over ([`an_open_level`]): then "differ only" is not said
    levels: bool,
}

impl<'s> Renamed<'s> {
    /// Whether `x` on the one side and `y` on the other are one name: by the last renaming in scope that
    /// has either, or else by their spelling.
    fn same(&self, x: &str, y: &str) -> bool {
        let ((x, behind_x), (y, behind_y)) = (head_and_labels(x), head_and_labels(y));
        let in_scope = |k: &&usize| {
            let (_, _, (from, end)) = self.bound[**k];
            (from..end).contains(&self.at)
        };
        let last = |places: Option<&Vec<usize>>| places?.iter().rev().find(in_scope).copied();
        behind_x == behind_y
            && match last(self.of_the_first.get(x)).max(last(self.of_the_second.get(y))) {
                Some(k) => self.bound[k].0 == x && self.bound[k].1 == y,
                None => x == y,
            }
    }

    /// `x` and `y` are bound at the same place, and are in scope from the first position of `scope` and before the second.
    fn bind(&mut self, x: &'s str, y: &'s str, scope: (usize, usize)) {
        let k = self.bound.len();
        self.bound.push((x, y, scope));
        self.of_the_first.entry(x).or_default().push(k);
        self.of_the_second.entry(y).or_default().push(k);
        self.any = true;
    }

    /// The comparison has come to position `i` of the first text: the renamings whose scope has ended hold no longer. (A later word with that spelling is another
    /// name: a record's label, say, or a use of one.) [`Self::same`] asks of each whether it is in scope. Scopes nest, so those that have ended are the last: they are
    /// taken off, so that the lists stay short.
    fn come_to(&mut self, i: usize) {
        self.at = i;
        while let Some((x, y, _)) = self.bound.pop_if(|(_, _, (_, end))| *end <= i) {
            self.of_the_first.get_mut(x).map(Vec::pop);
            self.of_the_second.get_mut(y).map(Vec::pop);
        }
    }
}

/// From position `i` of `a` and `j` of `b` on, the positions at which the two stop agreeing: a
/// difference, or the end of either.
fn agree<'s>(
    a: &Printed<'s>,
    b: &Printed<'s>,
    renamed: &mut Renamed<'s>,
    mut i: usize,
    mut j: usize,
) -> (usize, usize) {
    loop {
        renamed.come_to(i);
        if a.over(i) || b.over(j) {
            if i >= a.len() || j >= b.len() {
                return (i, j);
            }
            if a.at(i) != b.at(j) {
                // (one level ends where the other goes on: `{1}` against `{1 ⊔ ?ℓ0}`)
                let Some(closed) = an_open_level(a, b, i, j).filter(|closed| *closed != (i, j))
                else {
                    return (i, j);
                };
                renamed.levels = true;
                (i, j) = closed;
                continue;
            }
        } else if a.at(i).ends_with('.') != b.at(j).ends_with('.') {
            // (a `λ`'s binders end on one side only)
            return (i, j);
        } else if a.label(i) || b.label(j) {
            if a.at(i) != b.at(j) {
                return (i, j);
            }
            // (a field's binder stands apart from the label on one side only: `x as x' : A` against `x : A`)
            let binder = |p: &Printed<'s>, k: usize| match p.label(k) && p.at(k + 1) == "as" {
                true => k + 2,
                false => k,
            };
            let (k, l) = (binder(a, i), binder(b, j));
            if k - i != l - j && k < a.len() && l < b.len() {
                if let Some(bound) = a.bound[k] {
                    renamed.bind(a.name(k), b.name(l), bound.scope);
                }
                (i, j) = (k, l);
            }
        } else if !renamed.same(a.name(i), b.name(j)) {
            if let Some(closed) = an_open_level(a, b, i, j) {
                renamed.levels = true;
                (i, j) = closed;
                continue;
            }
            let (Some(scope), Some(_)) = (a.binds(i), b.binds(j)) else {
                return (i, j);
            };
            renamed.bind(a.name(i), b.name(j), scope);
        }
        (i, j) = (i + 1, j + 1);
    }
}

/// The positions `i` of `a` and `j` of `b` lie each in a level of a level argument, `{0}` and `{?ℓ2}`, or the second of `{0, κ + 1}` and of `{?ℓ0, ?ℓ1 + 1}`, and one of the two
/// levels holds one that is not solved yet: the positions at which the two levels end. Such a level is no difference yet, and unlike a term's `?N` it tells how much of the
/// other text it stands against: the level at its place. So the comparison goes on after it. (Stopped there, it said nothing of `◌≡◌ {0} {A = ℕ} …` against
/// `◌≡◌ {?ℓ2} {A = ℕ} …`, whatever came after.) No arithmetic is done: `{0}` against `{?ℓ0 + 1}`, which no solution makes one, is passed over too.
fn an_open_level(a: &Printed<'_>, b: &Printed<'_>, i: usize, j: usize) -> Option<(usize, usize)> {
    // (the level around the position: from the brace or the comma before it up to the comma or the brace after it. Not in a named argument, `{A = ℕ}`, nor in a binder, `{A : Type 0} →`, and not under
    // brackets of the level's own)
    let level = |p: &Printed<'_>, k: usize| {
        let (start, end) = (p.group_start(k), p.group_end(k));
        if start == 0 || p.at(start - 1) != "{" || end >= p.len() || p.label(start) {
            return None;
        }
        if p.binds(start).is_some() {
            return None;
        }
        let from = (start..k)
            .rev()
            .find(|at| p.at(*at) == ",")
            .map_or(start, |at| at + 1);
        let to = (k..end).find(|at| p.at(*at) == ",").unwrap_or(end);
        Some((from, to))
    };
    let open =
        |p: &Printed<'_>, (from, to): (usize, usize)| (from..to).any(|k| p.at(k).starts_with("?ℓ"));
    let (one, other) = (level(a, i)?, level(b, j)?);
    (open(a, one) || open(b, other)).then_some((one.1, other.1))
}

/// A clause that says where two printed terms first differ as texts, or that they are identical.
/// It ends in ": ", to stand before a refusal's sentence that quotes both. `what` names the two
/// ("types"). Each side is a label ("expected") and its text. Empty when it would add nothing.
/// Evaluates nothing: terms that differ as printed can be equal. Rules: docs/elaborator/s7 §7.2.
pub(crate) fn where_they_differ(what: &str, one: (&str, &str), other: (&str, &str)) -> String {
    differ(AS_PRINTED, what, one, other, true, true, SHOWN_CAP)
}

/// [`where_they_differ`] for two texts that were printed further than a message quotes, for this question alone ([`MATCHED_PRINT_CAP`]): the message's own two
/// texts were cut, and the place at which they part may lie past the cut.
pub(crate) fn where_they_differ_further_on(
    what: &str,
    one: (&str, &str),
    other: (&str, &str),
) -> String {
    differ(AS_PRINTED, what, one, other, true, true, GOAL_CAP)
}

/// [`where_they_differ`] with its first words given. `quoted`: the message quotes the two texts
/// whole. If not, the place is not said, and short texts get their clause like long ones. `widen`: halves that lie in one operand may be widened to
/// take in a later difference, as below; a caller that asks where the FIRST difference begins says no. `most`: how many bytes of each text are read.
fn differ<'s>(
    lead: &str,
    what: &str,
    one: (&str, &'s str),
    other: (&str, &'s str),
    quoted: bool,
    widen: bool,
    most: usize,
) -> String {
    // (a name with a backtick in it would unpair the clause's quotes, which [`own_sentence`] counts)
    if one.1.contains('`') || other.1.contains('`') {
        return String::new();
    }
    // (a side that stands for a term not written out within the step limit cannot be compared as
    // printed; say which side it is, with the head of the other side, rather than nothing)
    if [one.1, other.1].contains(&crate::elab::NOT_SHOWN) {
        let head = |text: &str| crate::message::antt_syntax::clipped(text, 80);
        let (hidden, shown) = match (
            one.1 == crate::elab::NOT_SHOWN,
            other.1 == crate::elab::NOT_SHOWN,
        ) {
            (true, true) => {
                return format!(
                    "{lead} two {what} cannot be compared, neither side could be written out within the step limit: "
                );
            }
            (true, false) => (one.0, (other.0, head(other.1))),
            (false, true) => (other.0, (one.0, head(one.1))),
            (false, false) => unreachable!(),
        };
        return format!(
            "{lead} two {what} cannot be compared, the {hidden} side could not be written out within the step limit (moving a repeated part into a top-level definition may make it small enough), and the other side begins `{}` ({}): ",
            shown.1, shown.0
        );
    }
    let (a, b) = (Printed::of(one.1, most), Printed::of(other.1, most));
    let mut renamed = Renamed::default();
    let (mut i, mut j) = agree(&a, &b, &mut renamed, 0, 0);
    let ends = (a.len(), b.len());
    // (Two implicit arguments as printed are often two spellings of one term. So a later difference outside them is told, if there is one.)
    let named = |p: &Printed<'_>, k: usize| {
        let begins = |k: &usize| p.label(p.group_start(*k)) && p.at(p.group_start(*k) + 1) == "=";
        // (`record {`, `record r.f {` or `record (r.f).g {`)
        let of_a_record = |k: &usize| {
            let before = |i: usize| i.checked_sub(1).map(|i| (i, p.at(i)));
            let mut at = before(p.group_start(*k) - 1);
            if let Some((i, label)) = at
                && label.starts_with('.')
            {
                at = before(i).and_then(|(closes, _)| before(p.group_start(closes)));
            }
            at.is_some_and(|(i, word)| {
                word == "record" || before(i).is_some_and(|it| it.1 == "record")
            })
        };
        (p.around(k).into_iter().skip(1)).find(|k| begins(k) && !of_a_record(k))
    };
    let short_of =
        |p: &Printed<'_>, k: usize| k < p.len() && !(p.cut && k >= p.last_before_the_cut);
    let mut later = (i, j, renamed.clone());
    let passed = loop {
        let (k, l) = (later.0, later.1);
        if lead != AS_PRINTED
            || !(short_of(&a, k) && short_of(&b, l))
            || (a.unsolved(k) || b.unsolved(l))
        {
            break false;
        }
        match (named(&a, k), named(&b, l)) {
            (Some(p), Some(q)) if a.at(a.group_start(p)) == b.at(b.group_start(q)) => {
                // (from the two closing braces; a text that is cut before its own stops at its end, which ends the loop)
                (later.0, later.1) = agree(&a, &b, &mut later.2, a.group_end(p), b.group_end(q));
                // (a bracket in a name, `a]b`, is taken for the end of a group)
                if (later.0, later.1) == (k, l) {
                    break false;
                }
            }
            _ => break (k, l) != (i, j),
        }
    };
    if passed {
        (i, j, renamed) = later;
    }
    // (The two agree as far as one of them was written out. That is no difference, and how far it is says nothing either.)
    if (a.not_reached && i >= a.len()) || (b.not_reached && j >= b.len()) {
        return String::new();
    }
    let cut = a.cut || b.cut;
    // (The printer cuts by bytes, and `{0}` and `{?ℓ2}` differ in length, as two names of one bound variable can: past such a place two texts that agree are cut at unlike places.
    // So there the comparison is over where it comes to either cut, or to a last token that can be what the cut left of the other text's token, as this text spells that.)
    let at_the_cut_of = |p: &Printed<'_>, k: usize, whole: Option<&str>| {
        let left_of = |whole: &str| whole.starts_with(p.at(k));
        let (last, past) = (p.last_before_the_cut, k >= p.len());
        p.cut && !p.not_reached && (past || k > last || (k == last && whole.is_some_and(left_of)))
    };
    let spelled = |q: &Printed<'s>, l: usize, side: fn(&'s str, &'s str) -> (&'s str, &'s str)| {
        let there = (l < q.len()).then(|| q.at(l))?;
        let mut bound = renamed.bound.iter().rev().map(|(x, y, _)| side(x, y));
        Some(bound.find(|(_, y)| *y == there).map_or(there, |(x, _)| x))
    };
    let at_a_cut = at_the_cut_of(&a, i, spelled(&b, j, |x, y| (x, y)))
        || at_the_cut_of(&b, j, spelled(&a, i, |x, y| (y, x)));
    if (i, j) == ends || ((renamed.levels || renamed.any) && at_a_cut) {
        // (two whole texts that differ in open levels alone: nothing is said, as of any difference at something unsolved)
        if renamed.levels && !cut {
            return String::new();
        }
        let names = match (renamed.any, renamed.levels) {
            (false, false) => "",
            (true, false) => " apart from the names of bound variables",
            (false, true) => " apart from levels that are not solved yet",
            (true, true) => {
                " apart from the names of bound variables and levels that are not solved yet"
            }
        };
        let so_far = match cut {
            true => format!(" first {most} bytes of the"),
            false => String::new(),
        };
        return format!("{lead}{so_far} two {what} are identical{names}: ");
    }
    // (nothing is said of a difference at an unsolved `?N`, whatever stands around it)
    if !a.over(i) && !b.over(j) && (a.unsolved(i) || b.unsolved(j)) {
        return String::new();
    }
    // (One long text ends where the other goes on, as an equation against a pair that begins with it. Quoted without their middles the two can read alike.)
    let goes_on = match (i < a.len(), j < b.len()) {
        (true, false) if !b.cut => Some((other.0, one.0, &a, i)),
        (false, true) if !a.cut => Some((one.0, other.0, &b, j)),
        _ => None,
    };
    if let Some((ends, longer, text, at)) = goes_on
        && one.1.len().min(other.1.len()) >= DIFFERENCE_WORTH_SAYING
        && !passed
        && text.group_start(at) == 0
    {
        let rest = text.quote(at, text.len(), DIFFERENCE_CAP);
        let mut names = text.bound_further_out(at, text.len());
        names.retain(|name| a_print_names(&rest, name));
        let beneath = beneath_binders(&[], &names);
        return format!(
            "{lead} two {what} agree until one ends ({ends}), {GOES_ON}`{rest}` ({longer}){beneath}: "
        );
    }
    let by_brackets = if a.over(i) || b.over(j) {
        (
            a.group_start(i).saturating_sub(1),
            (a.group_end(i) + 1).min(a.len()),
            b.group_start(j).saturating_sub(1),
            (b.group_end(j) + 1).min(b.len()),
        )
    } else {
        let (part_a, part_b) = (a.part_end(i), b.part_end(j));
        let (group_a, group_b) = (a.group_end(i), b.group_end(j));
        match a.parts(part_a, group_a) == b.parts(part_b, group_b) {
            true => (i, part_a, j, part_b),
            false => (i, group_a, j, group_b),
        }
    };
    // An operator stands after its first operand, so `e (lf a) && e (lf b)` and `e (nd (lf a) (lf b))` agree up to `e (`, past the place at which the
    // terms part. So the halves go by the operators where there are any. The rule: docs/elaborator/s7 §7.2.
    let only = |to_a: usize, to_b: usize| {
        let mut rest = renamed.clone();
        !cut && agree(&a, &b, &mut rest, to_a, to_b) == ends && !rest.levels
    };
    let by_operators = || {
        // (The groups around the difference, the outermost first. The texts agree up to the difference, but for whole implicit arguments, so the two have as many.)
        let levels = a.around(i).into_iter().zip(b.around(j));
        // (two groups are read by their operators only if neither is a list of items)
        let parted = levels
            .filter(|(p, q)| !a.list(*p) && !b.list(*q))
            .find(|(p, q)| match (a.ended_by(*p), b.ended_by(*q)) {
                (Some(one), Some(other)) => one != other,
                _ => false,
            });
        if let Some((p, q)) = parted {
            return Some((
                a.operand(p).0,
                a.group_end(p),
                b.operand(q).0,
                b.group_end(q),
            ));
        }
        if a.list(i) || b.list(j) || (a.operators(i).is_empty() && b.operators(j).is_empty()) {
            return None;
        }
        let ((start_a, end_a), (start_b, end_b)) = (a.operand(i), b.operand(j));
        let wide = (start_a, a.group_end(i), start_b, b.group_end(j));
        // (halves that are the two texts whole say nothing, and would take a true pointer away)
        let whole = (wide.0, wide.2) == (0, 0) && (wide.1, wide.3) == ends;
        if !whole && a.later(i, end_a) != b.later(j, end_b) {
            return Some(wide);
        }
        let narrow = if i >= end_a || j >= end_b {
            (start_a, end_a, start_b, end_b)
        } else {
            let (part_a, part_b) = (a.part_end(i), b.part_end(j));
            match a.parts(part_a, end_a) == b.parts(part_b, end_b) {
                true => (i, part_a, j, part_b),
                false => (i, end_a, j, end_b),
            }
        };
        let widened = widen && !whole && !only(narrow.1, narrow.3) && only(wide.1, wide.3);
        Some(if widened { wide } else { narrow })
    };
    // (not where a half would be empty, or where the two would read alike once their middles are left out)
    let (from_a, to_a, from_b, to_b) = by_operators()
        .filter(|(from_a, to_a, from_b, to_b)| {
            from_a < to_a
                && from_b < to_b
                && a.quote(*from_a, *to_a, DIFFERENCE_CAP)
                    != b.quote(*from_b, *to_b, DIFFERENCE_CAP)
        })
        .unwrap_or(by_brackets);
    // (a projection too stands after what it takes from, so `(g a).0` and `(f a b)` agree up to `(`: quote the outermost brackets whose projections differ)
    let brackets = |p: &Printed<'_>, k: usize| {
        let mut all = p.around(k);
        all.pop();
        all
    };
    let projected = (brackets(&a, i).into_iter().zip(brackets(&b, j))).find(|(p, q)| {
        (a.part_end(*p) > to_a || b.part_end(*q) > to_b)
            && ((*p, *q) != (0, 0) || (a.part_end(*p), b.part_end(*q)) != ends)
            && (a.projected(*p).zip(b.projected(*q))).is_some_and(|(x, y)| x != y)
    });
    let (from_a, to_a, from_b, to_b) = projected.map_or((from_a, to_a, from_b, to_b), |(p, q)| {
        (p, a.part_end(p), q, b.part_end(q))
    });
    if ((from_a, from_b) == (0, 0) && (to_a, to_b) == ends)
        || (quoted && one.1.len() + other.1.len() < DIFFERENCE_WORTH_SAYING)
    {
        return String::new();
    }
    let how = match !passed && only(to_a, to_b) {
        true => "differ only",
        false => FIRST_DIFFER,
    };
    // (the place is the first side's: the other may spell its bound names differently)
    let place = match from_a {
        _ if !quoted => String::new(),
        0 => ", at the start,".to_string(),
        _ => (a.before(from_a, BEFORE_DIFFERENCE_CAP))
            .map_or_else(String::new, |stretch| format!(", right after `{stretch}`,")),
    };
    let whole = (usize::MAX - 24, 0);
    let [cap_a, cap_b] = caps_of_a_pair(
        a.quote(from_a, to_a, whole).len(),
        b.quote(from_b, to_b, whole).len(),
    );
    let (half_a, half_b) = (a.quote(from_a, to_a, cap_a), b.quote(from_b, to_b, cap_b));
    // (only the names that a half shows: its middle may be left out)
    let mut names = [
        a.bound_further_out(from_a, to_a),
        b.bound_further_out(from_b, to_b),
    ];
    for (names, half) in names.iter_mut().zip([&half_a, &half_b]) {
        names.retain(|name| a_print_names(half, name));
    }
    let beneath = beneath_binders(&names[0], &names[1])
        + if passed {
            ", past a difference in implicit arguments"
        } else {
            ""
        };
    format!(
        "{lead} two {what} {how} where one has `{half_a}` ({}){place} and the other has `{half_b}` ({}){beneath}: ",
        one.0, other.0,
    )
}

/// What [`differ`] says after its two halves if either shows names that its text binds further out ([`Printed::bound_further_out`]), `one` and `other`: such a half does not
/// paste where the whole term stands. The words are those of [`where_conversion_refused`].
fn beneath_binders(one: &[&str], other: &[&str]) -> String {
    let beneath = |names: &[&str]| match names {
        [name] => format!("beneath the binder `{name}`"),
        _ => format!("beneath the binders `{}`", names.join(" ")),
    };
    match (one, other) {
        ([], []) => String::new(),
        _ if one == other => format!(", both {}", beneath(one)),
        (_, []) => format!(", the one {}", beneath(one)),
        ([], _) => format!(", the other {}", beneath(other)),
        _ => format!(", the one {}, the other {}", beneath(one), beneath(other)),
    }
}

/// How the normal form of one side of a refusal begins: a clause for the END of its message, for a normal form that is too long for
/// [`what_they_compute_to`]'s clause to quote whole. `is` is the side's label. At most [`UNLIKE_CAP`] bytes are quoted, up to the end of a word, unless it is short but for a text ([`is_short_but_for_a_text`]). So a
/// reader sees what kind of thing a name stands for, a function type say. A text that fits is quoted whole: with calls
/// shown a normal form can be far shorter than without. `None` if the text holds a backtick.
pub(crate) fn how_it_begins(is: &str, normal: &str) -> Option<String> {
    const COMPUTED: &str = " — computed as far as it goes, the";
    if normal.contains('`') {
        return None;
    }
    if normal.len() <= UNLIKE_CAP || is_short_but_for_a_text(normal) {
        return Some(format!("{COMPUTED} {is} one is `{normal}`"));
    }
    let mut end = UNLIKE_CAP;
    while !normal.is_char_boundary(end) {
        end -= 1;
    }
    let end = normal[..end].rfind(' ').unwrap_or(end);
    Some(format!("{COMPUTED} {is} one begins `{} …`", &normal[..end]))
}

/// The most bytes that may stand beside the text in [`is_short_but_for_a_text`].
const BESIDE_A_TEXT: usize = 80;

/// Whether the print `shown` holds one quoted text, has at most [`BESIDE_A_TEXT`] bytes beside it, and is not cut as a quoted span ([`SPAN_CAP`]). A library can say in such a type why a claim
/// fails, so it is quoted whole.
fn is_short_but_for_a_text(shown: &str) -> bool {
    let marks = shown.replace("\\\\", "").replace("\\\"", "");
    let text = shown.find('"').zip(shown.rfind('"'));
    text.is_some_and(|(from, to)| shown.len() - (to - from) <= BESIDE_A_TEXT)
        && marks.matches('"').count() == 2
        && is_quoted_whole(shown)
}

/// What the two sides of a refusal compute to: a clause for the front of its message, without the
/// ": " that joins it on. Each side is its label and a [`Goal`] that stands in for it: `goal` holds
/// the side as quoted and its normal form, and `normal_note` says why there is none. Empty when
/// computing shows nothing that the quoted sides do not. The rules: docs/elaborator/s7, section 7.2.
///
/// `whatever_they_show`: the clause is made even if computing seems to show nothing that the quoted sides do not. For sides in whose normal forms
/// eliminators are shown as calls (`elab/shown_calls.rs`): WHETHER the clause is said is asked of the same sides with none shown, since a call that
/// a clause has left reads as the call that was written, and yet something has computed. `read`: how many bytes of each text are read.
pub(crate) fn what_they_compute_to(
    what: &str,
    one: (&str, &Goal),
    other: (&str, &Goal),
    whatever_they_show: bool,
    read: usize,
) -> String {
    let the_two = format!("{COMPUTED} two {what}");
    // (a note's first clause: what follows that is advice about a goal)
    let missing: Vec<String> = [one, other]
        .iter()
        .filter_map(|(is, side)| Some((is, side.normal_note.as_deref()?)))
        .filter_map(|(is, note)| Some((is, note.split(" — ").next()?.split(": ").next()?)))
        .map(|(is, why)| format!("{is}: {why}"))
        .collect();
    let failed = match missing.len() {
        0 => "",
        1 => "one could not",
        _ => "neither could",
    };
    if !missing.is_empty() {
        let why = missing.join("; ");
        return format!(
            "{NOT_COMPUTED} {what} compute to is not shown, because {failed} be computed ({why})"
        );
    }
    let (Some(x), Some(y)) = (&one.1.goal, &other.1.goal) else {
        return String::new();
    };
    let normal = |side: &Shown| side.normal.clone().unwrap_or_else(|| side.glued.clone());
    let (nx, ny) = (normal(x), normal(y));
    if x.normal.is_none() && y.normal.is_none() && !whatever_they_show {
        return String::new();
    }
    if nx.contains('`') || ny.contains('`') {
        return String::new();
    }
    // how the two parts that a clause quotes begin, or the two texts where it quotes none: if
    // unfolding leaves that unchanged, the quoted sides already show what was compared there
    // (In operator form a part begins with an operand, `x ⊕ y`. So the first word that holds no letter and no digit and stands in no
    // inner bracket counts too: unfolding may change the operator and leave the operand.)
    let head = |part: &str| {
        // (a space follows a system's bracket: `[ i = 0 ↦ a ]`)
        let part = part.trim_start_matches(['(', '{', '⦃', '[', ' ']);
        let mut depth = 0i32;
        let symbol = part.split(' ').find(|word| {
            let outside = depth == 0;
            depth += word.matches(['(', '{', '⦃', '[']).count() as i32;
            depth -= word.matches([')', '}', '⦄', ']']).count() as i32;
            depth < 0 || (outside && !word.is_empty() && !word.chars().any(char::is_alphanumeric))
        });
        let symbol = symbol.filter(|word| !word.contains([')', '}', '⦄', ']']));
        (
            part.split(' ').next().map(str::to_string),
            symbol.map(str::to_string),
        )
    };
    // (The word is that at which the first difference begins. The operator is looked for in the halves as they are told, which may have been
    // widened. A quoted side has `x ≡ y` where its normal form has `Path A x y`, so only the one is widened: by the halves as told alone, computing
    // would seem to have changed how they begin.)
    let halves = |said: &str| match said.split('`').collect::<Vec<_>>()[..] {
        [lead, p, ..] if lead.ends_with(GOES_ON) => Some([head(p), head("")]),
        [_, p, _, q, ..] => Some([head(p), head(q)]),
        _ => None,
    };
    let heads = |x: &str, y: &str| {
        let clause = |widen| differ(COMPUTED, what, (one.0, x), (other.0, y), false, widen, read);
        match (halves(&clause(false)), halves(&clause(true))) {
            (Some([p, q]), Some([wide_p, wide_q])) => [(p.0, wide_p.1), (q.0, wide_q.1)],
            _ => [head(x), head(y)],
        }
    };
    let said = differ(
        COMPUTED,
        what,
        (one.0, &nx),
        (other.0, &ny),
        false,
        true,
        read,
    );
    if !whatever_they_show && heads(&nx, &ny) == heads(&x.glued, &y.glued) {
        return String::new();
    }
    let (most, end) = DIFFERENCE_CAP;
    let quoted = |side: &str| match is_short_but_for_a_text(side) {
        true => side.to_string(),
        false => elide_middle_at(side, most, end),
    };
    // (the text is what there is to tell, unless the other side begins alike and holds a text too)
    let tells = |one: &str, other: &str| {
        let heads_differ = || one.split(' ').next() != other.split(' ').next();
        is_short_but_for_a_text(one) && (!other.contains('"') || heads_differ())
    };
    let a_text = tells(&nx, &ny) || tells(&ny, &nx);
    let cut = |side: &&String| side.ends_with(antt_text::print::CUT_MARKER);
    match said.strip_suffix(": ") {
        Some(said) if nx.len() + ny.len() >= DIFFERENCE_WORTH_SAYING && !a_text => said.to_string(),
        _ if [&nx, &ny].iter().any(cut) && !a_text => {
            format!(
                "{the_two} differ, and at least one is too long to quote (over {SHOWN_CAP} bytes)"
            )
        }
        _ => format!(
            "{the_two} are `{}` ({}) and `{}` ({})",
            quoted(&nx),
            one.0,
            quoted(&ny),
            other.0
        ),
    }
}

/// The words of a printed term: what stands between blanks, brackets, `;`, `,` and backticks. (A binder keeps its dot, `λ x'.`, and so is no mention of `x'`.)
fn words_of_a_print(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || "(){}⦃⦄[];,`".contains(c))
        .filter(|word| !word.is_empty())
}

/// Whether the printed term `text` has the word `name`, alone or at the head of a chain, `name.f`.
pub(crate) fn a_print_names(text: &str, name: &str) -> bool {
    let name = crate::names::spelled(name);
    (words_of_a_print(text).map(crate::names::spelled))
        .any(|word| word == name || head_and_labels(&word).0 == name)
}

/// Whether the printed term `text` has `name` as a word, or as the beginning or the end of a dotted one.
pub(crate) fn a_print_shows(text: &str, name: &str) -> bool {
    let name = crate::names::spelled(name);
    (words_of_a_print(text).map(crate::names::spelled))
        .any(|word| format!(".{word}.").contains(&format!(".{name}.")))
}

/// [`what_they_compute_to`]'s clause that quotes the two normal forms and points at nothing. A text that is longer than [`UNLIKE_CAP`] is
/// quoted without its middle if `however_long`. `None` if it is not, if a text is cut or holds a backtick, if there is none, or if what is
/// quoted of the two reads alike.
pub(crate) fn what_they_compute_to_whole(
    what: &str,
    one: (&str, &Goal),
    other: (&str, &Goal),
    however_long: bool,
) -> Option<String> {
    let (most, end) = DIFFERENCE_CAP;
    let normal = |side: &Goal| {
        let shown = side.goal.as_ref()?;
        let text = shown.normal.as_ref().unwrap_or(&shown.glued);
        let quotable = (however_long || text.len() <= UNLIKE_CAP)
            && !text.contains('`')
            && !text.ends_with(antt_text::print::CUT_MARKER);
        quotable.then(|| elide_middle_at(text, most, end))
    };
    let (x, y) = (normal(one.1)?, normal(other.1)?);
    // (two that read alike but for how many bytes their middles had tell nothing)
    let ends = |s: &str| {
        let (head, rest) = s.split_once("…[")?;
        Some((head.to_string(), rest.split_once(" bytes]…")?.1.to_string()))
    };
    (x != y && (ends(&x).is_none() || ends(&x) != ends(&y))).then(|| {
        format!(
            "{COMPUTED} two {what} are `{x}` ({}) and `{y}` ({})",
            one.0, other.0
        )
    })
}

/// Whether `clause`, one of [`what_they_compute_to`]'s or [`where_they_differ`]'s, names the one pair of parts in which the two texts differ, at one place or more.
pub(crate) fn says_where_alone_they_differ(clause: &str) -> bool {
    let before_what_it_quotes = clause.split('`').next().unwrap_or_default();
    before_what_it_quotes.ends_with("differ only where one has ")
}

/// Whether `clause`, one of [`what_they_compute_to`]'s, says where the two texts first differ.
pub(crate) fn says_where_they_first_differ(clause: &str) -> bool {
    let before_what_it_quotes = clause.split('`').next().unwrap_or_default();
    before_what_it_quotes.ends_with(&format!("{FIRST_DIFFER} where one has "))
}

/// Whether one of the two halves that `clause` quotes, one of [`what_they_compute_to`]'s, begins as an `elim` does: the two texts part at an
/// eliminator. A clause quotes the one side's half first and the other's second, and no half holds a backtick.
pub(crate) fn parts_at_an_eliminator(clause: &str) -> bool {
    (clause.split('`').skip(1).step_by(2).take(2))
        .any(|half| half.trim_start_matches('(').starts_with("elim "))
}

/// The most bytes of either half, as it reads with no call shown, of a pair that is told as terms and goes out as data. A longer one is
/// told only as a text ([`the_pair_as_text`]).
pub(crate) const UNLIKE_CAP: usize = DIFFERENCE_CAP.0;

/// The one pair in which the normal forms of a refusal's two sides differ: a clause for the front of its message, without the ": "
/// that joins it on, in [`what_they_compute_to`]'s place and words. It is made from the two terms (`session/words/unlike.rs`), not from their
/// texts, which end at [`SHOWN_CAP`] bytes. Its two halves are terms, which a front end spells in its own syntax. Each side is
/// its label and its half. `places`: at how many places the two sides have the pair.
pub(crate) fn the_one_pair(
    what: &str,
    one: (&str, &crate::message::Part),
    other: (&str, &crate::message::Part),
    places: usize,
) -> crate::message::Parts {
    use crate::message::words;
    let times = match places {
        1 => String::new(),
        n => format!(", in {n} places"),
    };
    crate::m![
        words(format!("{COMPUTED} two {what} differ only where one has `")),
        one.1,
        words(format!("` ({}) and the other has `", one.0)),
        other.1,
        words(format!("` ({}){times}", other.0))
    ]
}

/// [`what_they_compute_to`]'s clause that quotes the two computed sides whole, in its words, with the sides as terms, which a front end spells in its own
/// syntax. Each side is its label and what it computes to, or the side as it is quoted if it was not computed.
pub(crate) fn the_two_whole(
    what: &str,
    one: (&str, &crate::message::Part),
    other: (&str, &crate::message::Part),
) -> crate::message::Parts {
    use crate::message::words;
    crate::m![
        words(format!("{COMPUTED} two {what} are `")),
        one.1,
        words(format!("` ({}) and `", one.0)),
        other.1,
        words(format!("` ({})", other.0))
    ]
}

/// [`the_one_pair`] as a text: each half as antt shows it, with calls shown, and without its middle if it is long. `None`: a half cannot be
/// quoted, or the two read alike cut as the longer is.
pub(crate) fn the_pair_as_text(
    what: &str,
    one: (&str, &crate::message::Part),
    other: (&str, &crate::message::Part),
    places: usize,
) -> Option<String> {
    use crate::message::{Part, antt_syntax};
    let caps = caps_of_a_pair(
        antt_syntax::part(one.1).len(),
        antt_syntax::part(other.1).len(),
    );
    let half = |part, (most, end)| {
        let shown = antt_syntax::part(part);
        let quotable = !shown.contains('`') && !shown.ends_with(antt_text::print::CUT_MARKER);
        quotable.then(|| Part::AsPrinted(elide_middle_at(&shown, most, end)))
    };
    let (x, y) = (half(one.1, caps[0])?, half(other.1, caps[1])?);
    // (Two that read alike with both cut as the longer is tell nothing. One of them whole beside the other's mark would hide the place on one side; the clause said instead
    // points at it.)
    if half(one.1, DIFFERENCE_CAP) == half(other.1, DIFFERENCE_CAP) {
        return None;
    }
    let said = the_one_pair(what, (one.0, &x), (other.0, &y), places);
    (x != y).then(|| antt_syntax::parts(said.as_slice()))
}

/// A message's first line for a program (§7.2 `Error.summary` as built): its first line once
/// [`own_sentence`] has dropped the clauses in front, and before
/// a kernel rejection's located term (` (at \`…`); when that is still longer than [`SUMMARY_CAP`]
/// it is cut back to the last clause boundary (`. `, ` — `, `; `, `: `) that fits, else the last
/// space, with a marker counting the bytes of the message not shown.
pub fn summary(message: &str) -> String {
    let message = own_sentence(message);
    let mut end = message.find('\n').unwrap_or(message.len());
    if let Some(k) = message[..end].find(" (at `") {
        end = k;
    }
    // every quoted term kept short, so the sentence around the terms survives ("`a…` versus
    // `b…`" rather than the head of `a` alone)
    let head = brief_spans(&message[..end]);
    let dropped = |shown: usize| message.len().saturating_sub(shown);
    if head.len() <= SUMMARY_CAP {
        return match dropped(end) {
            0 => head,
            n => format!("{} …[+{n} bytes]", head.trim_end()),
        };
    }
    let mut cut = SUMMARY_CAP;
    while !head.is_char_boundary(cut) {
        cut -= 1;
    }
    let window = &head[..cut];
    let at = [". ", " — ", "; ", ": "]
        .iter()
        .filter_map(|sep| window.rfind(sep).map(|k| k + sep.trim_end().len()))
        .max()
        .filter(|k| *k >= SUMMARY_CAP / 3)
        .or_else(|| window.rfind(' '))
        .unwrap_or(cut);
    // (the count is of the MESSAGE beyond what is shown: the rest of this line as written, and
    // every later line)
    let rest_of_head = head.len() - at;
    format!(
        "{} …[+{} bytes]",
        head[..at].trim_end(),
        dropped(end) + rest_of_head
    )
}

/// Whether `message` begins with a clause that [`where_they_differ`], [`what_they_compute_to`] or [`where_conversion_refused`] puts before a refusal's own sentence.
pub(crate) fn begins_with_a_clause(message: &str) -> bool {
    [AS_PRINTED, COMPUTED, NOT_COMPUTED, AS_A_GOAL, PART_BY_PART]
        .iter()
        .any(|lead| message.starts_with(lead))
}

/// The clause that `message` begins with ([`begins_with_a_clause`]), and what follows it. The clause ends at its first ": " or "; " outside
/// backticks and parentheses. `None`: it has no such end.
fn clause_in_front(message: &str) -> Option<(&str, &str)> {
    let (mut quoted, mut depth) = (false, 0);
    let (end, _) = message.char_indices().find(|(i, c)| {
        match c {
            '`' => quoted = !quoted,
            '(' if !quoted => depth += 1,
            ')' if !quoted => depth -= 1,
            _ => {}
        }
        !quoted && depth == 0 && matches!(c, ':' | ';') && message[i + 1..].starts_with(' ')
    })?;
    Some((&message[..end], &message[end + 2..]))
}

/// `message` without the clauses in front of a refusal's own sentence ([`clause_in_front`]).
fn own_sentence(message: &str) -> &str {
    let mut rest = message;
    while begins_with_a_clause(rest) {
        match clause_in_front(rest) {
            Some((_, after)) => rest = after,
            None => return message,
        }
    }
    rest
}

/// `s` with every backtick-quoted span longer than [`BRIEF_SPAN`] bytes cut to its head and `…`.
fn brief_spans(s: &str) -> String {
    let mut out = String::with_capacity(s.len().min(SUMMARY_CAP * 2));
    let mut rest = s;
    while let Some(open) = rest.find('`') {
        out.push_str(&rest[..=open]);
        rest = &rest[open + 1..];
        match rest.find('`') {
            Some(close) => {
                let span = &rest[..close];
                if span.len() > BRIEF_SPAN {
                    let mut cut = BRIEF_SPAN;
                    while !span.is_char_boundary(cut) {
                        cut -= 1;
                    }
                    out.push_str(span[..cut].trim_end());
                    out.push('…');
                } else {
                    out.push_str(span);
                }
                out.push('`');
                rest = &rest[close + 1..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out
}

/// The most bytes a quoted term keeps inside a [`summary`] (a qualified name usually fits; a
/// term shows its head).
const BRIEF_SPAN: usize = 72;

/// What sort of binder a context entry is (§7.2 `context[].kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    /// a variable of an ordinary type
    Term,
    /// a dimension variable `i : 𝕀`
    Dim,
    /// a cofibration variable `φ : 𝔽`
    Cof,
    /// the (never written) proof of a `[φ]` hypothesis
    Prf,
    /// a defined variable `x ≔ v : A`: a `let`, or an index that a match has solved
    Def,
}

impl EntryKind {
    pub fn name(self) -> &'static str {
        match self {
            EntryKind::Term => "term",
            EntryKind::Dim => "dim",
            EntryKind::Cof => "cof",
            EntryKind::Prf => "prf",
            EntryKind::Def => "def",
        }
    }
}

/// One binder of a goal's context (§7.2 `context[]`): outermost first, but behind those that its type names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// the name the body at the goal writes it by, or a fresh variant when it cannot (then
    /// `in_scope` is false), or `_`
    pub name: String,
    pub kind: EntryKind,
    /// its type; `None` only for a hypothesis whose type is too large to write out (`note` says so, and the text prints it in place of one)
    /// (at a hole, of a line that is too wide or that the declaration's own text binds, it may be computed. [`Shown::stated`] then has it as stated.)
    pub ty: Option<Shown>,
    /// `ty.glued` filled over lines: the same text with line breaks in it. Beside no value: in [`BY_SHAPE`]'s room, the first line behind the name, for a hypothesis whose line
    /// would be too wide. Under a value: in [`UNDER_A_COMPUTED_FORM`]'s room, behind `: `, if the type is too wide for that line. `None` elsewhere, and where the text cannot be filled whole
    pub ty_lines: Option<Vec<String>>,
    /// its value, for a `Def` entry
    pub value: Option<Shown>,
    /// `value.glued` filled over lines likewise, if it is too wide for a line behind the name and takes no more than [`LINES_OF_AN_ASIDE`]
    pub value_lines: Option<Vec<String>>,
    /// the goal can be read without the value: it is a `let`'s, or what a `let`'s pattern takes apart, so it stands in the source; but not if a type or face of the goal names the variable and some type is too large to write out, nor if it tells where the constant of an `unfold … in` comes from
    pub value_is_spare: bool,
    /// whether the body at the goal can write this binder by `name`
    pub in_scope: bool,
    /// a remark the text shows after the line: "not in scope", the `elim` scrutinee's
    /// restriction, a binder told apart from a global of the same name
    pub note: Option<String>,
}

impl Entry {
    fn holds_a_form(&self) -> bool {
        (self.value.as_ref()).is_some_and(|it| marks_in(&it.glued).form)
    }

    /// A value that shows the constant of an `unfold … in` is to be shown, if it fits a line.
    pub(crate) fn keep_a_value_with_a_form(&mut self) {
        let wide = is_too_wide(self.value.as_ref(), around_a_value(self));
        self.value_is_spare &= wide || !self.holds_a_form();
    }

    /// The value with its blanks filled in. If one of them brings such a constant, the source does not have it there, unless the value `held_a_form` that waited.
    pub(crate) fn fill_in_its_value(&mut self, value: String, held_a_form: bool) {
        let had_one = held_a_form || self.holds_a_form();
        self.value = Some(Shown::text(value));
        if !had_one {
            self.keep_a_value_with_a_form();
        }
    }
}

/// A variable of a goal's context whose type is a declared record, or a definition that states a record type (§7.2 `records[]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordInScope {
    /// as [`Entry::name`]
    pub variable: String,
    /// the module that declares the record or that definition, as a module's report names it; empty in a file that is no module
    pub module: String,
    /// the record's own name, or that definition's
    pub record: String,
    /// the last field first, and after a field that is a record its own fields
    pub fields: Vec<FieldLine>,
    /// how many more fields there are, at the least
    pub left_out: u32,
    /// The labels of the variable's fields, with no types, the last first; and after a field whose type computes to a record, declared or with labels, its own in their order, three deep.
    pub paths: Vec<Vec<String>>,
    /// false if `paths` may lack some: the steps ran out, or the variable's type could not be had here
    pub paths_are_whole: bool,
    /// the names that a host has put behind the variable's, `c.old`; a field that is so spelled is written `(c).old`
    pub lent: Vec<String>,
}

/// A field of a [`RecordInScope`], or a field of such a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldLine {
    /// the labels of the projections from the variable, in order
    pub labels: Vec<String>,
    /// computed much as a goal's type is ([`Goal::computed`]), and then with [`Shown::stated`]; else as it is stated
    pub ty: Shown,
    /// the implicit ones among the binders that `ty` shows, which it shows as it shows the others
    pub implicit: Vec<crate::ast::ImplicitBinder>,
}

/// The remark on a line whose type has these implicit arguments: `implicit: {X} ⦃o⦄`.
pub(crate) fn implicit_arguments(binders: &[crate::ast::ImplicitBinder]) -> Option<String> {
    let shown: Vec<String> = binders.iter().map(|b| b.shown()).collect();
    (!binders.is_empty()).then(|| format!("implicit: {}", shown.join(" ")))
}

impl RecordInScope {
    /// The projection as a text writes it, `c.f.g`.
    pub fn term(&self, field: &FieldLine) -> String {
        self.projection(&field.labels)
    }

    /// The projections `labels` from the variable, as a text writes them.
    pub fn projection(&self, labels: &[String]) -> String {
        let lent = self.lent.iter().map(String::as_str);
        let taken = |label: &String| antt_text::show::is_lent_behind(lent, &self.variable, label);
        let bare = !labels.first().is_some_and(taken);
        crate::names::chain(&crate::names::written(&self.variable), bare, labels)
    }
}

/// One face of the partial element a hole's filler must extend (§7.2 `boundary[]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Face {
    /// the cofibration, as written in declarations (`i = 0`)
    pub face: String,
    /// the value there, printed in the goal's context; where [`Self::is_the_call`] holds, the function's own call at the face instead
    pub term: Option<Shown>,
    /// `term.glued` filled over lines of [`UNDER_A_COMPUTED_FORM`]'s width, if it is too wide for a line behind the face and takes no more than [`LINES_OF_AN_ASIDE`]
    pub lines: Option<Vec<String>>,
    /// `term` is not the computed value but the function's own call at the face, `g (n2 (n1 t))`, whose value it is: the value names a variable that no text can write, so it could not be pasted
    /// back (matches §16.6 (b)). In the JSON such a face has `"term": null` and the text under `"call"`.
    pub is_the_call: bool,
}

/// The outcome of a filled hole's contents `{! e !}` (§4.7's probe).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Probe {
    /// the declaration with the contents in the probe's place, and every other probe a bare hole, is not rejected: by its elaboration,
    /// at the kernel's door, or by the kernel's word on its written clauses; a `mutual` block too
    pub fits: bool,
    /// when it does not fit: the message of that text's rejection; where the hole has several goals, all but the first point to the first
    pub error: Option<String>,
    /// the same error as data, for a program reading the report: its kind, its own span (which can be a part of the contents, or lie
    /// outside them), the two types its message shows when it shows them, and
    /// the places its legend names (s7 §7.2 `Goal.probe`); `Some` exactly when `fits` is false
    pub refusal: Option<Refusal>,
    /// when something stays undetermined in that text which the declaration with a bare hole there does not leave open, so that the
    /// text is not rejected but withheld (§5.7), or when a blank of the contents waits for a hole outside them: the sentence that says
    /// what, as printed. Or when a comparison of that text still waits for a hole outside the contents ([`Self::owed`]): then not all of it has been checked, and that it is not
    /// rejected says less than "it fits". `None` where `fits` is false
    pub unchecked: Option<String>,
    /// The texts of the declaration whose comparison, in the run with the contents in place, still waited for a hole OUTSIDE the contents when that run ended: in the order of the source, each place
    /// once. A face of a path constructor's case is one comparison for all the clauses beneath its node (matches §14.4), placed at the first of them: so a clash of the contents with a
    /// neighbor can lie behind another clause's hole, and the place that waits need not be the probe's own clause. Empty where `fits` is false
    pub owed: Vec<Waiting>,
}

/// A probe's error as data, beside its message ([`Probe::refusal`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub kind: crate::elab::error::ElabErrorKind,
    pub span: Span,
    pub related: Vec<crate::elab::error::Related>,
    pub expected: Option<String>,
    pub actual: Option<String>,
}

/// An entry of a declaration's `auxiliary` list (s7 §7.1). A shared implicit's value prints with
/// the other auxiliaries folded, as small as the solution found for it; a lifted `where` function
/// or a compiled case prints as large as it was written. All three can be long, so `type` and
/// `body` are each cut by [`cap`], and the entry carries `"abridged": true` when one was cut.
pub fn aux_json(a: &crate::session::AuxReport) -> Value {
    // (a text may come cut already: at a literal that is too long to be written)
    let [(shown_ty, ty_cut), (shown_body, body_cut)] =
        [&a.ty, &a.body].map(|text| capped(text.to_string(), SHOWN_CAP));
    let cut = ty_cut || body_cut;
    let mut j = json!({"name": &*a.name, "what": a.what, "type": shown_ty, "body": shown_body});
    if cut {
        j["abridged"] = json!(true);
    }
    j
}

/// An error's `expected` and `actual` (s7 §7.2) written into its object `o`: each a `Shown` with
/// the printed type as `glued`, present only when the message shows that side. A long type keeps
/// its head and its tail around a marker exactly as the same type does inside the abridged message
/// ([`message_json`]), so the two agree as long as the whole-message cut at [`SHOWN_CAP`] falls
/// after that span (it reaches a side that is its message's fourth long printed term, or later, and
/// can reach the sides of a refusal at a limit, which come last in a message that may be long before them).
/// `true` if one was cut.
pub fn sides_json(o: &mut Value, expected: Option<&str>, actual: Option<&str>) -> bool {
    let mut cut = false;
    for (key, side) in [("expected", expected), ("actual", actual)] {
        if let Some(s) = side {
            let shown = elide_middle(s);
            cut |= shown != s;
            o[key] = json!({"glued": shown});
        }
    }
    cut
}

/// The first word of a note that reports an internal fault of antt's which the verdict may not
/// show (`docs/elaborator/s7-report-and-formatter.md` lists the eleven there are).
pub const INTERNAL_NOTE: &str = "internal:";

/// Where messages send bug reports.
pub const REPORT_BUGS_TO: &str = "antt's owners (antt's README.md says where)";

/// A note that tells of a bug of antt's own: `what` behind [`INTERNAL_NOTE`], by which a gate can go.
pub fn internal_note(what: impl std::fmt::Display) -> String {
    format!("{INTERNAL_NOTE} {what}")
}

/// The first words of a note of the kind [`NoteKind::LargeSolution`].
pub const LARGE_SOLUTION_NOTE: &str = "large solution:";

/// The first words of a note of the kind [`NoteKind::SolvedLate`].
pub const SOLVED_LATE_NOTE: &str = "solved late:";

/// The first words of the note that says why antt does not say whether a probe `{! e !}` fits
/// (`docs/elaborator/s4-bidirectional-rules.md` §4.7).
pub const PROBE_NOT_JUDGED_NOTE: &str = "probe not judged:";

/// The first words of the note that says which binders of a goal are the signature's implicit arguments ([`implicit_binders_note`]).
pub const IMPLICIT_BINDERS_NOTE: &str = "in this goal,";

/// The note at a hole whose goal shows the implicit binders `names` of the signature as explicit binders. There is at
/// least one. It explains nothing but the goal, so it goes where the goal goes (`DeclReport::notes_without_goals`).
pub fn implicit_binders_note(names: &[&crate::ast::ImplicitBinder]) -> String {
    let plain: Vec<String> = (names.iter())
        .map(|x| format!("`{}`", crate::names::shown(&x.name)))
        .collect();
    let brackets = match names.iter().any(|x| x.instance) {
        true => "in its binder's brackets",
        false => "in braces",
    };
    match names {
        [one] => format!(
            "{IMPLICIT_BINDERS_NOTE} the binder {} is the signature's implicit argument: a λ here leaves it out, or writes `{}` at its place",
            plain[0],
            one.shown()
        ),
        _ => format!(
            "{IMPLICIT_BINDERS_NOTE} the binders {} are the signature's implicit arguments: a λ here leaves them out, or writes each {brackets} at its place",
            plain.join(", ")
        ),
    }
}

/// A remark on a declaration that is no error: where it stands, what it is about, and what it says. A declaration's notes are in [`crate::session::DeclReport::noted`]; those of
/// a module loaded from its checked file, in [`crate::artifact::NotedDecl::noted`].
///
/// The kind is given where the note is made, by the code that knows what it is telling of, and is kept in both caches: nobody has to read it off the words.
/// For now the message is a single string, already printed in antt's syntax ([`crate::message::Part::Unsorted`]); it is not yet split into parts.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Note {
    pub at: Span,
    pub kind: NoteKind,
    pub message: crate::message::Message,
}

impl Note {
    /// The note that says `words` at `at`.
    pub fn new(at: Span, kind: NoteKind, words: impl Into<String>) -> Note {
        Note {
            at,
            kind,
            message: words.into().into(),
        }
    }

    /// What it says, in antt's syntax.
    pub fn words(&self) -> String {
        crate::message::antt_syntax::message(&self.message)
    }

    /// Adds this note to `told`, unless `told` has it already: a text may be read more than once. If `told` holds a whole note that a tactic was called while something was open
    /// (`went_by` in `elab/forms/mod.rs`), another such note is cut to its first sentence: one open blank gives a note to every call below it.
    pub(crate) fn joins(mut self, told: &mut Vec<Note>) {
        const GOES_ON: &str = " It went by what is known";
        if self.kind != NoteKind::Tactic {
            if !told.contains(&self) {
                told.push(self);
            }
            return;
        }
        let cut = |note: &Note| note.words().split(GOES_ON).next().map(str::to_string);
        let alike = || told.iter().filter(|it| it.kind == NoteKind::Tactic);
        let first = cut(&self);
        if alike().any(|it| it.at == self.at && cut(it) == first) {
            return;
        }
        if self.words().contains(GOES_ON) && alike().any(|it| it.words().contains(GOES_ON)) {
            self = Note::new(self.at, self.kind, first.unwrap_or_default());
        }
        told.push(self);
    }

    /// Its place and its words: what [`crate::session::DeclReport::notes`] holds of it.
    pub fn spelled(&self) -> (Span, String) {
        (self.at, self.words())
    }
}

/// What a [`Note`] is about. The list is closed: a new kind is a change that every reader's `match` sees.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NoteKind {
    /// A fault of antt's own, which the verdict may not show. A gate can fail on it. Its words begin with [`INTERNAL_NOTE`].
    Internal,
    /// Something left to inference was solved by a large term: writing it may make the declaration cheaper to check.
    LargeSolution,
    /// Comparisons ran for most of the declaration's steps without something that is left to inference: writing it may make the declaration cheaper to check.
    SolvedLate,
    /// Why antt does not say whether a probe `{! e !}` fits.
    ProbeNotJudged,
    /// Which binders of a goal are the signature's implicit arguments. It explains the goal alone.
    ImplicitBinders,
    /// A pattern binds a variable that is spelled like a constructor of the type matched, or like a definition that may have been meant; or the type takes too long to compute, so that antt cannot tell. The one kind that is a warning.
    VariableLikeAConstructor,
    /// What a metavariable `?N` that the report shows stands for: a term that waits for its type, or did. Also the note that counts such terms beyond those told one by one.
    WaitingTerm,
    /// It stands at the place that the term of a [`NoteKind::WaitingTerm`] note waits for.
    WaitedFor,
    /// The declaration shares the fate of its `mutual` block, or of a check that stopped at it: which declaration to look at. Where it is the scope checker that refused the
    /// block, the other members' notes say the same and are [`NoteKind::NotChecked`].
    WithItsBlock,
    /// The scope checker never checked the declaration, for an error that is reported elsewhere: its reason. One reason is that another member of its `mutual` block was refused.
    NotChecked,
    /// How the scope checker read a word of a pattern or a term, where the author may have meant something else.
    PatternRead,
    /// Text under a cofibration that can never hold: it is neither checked nor used.
    NeverHolds,
    /// A name on an `unfolding` line, or in an `unfold … in`, that unfolds nothing there.
    UnfoldsNothing,
    /// An `elim` is on a term and not a variable, so that no pattern takes the term's place in the cases' goals.
    ElimOnATerm,
    /// antt ran the declaration more than once: which run's refusal or result is told, and what became of the other, such as the term that a trial run took for a blank. Or a limit cut a run short after its refusal was written.
    WhichRunIsTold,
    /// The editor shows no types inside the declaration: recording them would pass a limit.
    NoTypesRecorded,
    /// Under `--allow-holes`: a limit stopped the kernel at a constant that the signature of a declaration with holes names, so that the declaration stands in for nothing. Or the signature leaves a level to a body with holes.
    SignatureNotAdmitted,
    /// What came of running a refused function again with what it asked for unfolded: [`crate::session::DeclReport::unfolding_help`] in words.
    UnfoldingHelp,
    /// What a tactic says of its own call, one of antt's or a host's.
    Tactic,
    /// A tactic stands in a signature, an `abbrev` or an `unfoldable` definition, so others read the term that it found.
    TacticReadByOthers,
    /// A tactic has found a term of a type that is plainly data, of which another term would mean something else.
    TacticChoseData,
    /// A tactic has made no use of an entry of its list.
    TacticIdleEntry,
    /// The check of the written clauses has passed over `elim` expressions, since others nest too deep in them, or could not read a right side again.
    CasesNotChecked,
}

impl NoteKind {
    pub const ALL: [NoteKind; 23] = [
        NoteKind::Internal,
        NoteKind::LargeSolution,
        NoteKind::SolvedLate,
        NoteKind::ProbeNotJudged,
        NoteKind::ImplicitBinders,
        NoteKind::VariableLikeAConstructor,
        NoteKind::WaitingTerm,
        NoteKind::WaitedFor,
        NoteKind::WithItsBlock,
        NoteKind::NotChecked,
        NoteKind::PatternRead,
        NoteKind::NeverHolds,
        NoteKind::UnfoldsNothing,
        NoteKind::ElimOnATerm,
        NoteKind::WhichRunIsTold,
        NoteKind::NoTypesRecorded,
        NoteKind::SignatureNotAdmitted,
        NoteKind::UnfoldingHelp,
        NoteKind::Tactic,
        NoteKind::TacticReadByOthers,
        NoteKind::TacticChoseData,
        NoteKind::TacticIdleEntry,
        NoteKind::CasesNotChecked,
    ];

    /// The kind's name in the two caches: each kind has one, and no two have the same ([`NoteKind::of_key`] reads it back).
    pub fn key(self) -> &'static str {
        match self {
            NoteKind::Internal => "internal",
            NoteKind::LargeSolution => "large-solution",
            NoteKind::SolvedLate => "solved-late",
            NoteKind::ProbeNotJudged => "probe-not-judged",
            NoteKind::ImplicitBinders => "implicit-binders",
            NoteKind::VariableLikeAConstructor => "variable-like-a-constructor",
            NoteKind::WaitingTerm => "waiting-term",
            NoteKind::WaitedFor => "waited-for",
            NoteKind::WithItsBlock => "with-its-block",
            NoteKind::NotChecked => "not-checked",
            NoteKind::PatternRead => "pattern-read",
            NoteKind::NeverHolds => "never-holds",
            NoteKind::UnfoldsNothing => "unfolds-nothing",
            NoteKind::ElimOnATerm => "elim-on-a-term",
            NoteKind::WhichRunIsTold => "which-run-is-told",
            NoteKind::NoTypesRecorded => "no-types-recorded",
            NoteKind::SignatureNotAdmitted => "signature-not-admitted",
            NoteKind::UnfoldingHelp => "unfolding-help",
            NoteKind::Tactic => "tactic",
            NoteKind::TacticReadByOthers => "tactic-read-by-others",
            NoteKind::TacticChoseData => "tactic-chose-data",
            NoteKind::TacticIdleEntry => "tactic-idle-entry",
            NoteKind::CasesNotChecked => "cases-not-checked",
        }
    }

    /// The kind whose [`NoteKind::key`] is `key`.
    pub fn of_key(key: &str) -> Option<NoteKind> {
        NoteKind::ALL.into_iter().find(|kind| kind.key() == key)
    }

    /// A note's `kind` in `antt report`, for the ten kinds that have one there; [`note_kind`] says what each is for. `None` for the others: the report gives
    /// their notes with no `kind`.
    pub fn name(self) -> Option<&'static str> {
        match self {
            NoteKind::Internal
            | NoteKind::LargeSolution
            | NoteKind::SolvedLate
            | NoteKind::ProbeNotJudged
            | NoteKind::ImplicitBinders
            | NoteKind::VariableLikeAConstructor
            | NoteKind::WaitingTerm
            | NoteKind::WaitedFor
            | NoteKind::TacticReadByOthers
            | NoteKind::TacticChoseData => Some(self.key()),
            NoteKind::WithItsBlock
            | NoteKind::NotChecked
            | NoteKind::PatternRead
            | NoteKind::NeverHolds
            | NoteKind::UnfoldsNothing
            | NoteKind::ElimOnATerm
            | NoteKind::WhichRunIsTold
            | NoteKind::NoTypesRecorded
            | NoteKind::SignatureNotAdmitted
            | NoteKind::UnfoldingHelp
            | NoteKind::Tactic
            | NoteKind::TacticIdleEntry
            | NoteKind::CasesNotChecked => None,
        }
    }

    /// Whether a note of this kind is a warning: it moves no verdict and no exit status, and tells of something that is likely not what the author meant.
    /// `antt check` labels it `warning:` and not `note:`.
    pub fn is_a_warning(self) -> bool {
        self == NoteKind::VariableLikeAConstructor
    }
}

/// [`NoteKind::name`] read off a note's words, for whoever has the words alone; whoever has the [`Note`] goes by its kind. A note's `kind` in `antt report`, for a note that has one: `"internal"` for a note that begins
/// with [`INTERNAL_NOTE`], so that a gate can fail on it as data; `"large-solution"` for one that
/// begins with [`LARGE_SOLUTION_NOTE`] and `"solved-late"` for [`SOLVED_LATE_NOTE`], so that a user can find where to write an argument;
/// `"probe-not-judged"` for one that
/// begins with [`PROBE_NOT_JUDGED_NOTE`], so that a program does not mistake a probe without a
/// record for one that fits; `"implicit-binders"` for one that begins with [`IMPLICIT_BINDERS_NOTE`]; `"variable-like-a-constructor"` for one that begins with
/// [`LIKE_A_CONSTRUCTOR_NOTE`], [`LIKE_A_DEFINITION_NOTE`] or [`AT_A_DEAR_TYPE_NOTE`], which is a warning ([`is_a_warning`]), so that a front end can label it; `"waiting-term"` for one that says what a metavariable stands for
/// ([`waiting_note_text`]); `"waited-for"` for the one that stands at what such a term waits for ([`waited_for_text`]), so that a
/// program has the place to act at as a span; `"tactic-read-by-others"` and `"tactic-chose-data"` by what follows the tactic's name, so that a host can refuse a term that a tactic chose.
pub fn note_kind(note: &str) -> Option<&'static str> {
    if note.starts_with(INTERNAL_NOTE) {
        Some("internal")
    } else if note.starts_with(LARGE_SOLUTION_NOTE) {
        Some("large-solution")
    } else if note.starts_with(SOLVED_LATE_NOTE) {
        Some("solved-late")
    } else if note.starts_with(PROBE_NOT_JUDGED_NOTE) {
        Some("probe-not-judged")
    } else if note.starts_with(IMPLICIT_BINDERS_NOTE) {
        Some("implicit-binders")
    } else if is_a_warning(note) {
        Some("variable-like-a-constructor")
    } else if after_a_name(note).starts_with(" stands in ")
        && note.contains(" part of what others read")
    {
        Some("tactic-read-by-others")
    } else if after_a_name(note).starts_with(CHOSE_DATA_NOTE) {
        Some("tactic-chose-data")
    } else {
        let more = note.ends_with(WAITING_MORE.0) || note.ends_with(WAITING_MORE.1);
        (on_a_number(note).map(|(_, kind)| kind)).or(more.then_some("waiting-term"))
    }
}

/// What follows the tactic's name in a note of the kind [`NoteKind::TacticChoseData`].
pub const CHOSE_DATA_NOTE: &str = " has chosen a term of a type that is data";

/// What follows the name in backquotes with which `note` begins; nothing if it begins otherwise.
fn after_a_name(note: &str) -> &str {
    let named = note.strip_prefix('`').and_then(|rest| rest.split_once('`'));
    named.map_or("", |(_, after)| after)
}

/// How the warning begins of a pattern's variable that is spelled like a constructor of the type that it is matched at
/// ([`like_a_constructor_note`]).
pub const LIKE_A_CONSTRUCTOR_NOTE: &str =
    "this pattern binds a variable spelled like a constructor: ";

/// The warning at a pattern's variable `name`, which is matched at a data type one of whose constructors was declared under that name. `ty`: the type
/// as it can be written at that place.
pub fn like_a_constructor_note(name: &str, ty: &str) -> String {
    let (shown, behind) = (crate::names::shown(name), behind_its_type(name, ty));
    format!(
        "{LIKE_A_CONSTRUCTOR_NOTE}`{shown}` matches every `{ty}` here, not only the constructor. To match that, write it behind its type, `{behind}`; to bind a variable, give it another name"
    )
}

/// The constructor `name` behind `ty`, which is written already.
fn behind_its_type(name: &str, ty: &str) -> String {
    let behind_a_name = crate::names::written(&format!("T.{name}")).into_owned();
    format!("{ty}{}", &behind_a_name[1..])
}

/// [`like_a_constructor_note`] where the constructor's name, `near`, is spelled nearly as the variable's. `written`: how the file can write the constructor, if it can.
pub(crate) fn near_a_constructor_note(
    name: &str,
    ty: &str,
    near: &str,
    written: Option<&str>,
) -> String {
    let to_match = match written {
        Some(written) => format!("To match `{near}`, write `{written}`"),
        None => format!("This file cannot write `{near}`"),
    };
    let name = crate::names::shown(name);
    format!(
        "{LIKE_A_CONSTRUCTOR_NOTE}`{name}` is near `{near}`, but matches every `{ty}` here. {to_match}; for a variable that is not used, write `_`"
    )
}

/// [`like_a_constructor_note`] where the variable only begins with a capital, as each constructor of `ty` does.
pub(crate) fn capital_as_a_constructor_note(name: &str, ty: &str) -> String {
    let name = crate::names::shown(name);
    format!(
        "{LIKE_A_CONSTRUCTOR_NOTE}`{name}` has a capital, as the constructors of `{ty}` have, but is none of them, and matches every `{ty}` here. To match a constructor, write its name; for a variable that is not used, write `_`"
    )
}

/// [`like_a_constructor_note`] where the file cannot write the type, so that `ty` is a mark: then it cannot write the constructor behind the type.
/// `written`: how it can write the constructor all the same, if it can. `in_a_tuple`: as for [`like_a_constructor_note_in_a_tuple`].
pub(crate) fn like_a_constructor_note_out_of_reach(
    name: &str,
    ty: &str,
    written: Option<&str>,
    in_a_tuple: bool,
) -> String {
    let shown = crate::names::shown(name);
    let to_match = match (written, in_a_tuple) {
        (Some(written), false) => {
            format!("To match that, write `{written}`; to bind a variable, give it another name")
        }
        (Some(written), true) => format!(
            "To match that, bind another name here and take it apart with `elim`, or write clauses, with the pattern `{written}`; to bind a variable, give it another name. (The pattern of a λ or a `let` matches no constructor.)"
        ),
        (None, _) => {
            "This file cannot write that constructor; to bind a variable, give it another name"
                .to_string()
        }
    };
    format!(
        "{LIKE_A_CONSTRUCTOR_NOTE}`{shown}` matches every `{ty}` here, not only the constructor. {to_match}"
    )
}

/// [`like_a_constructor_note`] for the tuple pattern, or the record's pattern, of a λ or a `let`. Such a pattern holds names, `_` and patterns of those two kinds alone, so the constructor cannot be written
/// in the variable's place. The note says what can be written instead.
pub(crate) fn like_a_constructor_note_in_a_tuple(name: &str, ty: &str) -> String {
    let (shown, behind) = (crate::names::shown(name), behind_its_type(name, ty));
    format!(
        "{LIKE_A_CONSTRUCTOR_NOTE}`{shown}` matches every `{ty}` here, not only the constructor. To match that, bind another name here and take it apart with `elim`, or write clauses, with the pattern `{behind}`; to bind a variable, give it another name. (The pattern of a λ or a `let` matches no constructor.)"
    )
}

/// The warning at a variable `[x]`, where a list may have been meant.
pub(crate) fn a_list_set_tight_note(name: &str) -> String {
    format!(
        "{LIKE_A_CONSTRUCTOR_NOTE}`{name}` is one name, and matches everything here. A list needs spaces inside its brackets, `[ a, b ]`, and is a pattern only in a clause or a case; for a variable, write `«{name}»`"
    )
}

/// How [`like_a_definition_note`] begins. It has the kind of [`LIKE_A_CONSTRUCTOR_NOTE`].
pub const LIKE_A_DEFINITION_NOTE: &str =
    "this pattern binds a variable spelled like a definition: ";

/// The warning at a variable `name` of a pattern, where a definition may have been meant.
pub(crate) fn like_a_definition_note(name: &str, why: &str) -> String {
    format!(
        "{LIKE_A_DEFINITION_NOTE}`{name}` matches everything here. {why}; for a variable, write another name, or `_`"
    )
}

/// How the warning begins at a pattern's variable whose type takes too long to compute, so that its spelling is not held against the type's constructors.
pub const AT_A_DEAR_TYPE_NOTE: &str =
    "this pattern binds a variable at a type that takes too long to compute: ";

/// That warning, at the variable `name`.
pub(crate) fn at_a_dear_type_note(name: &str) -> String {
    let (shown, behind) = (crate::names::shown(name), behind_its_type(name, "T"));
    format!(
        "{AT_A_DEAR_TYPE_NOTE}`{shown}` matches everything here, and antt cannot tell whether that type has a constructor of this name. To match a constructor, write it behind its type, `{behind}`; for a variable that is not used, write `_`. Else give it a type that shows its head (the computed type, or a record around it), or bind it by a λ; where clauses or cases match, another name does not help"
    )
}

/// [`NoteKind::is_a_warning`] read off a note's words, for whoever has the words alone.
pub fn is_a_warning(note: &str) -> bool {
    [
        LIKE_A_CONSTRUCTOR_NOTE,
        LIKE_A_DEFINITION_NOTE,
        AT_A_DEAR_TYPE_NOTE,
    ]
    .iter()
    .any(|it| note.starts_with(it))
}

/// How the note ends that counts the terms that wait beyond those that have a note each: for one,
/// and for more ([`waiting_more_text`]).
pub const WAITING_MORE: (&str, &str) = (
    "more metavariable that is shown for this declaration stands for a term that waits, or waited, in the same way: the one written here.",
    "more metavariables that are shown for this declaration stand for terms that wait, or waited, in the same way. The first of them is written here.",
);

/// The note that counts `k` terms that wait beyond those that have a note each.
pub fn waiting_more_text(k: usize) -> String {
    let end = if k == 1 {
        WAITING_MORE.0
    } else {
        WAITING_MORE.1
    };
    format!("{k} {end}")
}

/// The note that says what `?n` stands for: a term that waits for its type, or did (spec §5.3 "A
/// term waits for its type", §7.2). ITS FIRST WORDS ARE FIXED, `?<n> stands for `: a program may
/// rely on them, and [`waiting_note`] does. It stands at the term's own span.
pub fn waiting_note_text(n: u32, what: &str, said: &str) -> String {
    format!("?{n} stands for {what}, {said}")
}

/// The second note on `?n`, a term that waits. IT STANDS AT WHAT THE TERM WAITS FOR, which `what` names from there: `this hole`.
/// So the place where the user can act is a span: whoever shows the report finds the line and the column, and a program
/// that made the text from a file of its user's can carry the place back to that file. ITS FIRST WORDS
/// ARE FIXED, `?<n> waits for `: a program may rely on them, and [`waiting_note`] does (spec §7.2).
pub fn waited_for_text(n: u32, what: &str) -> String {
    format!("?{n} waits for {what}.")
}

/// What the elaborator has to say of `?n`, the metavariable that stands for a term that waits for its type or did, as it hands it to
/// the session. The session keeps it if the declaration's report shows `?n`, and makes its notes then ([`Waits::noted`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waits {
    /// the metavariable's number, as it is printed: `?2`
    pub n: u32,
    /// the term's own span, where the note stands
    pub at: Span,
    /// the note's words ([`waiting_note_text`]): all of them, or, where the sentence speaks of a place, those before the place
    pub said: String,
    /// the place that the sentence speaks of, if it speaks of one
    pub place: Option<WaitedFor>,
}

/// The place in the text that a term waits for, and how the sentence goes on after it ([`Waits::place`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitedFor {
    pub site: Span,
    /// it stands in the header of a `mod _` round the declaration, and not in the declaration itself
    pub in_the_header: bool,
    /// how the note that will stand at `site` names what is there: `this hole`
    pub what: String,
    /// the words of the note at the term that follow the place
    pub then: String,
}

impl Waits {
    /// The note at the term and, if its sentence speaks of a place, the second note, which stands at that place
    /// ([`waited_for_text`]). Of that place the first note says that another note marks it. A place in the header of a `mod _` round the
    /// declaration gets no note: the first note says `in the header of a \`mod _\` round this declaration`.
    ///
    /// No line and no column is put into words. A note goes into the declaration's record (`crate::incr::reuse`), where its span is
    /// kept relative to the group and moves with it, and its words stay as they are. And a count of lines is a count in the text
    /// that antt was handed, which need not be the text that the reader has. No note before the declaration, because a record
    /// holds no place outside its group.
    pub fn noted(&self) -> (Note, Option<Note>) {
        let Waits { n, at, said, place } = self;
        let (first, second) = match place {
            Some(WaitedFor {
                site,
                in_the_header: false,
                what,
                then,
            }) => (
                format!("{said}(another note on ?{n} marks the place){then}"),
                Some(Note::new(
                    *site,
                    NoteKind::WaitedFor,
                    waited_for_text(*n, what),
                )),
            ),
            Some(WaitedFor { then, .. }) => (
                format!("{said}in the header of a `mod _` round this declaration{then}"),
                None,
            ),
            None => (said.clone(), None),
        };
        (Note::new(*at, NoteKind::WaitingTerm, first), second)
    }

    /// [`Waits::noted`], each as its place and its words.
    pub fn notes(&self) -> ((Span, String), Option<(Span, String)>) {
        let (first, second) = self.noted();
        (first.spelled(), second.as_ref().map(Note::spelled))
    }
}

/// The `n` of a note made by [`waiting_note_text`] or by [`waited_for_text`]; `None` of any other note.
pub fn waiting_note(note: &str) -> Option<u32> {
    Some(on_a_number(note)?.0)
}

/// Of a note made by [`waiting_note_text`] or by [`waited_for_text`]: its `n` and its kind ([`note_kind`]).
fn on_a_number(note: &str) -> Option<(u32, &'static str)> {
    let rest = note.strip_prefix('?')?;
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let (n, rest) = rest.split_at(digits);
    let kind = if rest.starts_with(" stands for ") {
        "waiting-term"
    } else if rest.starts_with(" waits for ") {
        "waited-for"
    } else {
        return None;
    };
    Some((n.parse().ok()?, kind))
}

/// The numbers of the metavariables that `text` shows, `?3`, put into `shown`. `text` is what antt
/// printed, or the `Debug` form of a structure of such strings. A `?` counts only at the start,
/// or after a space, a tab, a line break or one of `( { , \` ⟨ [ "`. That is a LIST, and not "after no character of a
/// name": in antt a name may hold `?` (`x?2`), and a backtick, `⟨`, `[` and `/` are characters of
/// names too, while antt's own text puts a metavariable straight after the first three. So
/// `x?2` and a goal's id `f/?2` are not taken for one. A level metavariable is `?ℓ0`: no digit
/// follows its `?`.
pub fn metavariables_shown(text: &str, shown: &mut crate::hash::Set<u32>) {
    let mut before = None;
    let mut chars = text.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        let opens = matches!(
            before,
            None | Some(' ' | '\n' | '\t' | '(' | '{' | ',' | '`' | '⟨' | '[' | '"')
        );
        before = Some(c);
        if c != '?' || !opens {
            continue;
        }
        let from = i + 1;
        let mut to = from;
        while let Some(&(j, d)) = chars.peek() {
            if !d.is_ascii_digit() {
                break;
            }
            to = j + 1;
            before = Some(d);
            chars.next();
        }
        // (`?1z` is a hole's name, and no number. Again by a list, here of what goes on with a name: a letter, a digit, `_`, `-`, a prime. Not "any character of a name": `⟩`, `]`, a
        // backtick and a backslash are such too, and antt's own text, or `Debug`, writes them straight after a metavariable.)
        let goes_on = (chars.peek())
            .is_some_and(|&(_, c)| c.is_alphanumeric() || matches!(c, '_' | '-' | '\'' | '′'));
        if !goes_on && let Ok(n) = text[from..to].parse() {
            shown.insert(n);
        }
    }
}

/// [`metavariables_shown`] of every string in a structure, through the structure's `Debug` form,
/// which goes into each field, one that is added later too. `Debug` writes a line break inside a
/// string as `\n` and a tab as `\t`: they are read as the spaces that they are, or a `?N` that
/// begins a line of a message would stand after an `n`.
pub fn metavariables_shown_within(what: &impl std::fmt::Debug, shown: &mut crate::hash::Set<u32>) {
    let debug = format!("{what:?}").replace("\\n", " ").replace("\\t", " ");
    metavariables_shown(&debug, shown)
}

/// An error's `message` and its two sides written into its object `o`, each cut as `antt check`
/// cuts a message ([`abridged`], [`sides_json`]), because a quoted term can be megabytes long;
/// sets `"abridged": true` on `o` when anything was cut and leaves the key out otherwise.
pub fn message_json(o: &mut Value, message: &str, expected: Option<&str>, actual: Option<&str>) {
    let shown = abridged(message);
    // (compared as strings: the end marker can be exactly as long as what it replaces)
    let mut cut = shown != message;
    o["message"] = json!(shown);
    cut |= sides_json(o, expected, actual);
    if cut {
        o["abridged"] = json!(true);
    }
}

/// The two parts of an error that advises, written into its object `o` beside the `message` that holds
/// both: what it found as `finding` and what to write instead as `advice`, each cut as the message is
/// ([`message_json`]). Both keys are left out where the error advises nothing.
pub fn advice_json(o: &mut Value, finding: &str, advice: Option<&str>) {
    let Some(advice) = advice else { return };
    for (key, part) in [("finding", finding), ("advice", advice)] {
        let shown = abridged(part);
        if shown != part {
            o["abridged"] = json!(true);
        }
        o[key] = json!(shown);
    }
}

/// The most bytes of one term under an error's `terms` ([`terms_json`]). It is far above [`SPAN_CAP`]: the sentence is for a reader, and this is
/// for a program that pastes the term, to which a term cut in its middle is worth nothing.
pub const TERM_CAP: usize = 16 * 1024;

/// The most bytes of all the terms under one error's `terms`.
pub const TERMS_CAP: usize = 64 * 1024;

/// The terms that an error's message holds as terms ([`crate::message::Part::Term`], [`crate::message::Part::Clipped`]), written into its object `o` as `terms` (s7 §7.2): each as
/// the uncut `message` spells it, or whole where the message shows only its beginning (as far as it was printed), in the order in which it stands there, with the part of the message that holds it.
/// After them [`matter_json`] lists the terms that the message's data hold and none of its words shows. That is not all that the sentence quotes: names, patterns, text to write and pieces of prints are strings, and are not listed (s7 §7.2 has the counts). A note has no
/// such key. The key is left out where there is nothing to list.
/// A term past [`TERM_CAP`], one that would take the list past [`TERMS_CAP`], and one that the printer itself cut have `"cut": true`. Of the
/// first two kinds only the beginning is given, which is nothing once the list is full. A cofibration that is no bare variable has `"sort": "formula"`,
/// an end of the interval `"sort": "point"`, and a line, `(i. A)`, `"sort": "line"`.
///
/// Beside them, as `imports`, the lines that the message advises to add ([`crate::message::Part::Import`]), in their order: the module's whole path
/// (or, of a path in a front end's text that no line brings, that path), the names that the line brings in, `as` where it brings the module in under another name, and `line`, the line as antt writes it, which alone has the arguments of an applied module, or `…` for them. Left out where there is none.
///
/// And as `import_refused`, of the refusal of an import ([`crate::message::Part::ImportRefused`]): which kind of reason it has, and the paths and names of that kind.
/// Likewise as `not_had`, of a module that bars a path of the text ([`crate::message::Part::NotHad`]).
pub fn terms_json(o: &mut Value, message: &crate::message::Message) {
    let terms = terms_within(message, TERM_CAP, TERMS_CAP);
    if !terms.is_empty() {
        o["terms"] = terms.into();
    }
    let imports: Vec<Value> = (message.found().iter())
        .chain(message.advice().into_iter().flatten())
        .filter_map(|part| match part {
            crate::message::Part::Import(import) => Some(import),
            _ => None,
        })
        .map(|import| import_json(import))
        .collect();
    if !imports.is_empty() {
        o["imports"] = imports.into();
    }
    let refused = message.found().iter().find_map(|part| match part {
        crate::message::Part::ImportRefused(refused) => Some(refused),
        _ => None,
    });
    if let Some(refused) = refused {
        o["import_refused"] = import_refused_json(refused);
    }
    let not_had = (message.found().iter())
        .chain(message.advice().into_iter().flatten())
        .find_map(|part| match part {
            crate::message::Part::NotHad(not_had) => Some(not_had),
            _ => None,
        });
    if let Some(not_had) = not_had {
        o["not_had"] = not_had_json(not_had);
    }
}

/// A module that bars a path of the text: its whole name, and the reason as [`reason_json`] has it.
fn not_had_json(not_had: &crate::message::NotHad) -> Value {
    let mut reason = reason_json(&not_had.why);
    reason["module"] = json!(not_had.module);
    reason
}

/// The most bytes of text, with some for each value, under one error's `matter` ([`matter_json`]). An ordinary one has one to three thousand.
pub const MATTER_CAP: usize = 16 * 1024;

/// What an error's message was made of ([`crate::message::Message::matter`]), written into its object `o` as `matter` (s7 §7.2), after [`terms_json`] has written
/// `terms`. The key is left out where the message has no matter, above all where the place that made it is not converted yet ([`crate::message::Message::matter`] has the other cases). It has `code`, the variant's name for tools, which is never renamed, and each field of the
/// variant by its name. What a tactic's code found ([`crate::matter::ByATactic`]) has beside `code`: `class`, what sort of failure it is; `tactic`, whose call it was, a name, or
/// `null` where no run said so ([`crate::matter::ByATactic::tactic`]); and `found`, an object with the variant's fields, so that an author's field may be called `class` or `tactic`. A field is written so:
/// - a term is `{"term": k}`, the `k`th of the error's `terms`, counted from 0, so that the caps on a term's length hold in one place; a term that the data hold and no word of the message shows is listed after the message's own, with `"in": "matter"`; `k` is `null` only of a term that holds what antt did not reach, which is never listed;
///   one that antt did not write out is `{"not_written": why}`;
/// - a name is `{"spelled", "whole", "module", "out_of_reach"}`, the last three only where they are known or true;
/// - the author's text is a string, or `null` for what a host built; a piece of declared syntax is a string, and so are a part of an operator's name, the token at which a stretch of antt text in a plug-in's syntax is to end, a sentence that a tactic gave in words alone and a file's path; an imported
///   syntax is `{"word", "open", "close", "export", "module"}`, whose `word` may be `null`; a level and a metavariable's name are strings; a number and a flag are themselves, but a signed number is a string of decimal digits; a place is a `Span`
///   object, by `span`; a limit is its name; an advised import, a refused one and a module that bars a path are as under `imports`, `import_refused` and `not_had`;
/// - a clause is an object with its own fields and, if its type is an enum, `form`, which of its forms it is: the variant's name, hyphened; a list is a list; what is absent is `null`;
/// - a clause that is not converted yet is `{"not_yet_data": tag}`, with nothing of its words, which would invite the parsing that this key is there to end;
/// - a message that the matter holds is `{"kind", "matter"}`: the kind that its error was of, and its own matter, in this same form, or `null` where it has none; its terms are among the error's `terms`, since its words
///   stand in the error's message.
///
/// One error's `matter` has a budget, [`MATTER_CAP`], as its `terms` have: a declaration can make a value as large as itself (every constructor of a type; every function of a
/// `mutual` block, once for each that is shown). Only a list gives way to it: it ends where the room does, and an entry that is begun is finished. Beside that, a piece of the author's text,
/// of declared syntax or of an imported one is cut at 4 KiB, and a name of more than 1 KiB is `null`: a name is one unit, and its beginning would be another name. Where any of the three has happened, `"cut": true` stands beside
/// the fields.
///
/// `since` stands beside them where later code has changed the words in a way that is not data: `"says-more"`, or `"says-other"`, where the words go before the matter
/// ([`crate::message::Since`]). `added` lists what was added as data, in order.
pub fn matter_json(o: &mut Value, message: &crate::message::Message, span: &dyn Fn(Span) -> Value) {
    use crate::matter::{Data, Datum, Shaped, ShownTerm};
    /// How deep the walk goes: below that a field is `"…"`. (The declared types stand some eight deep in one another. Nothing holds them to that: a type can hold itself through a
    /// `Vec` or a `Box`. So the walk has fuel, and its depth is bounded whatever is declared.)
    const DEEPEST: u32 = 16;
    struct Walk<'a> {
        /// the terms that `terms` lists, in its order
        listed: Vec<&'a antt_text::show::Term>,
        /// the terms that the data hold and no word of the message shows, in the order in which the walk meets them: they are listed after those
        beside: std::cell::RefCell<Vec<antt_text::show::Term>>,
        span: &'a dyn Fn(Span) -> Value,
        /// what is left of [`MATTER_CAP`]
        room: std::cell::Cell<usize>,
        /// something was left out for want of room
        cut: std::cell::Cell<bool>,
    }
    impl Walk<'_> {
        /// Where `term` stands in `terms`: among the message's own, or after them. (Known again as the term that it is, and not by its text.) `None`: it holds what antt did not reach, and
        /// such a term is not listed ([`listed_as_a_term`]).
        fn place_of(&self, term: &antt_text::show::Term) -> Option<usize> {
            if let Some(k) = self.listed.iter().position(|listed| **listed == *term) {
                return Some(k);
            }
            if crate::message::antt_syntax::holds_what_was_not_reached(term) {
                return None;
            }
            // (no word shows this term, so the message's `use` lines may not cover it: it keeps its whole paths)
            let term = if term.supposes_a_line() {
                term.plain()
            } else {
                term
            };
            let mut beside = self.beside.borrow_mut();
            let k = beside
                .iter()
                .position(|one| one == term)
                .unwrap_or_else(|| {
                    beside.push(term.clone());
                    beside.len() - 1
                });
            Some(self.listed.len() + k)
        }

        /// Takes `bytes` off the room, as far as it goes.
        fn spend(&self, bytes: usize) {
            self.room.set(self.room.get().saturating_sub(bytes));
        }

        /// What is one unit, a name, a level: whole, or `null` if it is longer than [`UNIT_CAP`]. It is never cut: the beginning of a name is another name.
        fn unit(&self, text: &str) -> Value {
            if text.len() > UNIT_CAP {
                self.cut.set(true);
                return Value::Null;
            }
            self.spend(text.len());
            json!(text)
        }

        /// The author's own text, or a piece of declared syntax; or its beginning, as far as [`TEXT_CAP`].
        fn text(&self, text: &str) -> Value {
            let mut keep = text.len().min(TEXT_CAP);
            while !text.is_char_boundary(keep) {
                keep -= 1;
            }
            if keep < text.len() {
                self.cut.set(true);
            }
            self.spend(keep);
            json!(text[..keep])
        }

        /// `items`, as far as there is room: a list ends where the room does. What is begun is finished, so an entry is never half there.
        fn list<'d>(&self, items: impl IntoIterator<Item = &'d dyn Datum>, left: u32) -> Value {
            let mut list = Vec::new();
            for item in items {
                if self.room.get() == 0 {
                    self.cut.set(true);
                    break;
                }
                list.push(of(self, item, left));
            }
            list.into()
        }
    }
    /// The most bytes of a name, a level or a metavariable's name.
    const UNIT_CAP: usize = 1024;
    /// The most bytes of one piece of the author's text.
    const TEXT_CAP: usize = 4 * 1024;
    /// What a value costs beside its text: its key, its brackets.
    const EACH: usize = 16;
    /// `DoNotUnfold` as `do-not-unfold`. (`tools/codes-page/codes.py` has a twin of it, by which the catalog names a form: change the two together.)
    fn hyphened(name: &str) -> String {
        let mut out = String::new();
        for c in name.chars() {
            if c.is_ascii_uppercase() && !out.is_empty() {
                out.push('-');
            }
            out.push(c.to_ascii_lowercase());
        }
        out
    }
    fn of(walk: &Walk<'_>, datum: &dyn Datum, left: u32) -> Value {
        let Some(left) = left.checked_sub(1) else {
            return json!("…");
        };
        walk.spend(EACH);
        match datum.data() {
            Data::Name(item) => {
                let mut name = json!({"spelled": walk.unit(item.spelled())});
                if let Some(whole) = item.whole() {
                    name["whole"] = walk.unit(whole);
                }
                if let Some(module) = item.module() {
                    name["module"] = walk.unit(module);
                }
                if item.is_out_of_reach() {
                    name["out_of_reach"] = json!(true);
                }
                if item.is_instance() {
                    name["instance"] = json!(true);
                }
                name
            }
            Data::NamePart(part) => walk.text(part.text()),
            Data::Quoted(text) => text.text().map_or(Value::Null, |text| walk.text(text)),
            Data::Term(ShownTerm::Term(term) | ShownTerm::Clipped(term, _)) => {
                json!({"term": walk.place_of(term)})
            }
            Data::Term(ShownTerm::NotWritten(why)) => json!({"not_written": why.name()}),
            Data::Number(n) => json!(n),
            // (as text: it may have up to 39 digits, and a field that is now a number and now a string would be worse than either)
            Data::Signed(n) => json!(n.to_string()),
            Data::Flag(flag) => json!(flag),
            // (each an object of several values, with a file's or a module's name)
            Data::Span(at) => {
                walk.spend(8 * EACH);
                (walk.span)(at)
            }
            Data::Place(place) => {
                walk.spend(8 * EACH);
                (walk.span)(place.at())
            }
            Data::Import(line) => {
                walk.spend(16 * EACH);
                import_json(line)
            }
            Data::ImportRefused(why) => {
                walk.spend(16 * EACH);
                import_refused_json(why)
            }
            Data::NotHad(bars) => {
                walk.spend(16 * EACH);
                not_had_json(bars)
            }
            Data::Level(level) => walk.unit(level.as_str()),
            Data::Meta(name) => walk.unit(name.as_str()),
            Data::Limit(limit) => json!(limit.name()),
            Data::KernelsKind(kind) => json!(format!("{kind:?}")),
            Data::LimitMet(met) => {
                walk.spend(8 * EACH);
                limit_met_json(met)
            }
            Data::Declared(syntax) => walk.text(syntax.text()),
            Data::Path(file) => walk.text(file.text()),
            Data::EndingToken(token) => walk.text(token.text()),
            Data::Syntax(syntax) => {
                walk.spend(8 * EACH);
                json!({
                    "word": syntax.word().map(|word| walk.text(word)),
                    "open": walk.text(syntax.open()),
                    "close": walk.text(syntax.close()),
                    "export": walk.text(syntax.export()),
                    "module": walk.text(syntax.module()),
                })
            }
            Data::WordsOfATactic(said) => walk.text(said.text()),
            Data::Absent => Value::Null,
            Data::NotYet(clause) => {
                json!({"not_yet_data": hyphened(&format!("{:?}", clause.what()))})
            }
            // (nothing of its words, which stand in the error's own message: the kind that its error was of, and its matter: `null` where the place that made it is not converted, or
            // where it is held with its words alone)
            Data::Held(held) => {
                let message = held.message();
                let matter = (message.matter()).map(|matter| whole(walk, message, matter, left));
                json!({"kind": held.kind().name(), "matter": matter.map(Value::Object)})
            }
            Data::Many(items) => walk.list(items, left),
            Data::Shaped(shaped) => {
                let mut head = serde_json::Map::new();
                if shaped.has_forms() {
                    head.insert("form".into(), hyphened(shaped.variant()).into());
                }
                shape(walk, shaped, head, left)
            }
        }
    }
    fn shape(
        walk: &Walk<'_>,
        shaped: &dyn Shaped,
        mut into: serde_json::Map<String, Value>,
        left: u32,
    ) -> Value {
        shaped.fields(&mut |name, datum| {
            into.insert(name.into(), of(walk, datum, left));
        });
        into.into()
    }
    /// `matter`, which is `message`'s, with what was added and how the words stand to it: the error's own, or that of a message which it holds.
    fn whole(
        walk: &Walk<'_>,
        message: &crate::message::Message,
        matter: &crate::matter::Matter,
        left: u32,
    ) -> serde_json::Map<String, Value> {
        let mut head = serde_json::Map::new();
        head.insert("code".into(), matter.code().into());
        // (first, while there is room: an entry can take back what a field holds, so it must not be what a long field crowds out)
        if !message.added().is_empty() {
            let added = (message.added().iter()).map(|one| one as &dyn Datum);
            head.insert("added".into(), walk.list(added, left));
        }
        match matter.by_a_tactic() {
            // (a tactic's finding, whose author antt may not know: its fields stand under a key of their own, so that one may be called `class` or `tactic`)
            Some(by) => {
                head.insert("class".into(), by.class().name().into());
                let tactic = by
                    .tactic()
                    .map_or(Value::Null, |tactic| of(walk, tactic, left));
                head.insert("tactic".into(), tactic);
                head.insert(
                    "found".into(),
                    shape(walk, by.finding(), serde_json::Map::new(), left),
                );
            }
            None => matter.fields(&mut |name, datum| {
                head.insert(name.into(), of(walk, datum, left));
            }),
        }
        match message.since() {
            crate::message::Since::Whole => {}
            crate::message::Since::SaysMore => {
                head.insert("since".into(), "says-more".into());
            }
            crate::message::Since::SaysOther => {
                head.insert("since".into(), "says-other".into());
            }
        }
        head
    }
    let Some(matter) = message.matter() else {
        return;
    };
    let listed = ([Some(message.found()), message.advice()].into_iter())
        .flatten()
        .flatten()
        .filter_map(listed_as_a_term)
        .collect();
    let walk = Walk {
        listed,
        beside: Default::default(),
        span,
        room: std::cell::Cell::new(MATTER_CAP),
        cut: std::cell::Cell::new(false),
    };
    let mut head = whole(&walk, message, matter, DEEPEST);
    if walk.cut.get() {
        head.insert("cut".into(), true.into());
    }
    o["matter"] = keys_sorted(head.into());
    // (what the data hold and the words do not show goes after the message's own terms, into what they have left of the list's room)
    let beside = walk.beside.take();
    if !beside.is_empty() {
        let mut terms = match o["terms"].take() {
            Value::Array(terms) => terms,
            _ => Vec::new(),
        };
        let given: usize = (terms.iter())
            .filter_map(|entry| entry["text"].as_str())
            .map(str::len)
            .sum();
        let mut room = TERMS_CAP.saturating_sub(given);
        terms.extend(
            beside
                .iter()
                .map(|term| term_entry(term, "matter", TERM_CAP, &mut room)),
        );
        o["terms"] = terms.into();
    }
}

/// `v` with each object's keys sorted, so that the text is the same in every build. serde_json does this itself unless it is built with `preserve_order`, as a workspace around this one may build it.
pub fn keys_sorted(mut v: Value) -> Value {
    v.sort_all_objects();
    v
}

/// A line that a message advises to add, as the report's JSON (s7 §7.2).
fn import_json(import: &crate::message::Import) -> Value {
    let mut entry = json!({
        "module": import.module,
        "names": import.names,
        "line": crate::names::use_line(import),
    });
    if let Some(name) = &import.renamed {
        entry["as"] = json!(name);
    }
    if let Some(name) = &import.module_as {
        entry["module_as"] = json!(name);
    }
    if let Some(name) = &import.name_as {
        entry["name_as"] = json!(name);
    }
    for (mark, set) in [("pub", import.public), ("unfoldable", import.unfoldable)] {
        if set {
            entry[mark] = json!(true);
        }
    }
    entry
}

/// A limit that a task met as the report's JSON (s7 §7.2). `limit`: which, by [`crate::elab::error::Limit::name`]. `stood_at`: what it stood at, in its own unit; `null` for the machine's
/// memory, which has no limit of antt's. `steps`: the steps that the task had taken. `bytes`: the most bytes of rows that the task's store held; for the machine's memory, the size of the table whose
/// growth was refused; `null` for the term arena and a list's ids, which are raised outside the store. For the term arena also `arena`, how it ran out, and of a full table `table`, which, and
/// `entries`, how many were reserved for it.
fn limit_met_json(met: crate::elab::error::LimitMet) -> Value {
    use antt_terms::store::Resource;
    use antt_terms::syntax::{ArenaFull, ArenaTable};
    let figures = met.figures();
    let mut o = json!({
        "limit": met.limit().name(),
        "stood_at": match figures.resource {
            Resource::Memory => None,
            _ => Some(figures.limit),
        },
        "steps": figures.steps,
        "bytes": match figures.resource {
            Resource::TermArena(_) | Resource::Ids => None,
            _ => Some(figures.bytes),
        },
    });
    if let Resource::TermArena(how) = figures.resource {
        o["arena"] = json!(match how {
            ArenaFull::Table { .. } => "table-full",
            ArenaFull::Commit => "not-committed",
            ArenaFull::IdSpace => "ids-spent",
            ArenaFull::ScratchIds => "scratch-ids-spent",
        });
        if let ArenaFull::Table { table, entries } = how {
            o["table"] = json!(match table {
                ArenaTable::Nodes => "nodes",
                ArenaTable::Levels => "levels",
                ArenaTable::LevelAtoms => "level-atoms",
                ArenaTable::Literals => "literals",
                ArenaTable::LiteralBytes => "literal-bytes",
                ArenaTable::Names => "names",
                ArenaTable::NameBytes => "name-bytes",
                ArenaTable::Fields => "fields",
                ArenaTable::LevelArgs => "level-args",
                ArenaTable::Args => "args",
            });
            o["entries"] = json!(entries);
        }
    }
    o
}

/// The refusal of an import as the report's JSON (s7 §7.2).
fn import_refused_json(refused: &crate::message::ImportRefused) -> Value {
    let mut o = reason_json(&refused.why);
    o["written"] = json!(refused.written);
    if let Some(from) = &refused.from {
        o["from"] = json!(from);
    }
    o
}

/// Why a module cannot be had, as the report's JSON (s7 §7.2): `why` names the kind of reason, and the other keys are that kind's.
fn reason_json(why: &crate::message::WhyNot) -> Value {
    use crate::message::{StoppedBy, WhyNot};
    let mut o = json!({"why": why.name()});
    if let Some(module) = why.module() {
        o["module"] = json!(module);
    }
    match why {
        WhyNot::Private {
            parent,
            child,
            children_given,
            ..
        }
        | WhyNot::NoSuchChild {
            parent,
            child,
            children_given,
        } => {
            o["parent"] = json!(parent);
            o["child"] = json!(child);
            o["children_given"] = json!(children_given);
        }
        WhyNot::NoSuchBeginning {
            first,
            library,
            children_given,
            behind_package,
        } => {
            o["first"] = json!(first);
            o["library"] = json!(library);
            o["children_given"] = json!(children_given);
            o["behind_package"] = json!(behind_package);
        }
        WhyNot::AtTheTop {
            first,
            library,
            came,
            behind_package,
        } => {
            o["first"] = json!(first);
            o["library"] = json!(library);
            o["behind_package"] = json!(behind_package);
            o["came"] = json!(match came {
                crate::message::PathCame::Plain => "plain",
                crate::message::PathCame::BehindPackage => "behind-package",
                crate::message::PathCame::AsData => "as-data",
            });
        }
        WhyNot::NoChildToGiveSyntax { parent, child }
        | WhyNot::NotPassedOn { parent, child, .. } => {
            o["parent"] = json!(parent);
            o["child"] = json!(child);
        }
        WhyNot::NeitherChildNorName {
            parent,
            child,
            of_the_child,
            of_the_parent,
        } => {
            o["parent"] = json!(parent);
            o["child"] = json!(child);
            if let Some(words) = of_the_child {
                o["of_the_child"] = json!(words);
            }
            o["of_the_parent"] = json!(of_the_parent);
        }
        WhyNot::NoPlugin { root } => o["root"] = json!(root),
        WhyNot::NoSuchName { name, .. } => o["name"] = json!(name),
        WhyNot::Stopped { by, bottom, .. } => {
            o["by"] = json!(match by {
                StoppedBy::Errors => "errors",
                StoppedBy::ALimit => "limit",
                StoppedBy::ABug => "bug",
            });
            o["bottom"] = json!({"module": bottom.module(), "kind": bottom.error().kind.name()});
        }
        // (what these say is in words alone, which are given apart from the sentence around them)
        WhyNot::NotUsable { why: words } | WhyNot::InWords { words, .. } => {
            o["words"] = json!(words);
        }
        WhyNot::AtALimit { limit, words, .. } => {
            o["limit"] = json!(limit.name());
            o["words"] = json!(words);
        }
        WhyNot::Cycle { words, on, .. } => {
            o["words"] = json!(words);
            o["on"] = json!(on);
        }
    }
    o
}

/// Adds `beneath` to each entry of `o`'s `terms`, which [`terms_json`] has written for `message`, that is printed beneath binders which the error's place
/// does not bind: `"beneath": "(n : ℕ) (b : Box n)"`, those binders as one writes them after a `λ`. So `λ (n : ℕ) (b : Box n). TERM` can be
/// pasted at the place where `TERM` cannot. Those are the two halves of
/// [`crate::elab::error::Related::RefusedAt`], which are known again as terms and not by their text: the list spells a term as the sentence does, and a
/// part made into a string is its plain print, which can differ. And every entry, a formula too, of a message that has
/// [`crate::elab::error::Related::Beneath`]: those binders come first. That goes for the entries that [`matter_json`] has added as well, so this is called after it.
pub fn beneath_json(
    o: &mut Value,
    message: &crate::message::Message,
    related: &[crate::elab::error::Related],
) {
    // (in the order of [`terms_within`])
    let listed = ([Some(message.found()), message.advice()]
        .into_iter()
        .flatten()
        .flatten())
    .filter(|part| listed_as_a_term(part).is_some())
    // (after them stand the terms that the data alone hold, which [`matter_json`] lists: no part of the message)
    .map(Some)
    .chain(std::iter::repeat(None));
    // (`get_mut`, not `o["terms"]`: to index a key that is not there, for writing, puts it there, as `null`. The key is left out where nothing is listed)
    let Some(entries) = o.get_mut("terms").and_then(Value::as_array_mut) else {
        return;
    };
    for (entry, part) in entries.iter_mut().zip(listed) {
        for place in related {
            if let crate::elab::error::Related::RefusedAt {
                sides: Some(sides),
                beneath,
                ..
            } = place
                && !beneath.is_empty()
                && let Some(part) = part.and_then(|part| part.quoted_whole())
                && sides.iter().any(|(_, half)| *half == part)
            {
                entry["beneath"] = json!(beneath);
            }
        }
        for place in related {
            if let crate::elab::error::Related::Beneath { binders } = place {
                entry["beneath"] = match entry["beneath"].as_str() {
                    Some(inner) => json!(format!("{binders} {inner}")),
                    None => json!(binders),
                };
            }
        }
    }
}

/// The term that `part` holds, if [`terms_json`] lists it. A copy that holds a part which a read-back did not reach (`elab::read_back_as_far_as_it_goes`) is for the message's
/// words alone.
fn listed_as_a_term(part: &crate::message::Part) -> Option<&antt_text::show::Term> {
    use crate::message::Part;
    let (Part::Term(term) | Part::Clipped(term, _)) = part else {
        return None;
    };
    (!crate::message::antt_syntax::holds_what_was_not_reached(term)).then_some(&**term)
}

/// [`terms_json`]'s list, with at most `each` bytes of a term and `room` bytes of them all.
pub(crate) fn terms_within(
    message: &crate::message::Message,
    each: usize,
    mut room: usize,
) -> Vec<Value> {
    let parts = [
        ("finding", Some(message.found())),
        ("advice", message.advice()),
    ];
    let mut terms = Vec::new();
    for (within, parts) in parts {
        for part in parts.into_iter().flatten() {
            let Some(term) = listed_as_a_term(part) else {
                continue;
            };
            terms.push(term_entry(term, within, each, &mut room));
        }
    }
    terms
}

/// One entry of [`terms_json`]'s list: `term`, which stands in the part `within` of the message, or in its `"matter"` alone, with at most `each` bytes of it and at most `room`, off which what is given is taken.
fn term_entry(term: &antt_text::show::Term, within: &str, each: usize, room: &mut usize) -> Value {
    let text = crate::message::antt_syntax::term(term);
    let mut keep = text.len().min(each).min(*room);
    while !text.is_char_boundary(keep) {
        keep -= 1;
    }
    *room -= keep;
    let mut entry = json!({"text": text[..keep], "in": within});
    if keep < text.len() || text.contains(antt_text::print::CUT_MARKER) {
        entry["cut"] = json!(true);
    }
    // (A formula cannot stand where a term stands, `{! i = 0 !}` does not parse, so whoever pastes the entry is told. It is read off the term's root: a
    // cofibration that is a bare variable has no such key.)
    use antt_text::show::Node;
    if matches!(
        term.node(term.root()),
        Node::CofTop
            | Node::CofBot
            | Node::CofSym(..)
            | Node::CofEq(..)
            | Node::CofAnd(..)
            | Node::CofOr(..)
    ) {
        entry["sort"] = json!("formula");
    }
    // (An end of the interval, as in "this tube starts with `a` (at `0`)", pasted as a term would be read as a numeral. A dimension that is a variable has no such key.)
    if matches!(term.node(term.root()), Node::I0 | Node::I1) {
        entry["sort"] = json!("point");
    }
    // (A line, `(i. A)`, stands only as an argument of `coe` and its kin: `{! (i. A) !}` does not parse.)
    if matches!(term.node(term.root()), Node::Bind(..)) {
        entry["sort"] = json!("line");
    }
    entry
}

/// Another hole of the text that a goal's texts show, as `?N` ([`Goal::shows`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownHole {
    /// the hole's number, under which it is shown: `?2`. Its own goal's id ends in it
    pub number: u32,
    /// the hole's name, if it was written with one, without the `?`
    pub name: Option<String>,
    /// where the hole stands
    pub at: Span,
}

/// A chain of projections from a variable, with the labels that a text shows: `c.a.f` ([`Goal::projections`]). The names are as antt keeps them, with no escapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Projection {
    pub variable: String,
    pub labels: Vec<String>,
}

/// A goal: what a hole `?` / `?name` / `{! e !}` left (§7.2 `Goal`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Goal {
    /// `<declaration>/?<k>`. `k` is the hole's number: its rank by its place among the holes of the text of its top-level group, under which a term shows it too.
    /// A hole that is reported once for each branch of a disjunction has `f/?2.0`, `f/?2.1`. Set when the group's admission ends, empty until then
    pub id: String,
    pub name: Option<String>,
    pub span: Span,
    pub context: Vec<Entry>,
    /// the names that `open` lines brought and that can be written at the hole, in the lines' order: `a ≔ c.a : T`
    pub opened: Vec<Entry>,
    /// how many more there are
    pub opened_left_out: u32,
    /// the variables that the declaration's own text binds at a declared record, the innermost first, with their fields; an instance has none listed
    pub records: Vec<RecordInScope>,
    /// the definitions that the text unfolds where the hole stands, by an `unfolding` line or an `unfold … in`, spelled as the text has them. Not one that
    /// unfolds there anyway because another of them does
    pub unfolding: Vec<String>,
    /// the cofibration assumed where the hole stands, if any (inside a system's face, under a
    /// `[φ] →` hypothesis, in a branch of an enclosing split)
    pub cofibration: Option<String>,
    /// the expected type; `None` for an unreachable hole and for a goal that is only counted
    pub goal: Option<Shown>,
    /// the partial element the filler must extend, face by face
    pub boundary: Vec<Face>,
    pub probe: Option<Probe>,
    /// for a hole standing where a cofibration that can never hold would have to: that
    /// cofibration (the hole is not checked; it is listed so that a file with `?` in it never
    /// reports complete)
    pub unreachable: Option<String>,
    /// when `goal.normal` is absent for a reason other than "equal to the glued form", or apart from it only in what both
    /// leave out: why the
    /// normal form is not shown (an undetermined metavariable or another hole in the type, the
    /// normal form's step budget or size, a face that could not be
    /// re-established, a limit that stopped the run: [`Goal::met_before_a_stop`]). And, whether or not there is a normal form: what a call waits for that stands in the type as it is written and has not
    /// computed at all, being stuck on a variable. Where the normal form reads as the type does, that is said first
    /// ([`READS_THE_SAME`]). Last, that the normal form has another module's private field
    pub normal_note: Option<String>,
    /// the type computed where something fires or a long call shrinks (`values/simplified.rs`), capped as
    /// `goal`'s texts are; `…` stands for what was not reached within the display's steps. `None` where it reads as `goal.glued`, where it
    /// could not be computed, and where it has another module's private field
    pub computed: Option<String>,
    /// [`Goal::computed`] laid out by the shape of the type's proofs, in the room of [`BY_SHAPE`]. It is made of the
    /// same copy as that form. Where by its shape it would leave something out, the lines are the whole form filled, if that fits the room.
    /// Where nothing computes and the type as it is stated is too wide for a line of the room, that is laid out. `None` where there is no
    /// computed form and the stated type fits a line, where the computed form is no
    /// function type and no product and fits a line of the room or cannot be broken whole, and where the goal's two forms fit on one line of [`ONE_LINE`] bytes
    pub by_shape: Option<ByShape>,
    /// `goal.glued`, the type as it is stated, filled over lines in the room of [`UNDER_A_COMPUTED_FORM`]: the same text with line breaks in it. For a goal whose stated type stands
    /// whole under its computed form ([`goal_type_text`]): where that form has a line of its own, or `antt check` does not show it whole, and the stated type is too wide for a line; and
    /// where that form has no shape and is broken over lines, be the stated type wide or not. `None` elsewhere, and where the text cannot be filled whole
    pub stated_lines: Option<Vec<String>>,
    /// `goal.normal` filled over lines in the same room, where `antt check` may show it and it is too wide for a line. With no computed form it takes no more than
    /// [`LINES_OF_AN_ASIDE`]. `None` elsewhere, and where the text cannot be filled whole
    pub unfolded_lines: Option<Vec<String>>,
    /// the `use` lines that the goal's texts suppose: with them in the header, the texts read back. [`lines_needed`] tells which a part of them needs
    pub uses: Vec<crate::message::Import>,
    /// The projections from variables in scope at the hole that the goal's type shows: in `computed`, or else in `goal.normal`, or else in `goal.glued`, as far as that text goes. `None`: not known, as where the type
    /// holds another hole or something undetermined
    pub projections: Option<Vec<Projection>>,
    /// Beside a computed form: the modules, by their whole names, whose definitions and types the stated type shows. So a host can tell a type that it made from one that the author wrote
    pub stated_from: Vec<String>,
    /// The other holes of the declaration's top-level group that a text of this goal shows, by their numbers, rising. In a term a hole is shown by its number, a named one too, since
    /// `?2 i n` reads back as a blank and `?vc i n` would not. This says which hole that is. As data, so that a place moves with its text
    pub shows: Vec<ShownHole>,
    /// texts whose comparison was put off because of this hole, which is never solved (§5.2): in the
    /// order of the source, each place once. Not all that depends on the hole: a comparison of two
    /// holes stands with one of them, and a refused declaration lists only what its last horizon before the refusal had set
    pub waiting: Vec<Waiting>,
    /// the `_`, omitted implicit arguments and levels that were undetermined when the declaration ended and that belong to this hole (§5.7, "A blank
    /// that hangs on a hole"): filling the hole is what decides them, so they are no obligations of the declaration's. One that belongs to
    /// several holes stands with the first in whose goal type it stands, and else with the first from which it is reached
    pub decides: Vec<Obligation>,
    /// a limit stopped the run that had met this hole, the declaration's own or one that judged a probe around the hole, and the goal is reported as it
    /// stood then. Such a goal does not count where blame is given (`DeclReport::has_a_hole`): the run did not end, so
    /// antt cannot tell whether the hole is all that the declaration lacks. So too under `--allow-holes`, if a limit stopped the kernel's check of the signature
    pub met_before_a_stop: bool,
    /// nobody was to be shown it ([`crate::session::CheckOptions::shows_goals`]), so it has no type, context or boundary
    pub counted: bool,
    /// a text of it has `_` for the constant of an `unfold … in`
    pub left_blank: bool,
    pub parts: PartsAtAHole,
}

/// The arguments that a host wants ([`crate::session::CheckOptions::parts_of_the_goal`]), of the innermost expected type around a hole that has such arguments. Only
/// under `record_info`, and never saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartsAtAHole(pub Vec<crate::elab::error::PartOfTheGoal>);

impl crate::wire::Wire for PartsAtAHole {
    fn put(&self, _: &mut crate::wire::Out) -> Option<()> {
        Some(())
    }

    fn take(_: &mut crate::wire::In<'_>) -> Option<PartsAtAHole> {
        Some(PartsAtAHole::default())
    }
}

impl Goal {
    /// Drops all that shows it, and marks it [`Goal::counted`].
    pub(crate) fn strip(&mut self) {
        (self.context, self.opened, self.opened_left_out) = Default::default();
        (self.records, self.unfolding, self.cofibration) = Default::default();
        (self.goal, self.boundary, self.normal_note) = Default::default();
        (self.computed, self.by_shape, self.stated_lines) = Default::default();
        (self.unfolded_lines, self.projections, self.stated_from) = Default::default();
        (self.counted, self.left_blank) = (true, false);
    }
}

/// A goal's display by shape ([`Goal::by_shape`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ByShape {
    /// a line for each thing that a proof supplies or is given, or several, if one would be too wide
    pub lines: Vec<String>,
    /// Nothing is left out. The lines are then the type's text with line breaks in it, and read back as the goal's type where each stands
    /// further in than the declaration that they are pasted into, if all that they show can be written there ([`ByShape::pastes_back`])
    pub whole: bool,
    /// The variables of the context that the type's text shows and that are not in scope where the goal stands, by the names that the goal shows them by
    pub out_of_scope: Vec<String>,
    /// The items that the type's text shows in a mark, such as `‹private lib.M.f›`, because antt has no text for them in the goal's module: each mark as it is
    /// written
    pub in_marks: Vec<String>,
}

impl ByShape {
    /// `laid`, for a goal of which `is_out_of_scope` tells whether the variable that it shows by a name is out of scope there.
    pub fn of(laid: antt_text::show::ByShape, is_out_of_scope: &dyn Fn(&str) -> bool) -> ByShape {
        let mut out_of_scope = laid.variables;
        out_of_scope.retain(|name| is_out_of_scope(name));
        ByShape {
            lines: laid.lines,
            whole: laid.whole,
            out_of_scope,
            in_marks: laid.in_marks,
        }
    }

    /// Whether the lines read back as the goal's type where the goal stands: nothing is left out, and all that they show can be written there.
    pub fn pastes_back(&self) -> bool {
        self.whole
            && self.out_of_scope.is_empty()
            && self.in_marks.is_empty()
            && !self.lines.iter().any(|line| marks_in(line).folded)
    }
}

fn plural(n: usize) -> &'static str {
    match n {
        1 => "is",
        _ => "are",
    }
}

/// `names` for a sentence, each in backquotes: "`a`", "`a` and `b`", "`a`, `b` and `c`", and of more than three "`a`, `b`, `c` and 2 more".
fn listed(names: &[String]) -> String {
    let quoted: Vec<String> = names
        .iter()
        .take(3)
        .map(|name| format!("`{name}`"))
        .collect();
    match (&quoted[..], names.len()) {
        ([.., _], n) if n > 3 => format!("{} and {} more", quoted.join(", "), n - 3),
        ([first @ .., last], _) if !first.is_empty() => format!("{} and {last}", first.join(", ")),
        _ => quoted.concat(),
    }
}

/// A text of the declaration that was compared with what is expected where it stands, in a
/// comparison that still waited for a hole when the declaration ended ([`Goal::waiting`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub site: Span,
    /// the source there on one line, comments and all, its middle left out if it is long. The
    /// parentheses that the place cuts through are put back (not where it holds `--` or `{-`, nor in a
    /// text over 512 bytes)
    pub text: String,
}

impl Waiting {
    /// The text of `src` at `site`. It takes time in proportion to what it shows, not to the site:
    /// nested sites hold one another, and a long one is read at its two ends alone.
    pub(crate) fn at(src: &str, site: Span) -> Waiting {
        let (mut start, mut end) = (site.start as usize, site.end as usize);
        // (a place that is not of this source shows nothing)
        let Some(whole) = src.get(start..end) else {
            let text = String::new();
            return Waiting { site, text };
        };
        let all = |t: &str| Span {
            start: 0,
            end: t.len() as u32,
        };
        let one_line = |t: &str| crate::session::one_line(t, &[], &[], all(t));
        if whole.len() > LONG_TEXT {
            let (mut head, mut tail) = (40, whole.len() - 20);
            while !whole.is_char_boundary(head) {
                head -= 1;
            }
            while !whole.is_char_boundary(tail) {
                tail += 1;
            }
            let (first, last) = (one_line(&whole[..head]), one_line(&whole[tail..]));
            let text = format!("{first}…[{} bytes]…{last}", tail - head);
            return Waiting { site, text };
        }
        // An application's place begins inside the parentheses of its head and ends inside those of
        // its last argument: `n + n) + (n + n`. They are put back. (Not where the text holds a comment or a
        // quoted text, which can hold any parentheses.)
        if !whole.contains("--") && !whole.contains("{-") && !whole.contains('"') {
            let (mut unopened, mut unclosed) = (0, 0);
            for c in whole.chars() {
                match c {
                    '(' => unclosed += 1,
                    ')' if unclosed > 0 => unclosed -= 1,
                    ')' => unopened += 1,
                    _ => {}
                }
            }
            for _ in 0..unopened {
                match src[..start].trim_end().strip_suffix('(') {
                    Some(before) => start = before.len(),
                    None => break,
                }
            }
            for _ in 0..unclosed {
                match src[end..].trim_start().strip_prefix(')') {
                    Some(after) => end = src.len() - after.len(),
                    None => break,
                }
            }
        }
        let text = elide_middle_at(&one_line(&src[start..end]), 60, 20);
        Waiting { site, text }
    }
}

/// Over how many bytes [`Waiting::at`] reads a text at its two ends alone.
const LONG_TEXT: usize = 512;

impl Goal {
    /// The context as text: a line for each entry, or several where its type is filled over lines, then `given …` and `boundary …`.
    pub fn context_text(&self) -> String {
        context_lines(self).join("\n")
    }

    /// If a line shows the constant of an `unfold … in`, the values that hold such a constant stay: they tell where it comes from.
    pub(crate) fn keep_what_tells_of_a_form(&mut self) {
        let shows = |text: &Option<Shown>| text.as_ref().is_some_and(|it| marks_in(&it.glued).form);
        let told = |e: &Entry| shows(&e.ty) || (e.holds_a_form() && !e.value_is_spare);
        if shows(&self.goal) || self.context.iter().any(told) {
            (self.context.iter_mut()).for_each(Entry::keep_a_value_with_a_form);
        }
    }

    /// [`goal_type_text`].
    pub fn goal_text(&self) -> String {
        goal_type_text(self)
    }

    /// For `{! e !}`: the error's message when `e` does not fit.
    pub fn probe_error(&self) -> Option<&str> {
        self.probe.as_ref().and_then(|p| p.error.as_deref())
    }
}

/// Where an obligation's metavariable came from (§7.2 `origin.kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OriginKind {
    /// `_`
    Placeholder,
    /// an omitted implicit argument
    Implicit,
    /// an omitted implicit argument the signature determines by its result type only (§5.4)
    ResultDetermined,
    /// an omitted implicit field of a constructor
    Field,
    /// an omitted level argument
    Level,
    /// what pruning left of another metavariable
    Pruned,
    /// one component of a record-typed metavariable split at a projection
    Projected,
    /// a constituent (parameter or index) of the data type a type metavariable was refined to
    /// when a constructor of one data type met it
    Refined,
    /// a constituent (parameter or index) of the type a constructor of one data type stated for
    /// itself where no type was expected (`head` is the constructor)
    ConType,
}

impl OriginKind {
    /// The kind with that [`OriginKind::name`].
    pub fn from_name(name: &str) -> Option<OriginKind> {
        [
            OriginKind::Placeholder,
            OriginKind::Implicit,
            OriginKind::ResultDetermined,
            OriginKind::Field,
            OriginKind::Level,
            OriginKind::Pruned,
            OriginKind::Projected,
            OriginKind::Refined,
            OriginKind::ConType,
        ]
        .into_iter()
        .find(|kind| kind.name() == name)
    }

    pub fn name(self) -> &'static str {
        match self {
            OriginKind::Placeholder => "placeholder",
            OriginKind::Implicit => "implicit",
            OriginKind::ResultDetermined => "result-determined",
            OriginKind::Field => "field",
            OriginKind::Level => "level",
            OriginKind::Pruned => "pruned",
            OriginKind::Refined => "refined",
            OriginKind::ConType => "constructor-type",
            OriginKind::Projected => "projected",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Origin {
    pub kind: OriginKind,
    /// the applied name (function, constructor) whose argument it is
    pub head: Option<String>,
    /// the implicit binder, field or level parameter it stands for
    pub binder: Option<String>,
    /// for `Pruned`/`Projected`/`Refined`, and for the `Level` of a refined part: the
    /// metavariable it came from
    pub from: Option<String>,
    pub site: Span,
    /// the whole thing in words: "the implicit argument {A} of `map`"
    pub describe: String,
}

/// Work that the elaborator did on its own account, where it took many steps (§7.1 `own_work`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnRow {
    /// `universe`, `one-element`, `cutting`, `writing-out`, `retrying` or `reading-back`
    pub doing: String,
    /// the blank that the text leaves out, if the work was for one
    pub whose: Option<Origin>,
    /// work inside it is counted in it
    pub steps: u64,
    /// of the term that it made: its nodes as a graph, and as a tree; none if the count was given up at so many
    pub term: Option<(u64, Option<u64>)>,
}

/// Why a constraint that could have solved a metavariable did not (§7.2 `stuck`; the unifier's
/// `BlockReason` by the report's names).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stuck {
    /// the flexible side's spine is not distinct variables
    NonPatternSpine,
    /// a spine variable occurs twice
    NonLinear,
    FlexFlex,
    Scope,
    Occurs,
    /// a variable out of scope, or the metavariable itself, only where the comparison does not look
    ScopeUnread,
    OccursUnread,
    /// a face of the metavariable's own cube does not determine its interior
    UnderFace(String),
    /// found inside an `unfold … in` that the metavariable was made outside of
    UnfoldedSince,
    LevelNonUnitary,
    PruneIllTyped,
    /// compared at a type that is itself not yet determined
    TypeNotKnown,
    /// an elimination or composition that cannot compute until a metavariable is solved
    StuckElimination,
    /// an elimination of the metavariable the unifier does not invert
    NotInvertible,
    /// it met a hole's placeholder, which is never solved
    Hole,
    /// it waits for a term that is itself not yet known to have the type expected of it
    TermWaits,
    /// no unifier decides it in this build
    Deferred,
}

impl Stuck {
    /// §7.2's spelling.
    pub fn name(&self) -> String {
        match self {
            Stuck::UnderFace(face) => format!("UnderFace{{{face}}}"),
            other => format!("{other:?}"),
        }
    }
}

/// What a blocked constraint compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConstraintKind {
    /// two values or types
    Value,
    /// two universe levels
    Level,
    /// the universe of a metavariable's recorded solution (`lhs` names the metavariable) against
    /// the level its type demands (`rhs`, `Type ℓ`) — owed when the solution was recorded
    /// while it still mentioned unsolved metavariables (§5.9)
    Universe,
}

impl ConstraintKind {
    pub fn name(self) -> &'static str {
        match self {
            ConstraintKind::Value => "value",
            ConstraintKind::Level => "level",
            ConstraintKind::Universe => "universe",
        }
    }
}

/// One blocked constraint mentioning an obligation's metavariable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstraintRef {
    pub kind: ConstraintKind,
    /// the two sides as the solver recorded them, a stuck eliminator shown as its call unless the two then read alike, in the constraint's own context (flexible side
    /// first; a level metavariable solved since to a constant, a level parameter or another open
    /// one is printed as that, and one solved to a compound level still as its own `?ℓN`, which
    /// nothing else in the report explains); for `Universe`, the metavariable and `Type ℓ`
    pub lhs: String,
    pub rhs: String,
    /// a side kept here is not the whole of what would print (the report's `"abridged": true`)
    pub cut: bool,
    /// the branch it was made in, when not the top one
    pub under: Option<String>,
    pub site: Span,
    pub stuck: Stuck,
    /// of a blank that is listed under a hole's goal: `site` has other binders in scope than the hole, so a name in the two sides may mean something else at the hole
    pub under_other_binders: bool,
}

impl ConstraintRef {
    /// A constraint made in the top branch: its two sides as printed, each capped ([`cap`]), `cut`
    /// set when either was.
    pub fn new(kind: ConstraintKind, lhs: String, rhs: String, site: Span, stuck: Stuck) -> Self {
        let ((lhs, lhs_cut), (rhs, rhs_cut)) = (capped(lhs, SHOWN_CAP), capped(rhs, SHOWN_CAP));
        ConstraintRef {
            kind,
            lhs,
            rhs,
            cut: lhs_cut || rhs_cut,
            under: None,
            site,
            stuck,
            under_other_binders: false,
        }
    }
}

/// The edit that decides an obligation (§7.2 `decided_by`), computed from its origin: the
/// named-argument form at the application, or the term at a `_`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// what to write, `▢` marking the slot: `map {B = ▢}` replacing the application's head for
    /// an implicit, `con {f = ▢}` for a constructor's field, `head {0, ▢}` (the whole level-argument
    /// list) for a level, `▢` in place of the `_` for a placeholder
    pub edit: String,
    pub at: Span,
    /// the type of what goes in the `▢`, over the variables in scope at the site (printed by the
    /// names of the metavariable's telescope)
    pub slot_type: Shown,
}

/// An obligation: a metavariable or level metavariable left undetermined at the declaration's
/// end (§5.7, §7.2 `Obligation`). The declaration is withheld, not rejected.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Obligation {
    /// `?3`, `?ℓ1`
    pub id: String,
    pub span: Span,
    pub origin: Origin,
    /// its type printed closed (`(x : A) → B` over its creation context), or `Level`
    pub ty: Shown,
    pub constraints: Vec<ConstraintRef>,
    pub decided_by: Vec<Edit>,
    /// what else explains it (§5.4: a result-determined implicit whose application was only
    /// synthesized)
    pub note: Option<String>,
}

/// What a declaration is (§7.1 `kind`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclKind {
    /// a signature with its clauses
    Definition,
    Data,
    Record,
    /// a definition of a `where` block lifted to the top level (matches §20.6)
    Lifted,
    /// a `ruleset`: a name for a list of lemmas
    Set,
    /// no declaration: a scope error outside any declaration group
    None,
}

impl DeclKind {
    /// Every kind: what [`DeclKind::from_name`] reads a name back against. A kind added to the enum
    /// must be added here (a test below stops compiling when the enum gains a variant, and fails
    /// until the variant is here). If it were not, the first
    /// artifact written with a note on a declaration of that kind would fail the writer's
    /// read-back (`crate::artifact::write` re-parses its own bytes) and antt would say so instead
    /// of caching the module.
    pub const ALL: [DeclKind; 6] = [
        DeclKind::Definition,
        DeclKind::Data,
        DeclKind::Record,
        DeclKind::Lifted,
        DeclKind::Set,
        DeclKind::None,
    ];

    pub fn name(self) -> &'static str {
        match self {
            DeclKind::Definition => "definition",
            DeclKind::Data => "data",
            DeclKind::Record => "record",
            DeclKind::Lifted => "lifted",
            DeclKind::Set => "ruleset",
            DeclKind::None => "none",
        }
    }

    /// The kind whose [`DeclKind::name`] is `name`, if any.
    pub fn from_name(name: &str) -> Option<DeclKind> {
        DeclKind::ALL.into_iter().find(|k| k.name() == name)
    }
}

/// How far a declaration's SIGNATURE got (§7.1 `signature`): for a definition, whether its
/// declared type elaborated hole-free and determined on its own, whatever became of the body (a
/// definition whose body has holes or was rejected is still unadmitted as a whole, and its users
/// are `skipped` — unless, under `antt check --allow-holes`, a holed one is admitted BY
/// this signature, `DeclReport::assumed`, §5.7); a data or record declaration's
/// signature is the whole declaration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signature {
    /// elaborated, hole-free and determined
    Admitted,
    /// it has holes or undetermined metavariables of its own
    HasHoles,
    /// refused by the elaborator, or by the kernel where the type alone was put to it (for a
    /// definition with holes to stand by). A type that the kernel refuses together with its body
    /// still reads `Admitted`.
    Rejected,
}

impl Signature {
    pub fn name(self) -> &'static str {
        match self {
            Signature::Admitted => "admitted",
            Signature::HasHoles => "has-holes",
            Signature::Rejected => "rejected",
        }
    }
}

/// A check of antt's own failed while a declaration was elaborated: a panic, which the session caught, and went on. What became
/// of the declaration is told in its report, if anything is: it may be refused with an `Internal` error, refused in other words,
/// or admitted, where the run that stopped was one beside the declaration's own. This says that it happened, whatever became of
/// the declaration, so that a test can fail on it. One kind is no panic of the elaboration's:
/// [`CaughtDuring::ReadingBackWhatTheCacheWrote`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caught {
    /// the declaration group in whose admission it happened: its declared name, a `mutual` block as "(mutual)", an `open` by its
    /// first opened name. "(module)" where a whole module's
    /// checked file, or its file of records, was not read back
    pub declaration: String,
    pub during: CaughtDuring,
    /// the panic's words; or how the cache's writer and reader disagree
    pub what: String,
}

/// Which run of a declaration stopped ([`Caught`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaughtDuring {
    /// a run of the declaration itself: the first, the second for a refusal's words, each run that judges a probe, and the telling of what they found.
    /// It refuses the declaration only if it came before the verdict, in a run that counts: a body that broke on another thread is checked again
    ItsOwnRun,
    /// the check, after the kernel's yes and after the notes are made, that what antt filled in was written as it was found. No verdict or note moves
    HoldingWhatWasFilledIn,
    /// the run that records types for the editor, after which the declaration is run again and nothing is recorded. Only a caller
    /// that asks for those records meets it (`CheckOptions::record_info`)
    Recording,
    /// the telling again that shows where the two types of a mismatch part
    ShowingAComparison,
    /// the small task that computes the normal form shown for a hole
    AHolesNormalForm,
    /// the small task that computes what a side of a refused comparison comes to
    ASidesNormalForm,
    /// a trial run of the unfolding help ([`UnfoldingHelp`]), whatever in it stopped but the check of what was filled in
    ATrialOfTheUnfoldingHelp,
    /// the cache's writer read back what it had written for the declaration, or for the module, and the reader panicked, refused it
    /// or gave something else. Nothing is then cached, and no verdict moves
    ReadingBackWhatTheCacheWrote,
    /// the print of a group that a host built, after the group's admission, or of its module's header, under "(module)"
    /// ([`crate::session::print_modules`]). A line of the print says what is left out, and no verdict moves. Also the reading of the print by the scope
    /// checker, under "(module)": then [`crate::print::Printed::read_otherwise`] says so, and the print is whole
    PrintingWhatWasBuilt,
}

impl CaughtDuring {
    pub const ALL: [CaughtDuring; 9] = [
        CaughtDuring::ItsOwnRun,
        CaughtDuring::HoldingWhatWasFilledIn,
        CaughtDuring::Recording,
        CaughtDuring::ShowingAComparison,
        CaughtDuring::AHolesNormalForm,
        CaughtDuring::ASidesNormalForm,
        CaughtDuring::ATrialOfTheUnfoldingHelp,
        CaughtDuring::ReadingBackWhatTheCacheWrote,
        CaughtDuring::PrintingWhatWasBuilt,
    ];

    pub fn name(self) -> &'static str {
        match self {
            CaughtDuring::ItsOwnRun => "its-own-run",
            CaughtDuring::HoldingWhatWasFilledIn => "holding-what-was-filled-in",
            CaughtDuring::Recording => "recording",
            CaughtDuring::ShowingAComparison => "showing-a-comparison",
            CaughtDuring::AHolesNormalForm => "a-holes-normal-form",
            CaughtDuring::ASidesNormalForm => "a-sides-normal-form",
            CaughtDuring::ATrialOfTheUnfoldingHelp => "a-trial-of-the-unfolding-help",
            CaughtDuring::ReadingBackWhatTheCacheWrote => "reading-back-what-the-cache-wrote",
            CaughtDuring::PrintingWhatWasBuilt => "printing-what-was-built",
        }
    }
}

pub fn caught_json(c: &Caught) -> Value {
    json!({"declaration": c.declaration, "during": c.during.name(), "what": c.what})
}

/// How many times a refused declaration is run again at most, each time with what the last refusal asked for added
/// (`session/words/unfolding_help.rs`).
pub const TRIAL_RUNS: u32 = 16;

/// No trial run of a refused declaration is begun once the runs have taken 1/`TRIAL_SHARE` of a task's step limit, and no elaboration in a run may take
/// more than is left of that.
pub const TRIAL_SHARE: u64 = 5;
/// Once they have taken so many steps, and the call of a tactic that refused has refused again, the runs are short.
pub const TRIALS_OF_A_TACTIC: u64 = 800_000;
/// How many short runs are made at most, and the steps of each of their tasks.
pub const SHORT_TRIALS: (u32, u64) = (3, 60_000);

/// An abstract definition that a refusal asked for (spec §4.14, "What a refusal asked for").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// its kernel name, which is its whole name: `vc.Exec.unset`
    pub definition: String,
    /// that name as the refused declaration's text writes it, if a library is mounted for it
    pub mounted: Option<String>,
    /// the name that it was declared by: `unset`. `None`: the session's table has no row for it, so no line can name it
    pub declared_as: Option<String>,
    /// how the refused declaration's own `unfolding` line can write it: `unset`, `Exec.unset`, or the name that a `use` line gives it
    /// with `as`. For another module's definition, the scope checker has accepted this spelling on such a line, or it is the whole path
    /// `vc.Exec.unset`, which the session has held to that module's table, or a path through a module that passes its module on. `None`: antt knows no such
    /// name. That does not mean that the line cannot name it: for one, a spelling whose first segment a declaration of the file takes
    /// too is never looked at ([`crate::scope::Admit::brought`]), though a line may be able to write it. (For a host's group:
    /// [`UnfoldingHelp::as_declared`].)
    pub written_as: Option<String>,
    /// whether the refused declaration's module may unfold it: it stands in the definition's own module or below it, or the
    /// definition is marked `unfoldable` and no lower step of the build has left its body out. (A text is held to more: every re-export on the way must say `unfoldable pub use`.)
    pub may_unfold: bool,
    /// it is marked `unfoldable`, and a lower step of the build has left its body out (for the note alone)
    pub left_out: bool,
    /// whether, where the refused declaration stands, something nearer than the libraries is spelled like the first segment of the whole name. A text
    /// there then writes that name behind `package.`, as a printed term does. (For the note alone: the report has no key for it.)
    pub behind_package: bool,
}

impl Asked {
    /// The name of the module that declares it, read off its whole name. `None`: it has no row, or stands in no module.
    pub(crate) fn module(&self) -> Option<&str> {
        let module = (self.definition).strip_suffix(self.declared_as.as_deref()?)?;
        module.strip_suffix('.').filter(|m| !m.is_empty())
    }
}

/// The most names that [`UnfoldingHelp::leads_to`] lists.
pub(crate) const MOST_LED_TO: usize = 64;

/// How [`HelpOutcome::NotKnown`]'s reason begins where a run ended in a bug of antt's own. The declaration then gets a note with the
/// mark too ([`internal_note`]).
pub(crate) const HELP_MET_A_BUG: &str =
    "it met an internal error of antt's, which is a bug in antt and not in the file";

/// What came of the runs ([`UnfoldingHelp`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HelpOutcome {
    /// with `added` on its line the declaration went through the elaboration and the kernel's check
    Admitted,
    /// the text has holes: with `added` on its line it is refused no more. (What a text with holes leaves unchecked, it
    /// leaves unchecked in that run too.)
    HolesLeft,
    /// with `added` on its line it is refused still
    StillRefused,
    /// nothing was run: this module may unfold nothing of what was asked for
    MayNot,
    /// the last run ended in no verdict on the text; why
    NotKnown(String),
}

impl HelpOutcome {
    pub fn name(&self) -> &'static str {
        match self {
            HelpOutcome::Admitted => "admitted",
            HelpOutcome::HolesLeft => "holes-left",
            HelpOutcome::StillRefused => "still-refused",
            HelpOutcome::MayNot => "may-not-unfold",
            HelpOutcome::NotKnown(_) => "not-known",
        }
    }
}

/// What came of running a refused declaration again with what it asked for unfolded (spec §4.14; s7 §7.1
/// `unfolding_help`). The verdict is that of the text as written: nothing of these runs is kept, in the kernel or elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnfoldingHelp {
    pub outcome: HelpOutcome,
    /// the definitions that the last run had on its line beside those written, in the order in which they were asked for
    pub added: Vec<Asked>,
    /// what the last refusal asked for and no run could add: this module may not unfold it, or it has no row
    pub shut: Vec<Asked>,
    /// what the last refusal asked for beyond that and no run tried: [`TRIAL_RUNS`] runs had been made, or the runs had spent
    /// their share of steps ([`TRIAL_SHARE`])
    pub asks_still: Vec<Asked>,
    /// Where the runs ended for want of runs or of steps: the abstract definitions that those on the last line and in `asks_still` mention, at any remove, and that this module
    /// may unfold. No run had them. Empty also where they are more than [`MOST_LED_TO`].
    pub leads_to: Vec<Asked>,
    /// the whole `unfolding` line of the last run, as the file can write it: the names as written, then those added
    /// ([`Asked::written_as`]). `None`: no run was made, or antt knows no name for something that was added (its `written_as` is
    /// `None`), or a name of the text's own line could not be read off the text
    pub line: Option<String>,
    /// no header of a text was read, as for a host's group: another module's definition is given as it was declared, and nothing
    /// has tested whether, or how, the host's text can name it
    pub as_declared: bool,
    /// the declaration is an `abbrev`: with a line it unfolds only where all that the line names does
    pub of_an_abbreviation: bool,
    /// how many times the declaration was run again
    pub runs: u32,
    /// the steps of those runs, elaboration and kernel. They stand in no other count
    pub steps: u64,
    /// the first error of the last run, in words, where that run was refused
    pub refusal: Option<String>,
    /// where `line` is `None` only because antt knows no name for something that was added: how the file could come by the names
    pub with_use_lines: Option<WithUseLines>,
    /// of each of those definitions that no `use` line of the file can bring in from the module that declares it: that none can, and
    /// why: the file cannot name that module, or the definition is not `pub` there, or both. Each lacks only its last full stop,
    /// and names its definition. Where there is one, `with_use_lines` is `None`. The list is empty, and `with_use_lines` stays, where
    /// each module out of the file's reach has another to stand for it: one that the file's imports reach and the file can name,
    /// which passes on all that the line takes from that module, and for which a name is to be had ([`WithUseLines::through`]). An
    /// entry for a definition that is `pub` goes on to say whether antt knows of a module that passes it on.
    pub no_use_line: Vec<String>,
    /// that error says nothing that the declaration's own first error does not: it reads as that one does, word for word, or as its
    /// beginning. (For the note alone: the report has no key for it.)
    pub refused_alike: bool,
    /// that error is long and reads as the declaration's own first error but at one short place: what stands there in the
    /// declaration's own, and in that error ([`one_place_apart`]). (For the note alone, likewise.)
    pub apart_at: Option<(String, String)>,
    /// that error and the declaration's own first error say, at one place, that a tactic found no proof. (For the note alone, likewise.)
    pub found_no_proof: bool,
    /// the declaration's own first error is a mismatch: it compared two sides. (For the note alone, likewise.)
    pub of_a_mismatch: bool,
    /// that error's expected and found types, as written and not computed, show none of the native operations in `shut`. (For the note alone, likewise.)
    pub under_what_is_shown: bool,
    /// the names on the text's own `unfolding` line as they are written; `None`: one could not be read off the text. (For the session, which may find a
    /// name for what was added once the checking loop has ended, and then makes `line`: the report has no key for it.)
    pub on_the_line: Option<Vec<String>>,
}

impl UnfoldingHelp {
    /// No run was made, and all that the refusal may wait on are operations of native extensions, which nothing outside their own module unfolds. (Something is shut then:
    /// with nothing to try and nothing shut there is no help at all.) The note names them and says what to do about them, so the refusal's own hint need not.
    pub(crate) fn waits_on_native_operations_alone(&self) -> bool {
        let native =
            |a: &Asked| a.declared_as.is_some() && may_be_a_native_operation(&a.definition);
        self.outcome == HelpOutcome::MayNot && self.shut.iter().all(native)
    }

    /// So too, and the refusal compared two sides. The note then says nothing of trial runs.
    pub(crate) fn two_sides_wait_on_native_operations_alone(&self) -> bool {
        self.of_a_mismatch && self.waits_on_native_operations_alone()
    }
}

/// If `run` is long and reads as `own` word for word but at one short place: what stands there in `own` and in `run`, each with the word
/// before it and the word after it where those are in its sentence. `None` too if either would hold no word or more than one sentence, since a note is broken into lines where a sentence ends.
pub(crate) fn one_place_apart(own: &str, run: &str) -> Option<(String, String)> {
    const LONG: usize = 40;
    const SHORT: usize = 8;
    let (a, b): (Vec<&str>, Vec<&str>) = (own.split(' ').collect(), run.split(' ').collect());
    let head = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let most = a.len().min(b.len()) - head;
    let tail = (a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count())
    .min(most);
    let (mid_a, mid_b) = (a.len() - head - tail, b.len() - head - tail);
    if b.len() < LONG || mid_a > SHORT || mid_b > SHORT || mid_a + mid_b == 0 {
        return None;
    }
    let shown = |w: &[&str], (before, after): (usize, usize)| {
        let words = w[head - before.min(head)..w.len() - tail + after.min(tail)].join(" ");
        let words = words.trim_end_matches('.');
        (!words.is_empty() && sentences(words).len() == 1).then(|| words.to_string())
    };
    let both = |beside| shown(&a, beside).zip(shown(&b, beside));
    let fits = [(1, 1), (1, 0), (0, 1), (0, 0)].into_iter().find_map(both);
    fits.filter(|(own, run)| own != run)
}

/// `use` lines that would give a name to each definition that the last run added and the file cannot write, and the `unfolding` line as
/// it would then read. Made from the definitions' whole names. NOTHING HAS TRIED IT. The session has looked whether the file can
/// name those modules and whether the definitions are `pub` there, and has taken the lines away where not
/// ([`UnfoldingHelp::no_use_line`]), or has had a line name a module that passes the definitions on
/// ([`WithUseLines::through`]); it does not look at a definition of a built-in module. The
/// names after `as` occur nowhere in the file's text
/// ([`crate::scope::Admit::free_for_a_use_line`]), and a module has one name in all the notes of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WithUseLines {
    /// one for each module: `use lib.A as X`
    pub uses: Vec<String>,
    /// the whole line: the names as written, then those added, `X.f` for one that a line of `uses` brings
    pub line: String,
    /// what `uses` is made from ([`WithUseLines::through`] makes it and `line` anew)
    pub(crate) made_from: Vec<UseAs>,
    /// what `line` is made from: the names on it, in their order
    pub(crate) names: Vec<LineName>,
    /// the modules that the file's header brings in under a name already. A second name for one stops the file
    pub(crate) of_the_header: Vec<String>,
    /// what the file's own scope covers, by which `uses` are written ([`WithUseLines::in_the_scope`]). Until that is told: nothing
    own_scope: crate::message::OwnScope,
}

crate::wire!(struct WithUseLines { uses, line, made_from, names, of_the_header, own_scope });

/// A module that declares something which the `unfolding` line names, and how the file is to come by it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UseAs {
    pub declares: String,
    /// the module that the `use` line names: that one, or one that passes its definitions on
    pub named: String,
    /// the name that `named` has in all the notes of the file
    pub under: String,
}

/// A name on the `unfolding` line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum LineName {
    /// as the file can write it already
    Here(String),
    /// the definition that module number `of` of [`WithUseLines::made_from`] declares by this name
    Behind { of: usize, declared: String },
}

impl WithUseLines {
    /// `modules`: each module that declares something, with the name that it gets.
    pub(crate) fn new(
        modules: impl IntoIterator<Item = (String, String)>,
        names: Vec<LineName>,
        of_the_header: Vec<String>,
    ) -> WithUseLines {
        let made_from = (modules.into_iter())
            .map(|(declares, under)| UseAs {
                named: declares.clone(),
                declares,
                under,
            })
            .collect();
        let mut with = WithUseLines {
            uses: Vec::new(),
            line: String::new(),
            made_from,
            names,
            of_the_header,
            own_scope: Default::default(),
        };
        with.write();
        with
    }

    /// The lines are for a file whose own scope is `scope`: a line whose first name that scope covers stands behind `package.`.
    pub(crate) fn in_the_scope(&mut self, scope: crate::message::OwnScope) {
        self.own_scope = scope;
        self.write();
    }

    /// A module is named by one `use` line, though it may stand for several that declare something.
    fn write(&mut self) {
        // (no line for a module from which the `unfolding` line takes nothing)
        let taken_from = |at: usize| {
            (self.names.iter()).any(|name| matches!(name, LineName::Behind { of, .. } if *of == at))
        };
        let first = |u: &UseAs| {
            (0..self.made_from.len())
                .find(|at| taken_from(*at) && self.made_from[*at].named == u.named)
        };
        self.uses = (self.made_from.iter().enumerate())
            .filter(|(at, u)| first(u) == Some(*at))
            .map(|(_, u)| {
                let (named, under) = (
                    self.own_scope.written(&u.named),
                    crate::names::shown(&u.under),
                );
                format!("use {named} as {under}")
            })
            .collect();
        let names: Vec<String> = (self.names.iter())
            .map(|name| match name {
                LineName::Here(here) => here.clone(),
                LineName::Behind { of, declared } => {
                    format!(
                        "{}.{}",
                        self.made_from[*of].under,
                        crate::names::shown(declared)
                    )
                }
            })
            .collect();
        self.line = format!("unfolding {}", names.join(" "));
    }

    /// The file can write the definition that `declares` declares as `declared` after all: as `here`.
    pub(crate) fn written_here(&mut self, declares: &str, declared: &str, here: &str) {
        let Some(at) = self.made_from.iter().position(|u| u.declares == declares) else {
            return;
        };
        for name in &mut self.names {
            if matches!(name, LineName::Behind { of, declared: d } if *of == at && d == declared) {
                *name = LineName::Here(here.to_string());
            }
        }
        self.write();
    }

    /// Have the file come by what `declares` declares through `passer`, which passes all of it on under the same names, and
    /// which has the name `under` in all the notes of the file. False, with nothing changed: the line takes nothing from
    /// `declares`, or the header has a name for `passer`.
    pub(crate) fn through(&mut self, declares: &str, passer: &str, under: &str) -> bool {
        let Some(at) = self.made_from.iter().position(|u| u.declares == declares) else {
            return false;
        };
        if self.of_the_header.iter().any(|m| m == passer) {
            return false;
        }
        (self.made_from[at].named, self.made_from[at].under) =
            (passer.to_string(), under.to_string());
        self.write();
        true
    }
}

pub fn asked_json(a: &Asked) -> Value {
    json!({"definition": a.definition, "declared_as": a.declared_as, "written_as": a.written_as, "may_unfold": a.may_unfold})
}

/// A declaration's `unfolding_help` (s7 §7.1).
pub fn unfolding_help_json(h: &UnfoldingHelp) -> Value {
    let list = |l: &[Asked]| l.iter().map(asked_json).collect::<Vec<_>>();
    json!({
        "outcome": h.outcome.name(),
        "why": match &h.outcome { HelpOutcome::NotKnown(why) => Some(why), _ => None },
        "added": list(&h.added),
        "shut": list(&h.shut),
        "asks_still": list(&h.asks_still),
        "leads_to": list(&h.leads_to),
        "line": h.line,
        "with_use_lines": h.with_use_lines.as_ref().map(|w| json!({"uses": w.uses, "line": w.line})),
        "no_use_line": h.no_use_line,
        "as_declared": h.as_declared,
        "of_an_abbreviation": h.of_an_abbreviation,
        "runs": h.runs,
        "steps": h.steps,
        "refusal": h.refusal,
    })
}

/// [`UnfoldingHelp`] in words: the note under the refusal. It speaks of trial runs throughout, so that no sentence of it
/// can be taken for the declaration's verdict.
pub fn unfolding_help_text(h: &UnfoldingHelp) -> String {
    // (a whole name: the keyword where something nearer hides its first segment, then its module's name, then its own as a text writes it)
    let whole_name = |a: &Asked| {
        let package = match a.behind_package {
            true => format!("{}.", crate::token::Rw::Package.spelling()),
            false => String::new(),
        };
        let whole = a.mounted.as_ref().unwrap_or(&a.definition);
        match &a.declared_as {
            Some(short) => {
                // (the module's name too as a text must write it, `«package».open.`)
                let module = whole.strip_suffix(short.as_str()).unwrap_or("");
                let module = match module.strip_suffix('.') {
                    Some(path) => format!("{}.", crate::names::shown(path)),
                    None => module.to_string(),
                };
                format!("{package}{module}{}", crate::names::shown(short))
            }
            None => format!("{package}{}", crate::names::shown(whole)),
        }
    };
    // each as the declaration's line can write it, and by its whole name; by its whole name alone where antt knows no way to write it
    let names = |l: &[&Asked]| {
        let all: Vec<String> = (l.iter())
            .map(|a| match &a.written_as {
                Some(here) => format!("`{here}` (`{}`)", whole_name(a)),
                None => format!("`{}`", whole_name(a)),
            })
            .collect();
        all.join(", ")
    };
    // (what no line may name anyway is shown by the name that it was declared by)
    let as_declared = |l: &[&Asked]| {
        let all: Vec<String> = (l.iter())
            .map(|a| match &a.declared_as {
                Some(short) => format!("`{}` (`{}`)", crate::names::shown(short), whole_name(a)),
                None => format!("`{}`", whole_name(a)),
            })
            .collect();
        all.join(", ")
    };
    let all = |l: &[Asked]| names(&l.iter().collect::<Vec<_>>());
    let runs = match h.runs {
        1 => "a trial run".to_string(),
        n => format!("the last of {n} trial runs"),
    };
    // (where no line can be shown: what was unfolded, unless the outcome's own sentences list it)
    let lists_them = matches!(h.outcome, HelpOutcome::Admitted | HelpOutcome::HolesLeft);
    // (What the run came to is the note's first sentence, a short one, and how the run was made the next. So each begins a line where the note is printed
    // in lines, however long the `unfolding` line is.)
    let tried = format!("{runs} of this declaration");
    let had = match &h.line {
        Some(line) => format!("That run had the line `{line}` under its signature."),
        None if lists_them => {
            "That run had more unfolded, which is listed after \"Added:\".".to_string()
        }
        None => format!("That run had {} unfolded too.", all(&h.added)),
    };
    // ("this refusal" is the one that the note stands under: the run's own refusal, where it is quoted, comes after these words)
    const WHY: &str = "antt tried what this refusal may wait on.";
    // what cannot be added: what this module may not unfold, and what no line can name
    let (barred, nameless): (Vec<&Asked>, Vec<&Asked>) =
        h.shut.iter().partition(|a| a.declared_as.is_some());
    const RIGHT: &str = "outside its own module and the modules below it, a line can name a definition only if it is marked `unfoldable` where it is declared, and so is every `pub` line that passes it on. Mark it so, or use a lemma that its module proves";
    // (the list is made from a refusal before the next run is made: the last run's own only where that was refused too)
    let whose = match (&h.outcome, h.runs) {
        (_, 0) => "this refusal",
        (HelpOutcome::StillRefused, _) => "that run's refusal",
        (_, 1) => "this refusal",
        _ => "the refusal of the run before",
    };
    // (nobody can mark a definition of a native extension's module)
    let (native, barred): (Vec<&Asked>, Vec<&Asked>) =
        (barred.into_iter()).partition(|a| may_be_a_native_operation(&a.definition));
    let (left_out, barred): (Vec<&Asked>, Vec<&Asked>) =
        barred.into_iter().partition(|a| a.left_out);
    let (of_omega, barred): (Vec<&Asked>, Vec<&Asked>) =
        (barred.into_iter()).partition(|a| a.definition.starts_with(ARITH));
    let mut shut = String::new();
    if !of_omega.is_empty() {
        shut += &format!(
            " What {whose} may wait on and no module but its own may unfold: {}. If two terms there {DIFFER_IN_PROOFS}.",
            as_declared(&of_omega)
        );
    }
    if !left_out.is_empty() {
        shut += &format!(
            " What {whose} may wait on and this check has no body for: {}. (A lower step of the build hands a body on only if one of its modules passes the definition on by a line marked `unfoldable pub`. Add such a line there, or use a lemma.)",
            as_declared(&left_out)
        );
    }
    if !barred.is_empty() {
        shut += &format!(
            " What {whose} may wait on and this module may not unfold by name: {}. ({RIGHT}. {BY_ANOTHER_NAME}.)",
            as_declared(&barred)
        );
    }
    let at_natives = |word: &str| {
        let laws = native_operations(native.iter().map(|a| a.definition.as_str()));
        match h.under_what_is_shown {
            true => format!(
                "{word}: look first for a lemma about a definition in the two types as written, since they reach the operation only through one. Else: {laws}"
            ),
            false => format!("{word}: {laws}"),
        }
    };
    if !native.is_empty() {
        shut += &format!(
            " What {whose} may wait on and no module but its own may unfold: {}. {}.",
            as_declared(&native),
            at_natives("What to do")
        );
    }
    if !nameless.is_empty() {
        shut += &format!(
            " What {whose} may wait on and no `unfolding` line can name: {}.",
            as_declared(&nameless)
        );
    }
    // how the added names are written, and what nothing has tested
    const AS_DECLARED: &str = "An added name stands on that line as it was declared: where this file has it under another name, write that; where it does not have it, a `use` line brings it. The trial did not test how the name comes to this file: from another module, every `pub` line that passes it on must be marked `unfoldable pub`.";
    let nameless_here: Vec<&Asked> = (h.added.iter())
        .filter(|a| a.written_as.is_none())
        .collect();
    let as_written = match (h.as_declared, nameless_here.is_empty(), &h.line) {
        (true, ..) => AS_DECLARED.to_string(),
        (false, true, Some(_)) => {
            "Each added name stands on that line as this file can write it there.".to_string()
        }
        (false, true, None) => "No line is given, because a name on the declaration's own `unfolding` line could not be read off the text. The added names are given as this file can write them there.".to_string(),
        (false, false, _) => {
            let others = match nameless_here.len() == h.added.len() {
                true => "",
                false => " The other added names are given as this file can write them there.",
            };
            // (what would give it one: spelled out where it can be)
            let how = match &h.with_use_lines {
                Some(with) => {
                    let uses: Vec<String> = with.uses.iter().map(|u| format!("`{u}`")).collect();
                    let passed_on: String = (with.made_from.iter().filter(|u| u.named != u.declares))
                        .map(|u| format!(" (This file cannot name `{0}`. `{1}` passes on the definitions of `{0}` that the line names.)", crate::names::shown(&u.declares), with.own_scope.written(&u.named)))
                        .collect();
                    // (what the line needs is said of the modules that declare the definitions: where another stands for one, the
                    // session has looked at both, and the words would deny what was just said)
                    let tried = match passed_on.is_empty() {
                        true => format!("that: it needs {} to be `pub`, in a module that this file can name", names(&nameless_here)),
                        false => "these lines".to_string(),
                    };
                    format!(
                        "With {} added to the file's header, the line under this declaration's signature could read `{}`.{passed_on} antt has not tried {tried}. (A `use` line that cannot be written stops the check of the whole file: if in doubt, add one at a time.)",
                        uses.join(" and "),
                        with.line,
                    )
                }
                None => {
                    const WHERE: &str = "where such a line can be written: the definition must be `pub`, and its module one that this file can name.";
                    let mut how: Vec<String> = (h.no_use_line.iter().map(|s| format!("{s}."))).collect();
                    match h.no_use_line.len() {
                        0 => how.push(format!("A `use` line that brings the definition itself in from its own module gives it one, {WHERE}")),
                        n if n < nameless_here.len() => how.push(format!("Each of the others gets one from a `use` line that brings the definition itself in from its own module, {WHERE}")),
                        _ => {}
                    }
                    if !h.no_use_line.is_empty() && (barred.is_empty() || lists_them) {
                        how.insert(0, format!("{BY_ANOTHER_NAME}."));
                    }
                    how.join(" ")
                }
            };
            format!(
                "No line is given: antt knows no name that this declaration's `unfolding` line may write for {}. {how}{others}",
                names(&nameless_here)
            )
        }
    };
    let until = match &h.line {
        Some(_) => " until the line is written",
        None => "",
    };
    // (said where a run that was not admitted has no line to show)
    let no_line = match (&h.line, h.runs) {
        (None, 1..) => format!(" {as_written}"),
        _ => String::new(),
    };
    let abbreviation = match h.of_an_abbreviation {
        true => {
            " This declaration is an `abbrev`: with a line it unfolds only where all that the line names does, for whoever uses it."
        }
        false => "",
    };
    let led_to = match h.leads_to.is_empty() {
        true => String::new(),
        false => {
            let names: Vec<String> = (h.asks_still.iter().chain(&h.leads_to))
                .map(|a| a.written_as.clone().unwrap_or_else(|| whole_name(a)))
                .collect();
            let mut all = h.asks_still.iter().chain(&h.leads_to);
            let through = match all.any(|a| a.written_as.is_none()) {
                true => {
                    " A name from a private module can be written only by the path of a module that passes it on as `unfoldable pub`."
                }
                false => "",
            };
            format!(
                " If this declaration is to compute all the way through them, add these names to that `unfolding` line too: `{}`. antt has not tried that, and fewer may do.{through}",
                names.join(" ")
            )
        }
    };
    match &h.outcome {
        HelpOutcome::Admitted => format!(
            "{tried} was admitted by the kernel. {had} {WHY} Nothing of the trial is kept: the declaration stays refused{until}. Added: {}. These suffice; fewer may do. {as_written}{abbreviation}",
            all(&h.added)
        ),
        HelpOutcome::HolesLeft => format!(
            "{tried} was not refused: it has holes, as the text has. {had} {WHY} Nothing of the trial is kept. Added: {}. {as_written}{abbreviation}",
            all(&h.added)
        ),
        HelpOutcome::StillRefused => {
            let still = match h.asks_still.len() {
                0 => String::new(),
                _ => format!(
                    " That run's refusal may wait on {}. That was not tried, or not to its end: antt makes {TRIAL_RUNS} trial runs at most, and none once they have taken a fifth of the steps that one task may take; past {TRIALS_OF_A_TACTIC} steps, if a tactic has refused again, it makes three more at most, and short ones.",
                    all(&h.asks_still)
                ),
            };
            let no_more = still.is_empty() && led_to.is_empty() && shut.is_empty();
            if let (Some(line), true, true) = (&h.line, h.refused_alike, no_more) {
                return format!(
                    "{tried} was refused in the same words. It had the line `{line}`, which may be needed all the same."
                );
            }
            // (The same words are not said twice: they stand in the error that this note stands under. Nor a long refusal for a few words' difference.
            // A refusal that is quoted comes last, after what may be done.)
            let (alike, quoted) = match (&h.refusal, &h.apart_at) {
                (Some(_), _) if h.refused_alike => (
                    ", in the words of the declaration's own refusal. So antt cannot tell whether what was added brought it further".to_string(),
                    String::new(),
                ),
                (Some(_), Some((own, run))) => (
                    format!(", in the words of the declaration's own refusal but at one place: for \"{own}\" it has \"{run}\""),
                    String::new(),
                ),
                // (to write the line shows the whole of it)
                (Some(words), None) if h.found_no_proof && h.line.is_some() => (
                    String::new(),
                    format!(" That run's refusal: {}.", summary(words)),
                ),
                (Some(words), None) => (
                    String::new(),
                    format!(" That run's refusal: {}.", abridged(words)),
                ),
                (None, _) => (String::new(), String::new()),
            };
            format!(
                "{tried} was refused too{alike}. {had} {WHY}{still}{led_to}{shut}{no_line}{quoted}"
            )
        }
        // (antt cannot tell whether the laws would make the two sides equal. So what is certain comes first: they may just be different.)
        HelpOutcome::MayNot if h.two_sides_wait_on_native_operations_alone() => format!(
            "the two sides may simply be different. If they should be equal, what stands between them may be {}. {}.",
            as_declared(&native).replace("), `", ") or `"),
            at_natives("Then")
        ),
        HelpOutcome::MayNot => format!(
            "where a refusal may wait on definitions that do not unfold, antt runs the declaration again with them unfolded, to see whether that is all it needs. Here it could not.{shut}"
        ),
        HelpOutcome::NotKnown(why) => {
            format!("{tried} came to no verdict: {why}. {had} {WHY}{led_to}{shut}{no_line}")
        }
    }
}

// ------------------------------------------------------------------------------ text

/// The goal as it is printed after its `FILE:L:C: goal ?x in …` line: the context one
/// binder per line (indented four), then `given`, `boundary`, `⊢` and the probe. Without [`lines_beside_the_context`], which a host asks for.
pub fn goal_text(g: &Goal) -> String {
    goal_text_in(g, &TextRoom::default())
}

/// [`goal_text`] with [`lines_beside_the_context`], as `antt check` prints it. They are not repeated where `before`, the goal printed last, has the same.
pub fn goal_text_after(g: &Goal, before: Option<&Goal>) -> String {
    let mut beside = lines_beside_the_context(g);
    if before.is_some_and(|b| beside.len() > 1 && lines_beside_the_context(b) == beside) {
        beside = vec!["(opened names and fields as in the goal above)".to_string()];
    }
    goal_text_with(g, &TextRoom::default(), beside)
}

/// [`goal_text`] for a host that chooses how much of a long text is shown ([`TextRoom`]).
pub fn goal_text_in(g: &Goal, room: &TextRoom<'_>) -> String {
    goal_text_with(g, room, Vec::new())
}

fn goal_text_with(g: &Goal, room: &TextRoom<'_>, beside: Vec<String>) -> String {
    let mut out = String::new();
    for line in context_lines_with(g, room, beside) {
        out.push_str("    ");
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str("  ⊢ ");
    out.push_str(&goal_type_text_in(g, 4, room));
    out.push_str(&line_of_names(g, &out, 4));
    out.push('\n');
    if let Some(p) = &g.probe {
        if let Some(e) = &p.error {
            out.push_str("  the term in the hole does not fit: ");
            out.push_str(&abridged(e).replace('\n', "\n  "));
            out.push('\n');
            let outside = |it: &Refusal| it.span.start < g.span.start || g.span.end < it.span.end;
            if p.refusal.as_ref().is_some_and(outside) {
                out.push_str("  (that refusal stands outside the hole, and has the names of its own place)\n");
            }
        } else if let Some(u) = &p.unchecked {
            out.push_str("  the term in the hole is not refused; ");
            out.push_str(&abridged(u));
            out.push('\n');
        }
    }
    if !g.waiting.is_empty() {
        // (each different text once, with how many places have it)
        let mut texts: Vec<(&str, usize)> = Vec::new();
        for w in &g.waiting {
            match texts.iter_mut().find(|t| t.0 == w.text) {
                Some(t) => t.1 += 1,
                None => texts.push((&w.text, 1)),
            }
        }
        let shown: Vec<String> = (texts.iter().take(WAITING_SHOWN))
            .map(|(text, places)| match places {
                1 => format!("`{text}`"),
                n => format!("`{text}` ({n} places)"),
            })
            .collect();
        let more = match texts.len().saturating_sub(WAITING_SHOWN) {
            0 => String::new(),
            n => format!(", and {n} more (antt's JSON report has them all, under `waiting`)"),
        };
        out.push_str(&format!(
            "  accepted for now, checked again when this hole is filled: {}{more}\n",
            shown.join(", ")
        ));
    }
    for line in blanks_that_wait(g) {
        out.push_str(&format!("  {line}\n"));
    }
    // (What is cut is of no more use in lines. Nor is what would take more lines than an aside may.)
    let stays = |line: &str| line.len() > as_an_aside(BY_SHAPE).bytes || line.contains("…[cut");
    let lines = out.split('\n').map(|line| match stays(line) {
        true => line.to_string(),
        false => filled(line),
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// A line for each of [`Goal::decides`]. The parts of one term, which one edit decides, share a line.
pub(crate) fn blanks_that_wait(g: &Goal) -> Vec<String> {
    let one_edit = |a: &Obligation, b: &Obligation| {
        let edits = |o: &'_ Obligation| -> Vec<(String, Span)> {
            (o.decided_by.iter().map(|e| (e.edit.clone(), e.at))).collect()
        };
        !a.decided_by.is_empty() && edits(a) == edits(b) && a.note == b.note
    };
    let mut lines: Vec<(&Obligation, Vec<&str>)> = Vec::new();
    for blank in &g.decides {
        match lines.iter_mut().find(|(first, _)| one_edit(first, blank)) {
            Some((_, more)) => more.push(&blank.id),
            None => lines.push((blank, Vec::new())),
        }
    }
    let line = |(first, more): &(&Obligation, Vec<&str>)| {
        let more = match more.is_empty() {
            true => String::new(),
            false => format!(", and more of the same term ({})", more.join(", ")),
        };
        let (what, id) = (&first.origin.describe, &first.id);
        let short = |c: &&ConstraintRef| {
            c.kind == ConstraintKind::Value && c.lhs.len() + c.rhs.len() <= BRIEF_SPAN * 2
        };
        let so = (first.constraints.iter().find(short)).map_or(String::new(), |c| {
            let (lhs, rhs) = (&c.lhs, &c.rhs);
            let whose = match c.under_other_binders {
                true => " (in the names of the place that compares them)",
                false => "",
            };
            format!(", for `{lhs}` to be `{rhs}`{whose}")
        });
        format!("waits for this hole: {what} ({id}){more}{so}")
    };
    lines.iter().map(line).collect()
}

/// How many of a goal's [`Goal::shows`] the printed goal tells of.
const HOLES_SHOWN: usize = 5;

/// The lines that `antt check` prints under a goal's text ([`goal_text`]) where the goal shows other holes ([`Goal::shows`]): `  here ?0 is the hole at F:19:12`,
/// `  here ?2 is the hole ?vc at F:31:48`. `at`: a place as the caller writes places. Empty where it shows none.
pub fn holes_shown_text(g: &Goal, at: impl Fn(Span) -> String) -> String {
    let mut out: String = (g.shows.iter().take(HOLES_SHOWN))
        .map(|h| {
            let named = h.name.as_ref().map_or(String::new(), |n| format!(" ?{n}"));
            format!("  here ?{} is the hole{named} at {}\n", h.number, at(h.at))
        })
        .collect();
    if let Some(more @ 1..) = g.shows.len().checked_sub(HOLES_SHOWN) {
        out.push_str(&format!(
            "  and {more} more (antt's JSON report has them all, under `shows`)\n"
        ));
    }
    out
}

impl Goal {
    /// The numbers of the metavariables that the terms which antt printed for this goal show: its context's types and values, what is assumed, its type in each form, its
    /// boundary, and what is said of its normal form and of its probe. Not its names, and not what is quoted from the source ([`Goal::waiting`]), where `?1` is a written blank.
    pub(crate) fn metavariables_shown(&self) -> crate::hash::Set<u32> {
        let mut shown = crate::hash::Set::default();
        (self.prints()).for_each(|text| metavariables_shown(text, &mut shown));
        shown
    }

    /// The texts that [`Self::metavariables_shown`] reads.
    pub(crate) fn prints(&self) -> impl Iterator<Item = &str> {
        let lines =
            (self.context.iter().chain(&self.opened)).flat_map(|e| e.ty.iter().chain(&e.value));
        let fields = self.records.iter().flat_map(|r| &r.fields).map(|f| &f.ty);
        let faces = self.boundary.iter().flat_map(|f| &f.term);
        let probe = (self.probe.iter()).flat_map(|p| p.error.iter().chain(&p.unchecked));
        let forms = lines.chain(fields).chain(&self.goal).chain(faces);
        (forms.flat_map(Shown::forms).chain(&self.cofibration))
            .chain(self.context.iter().filter_map(stated_if_it_fits))
            .chain(&self.computed)
            .chain(&self.normal_note)
            .chain(probe)
            .map(String::as_str)
    }
}

impl Shown {
    fn forms(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.glued).chain(&self.normal)
    }
}

impl Obligation {
    /// The terms that antt printed for it.
    pub(crate) fn prints(&self) -> impl Iterator<Item = &str> {
        let types = std::iter::once(&self.ty).chain(self.decided_by.iter().map(|e| &e.slot_type));
        let tried = self.constraints.iter().flat_map(|c| [&c.lhs, &c.rhs]);
        (types.flat_map(Shown::forms).chain(tried).chain(&self.note)).map(String::as_str)
    }
}

/// Of the `use` lines `lines`, what the prints `texts` need: those of their names that the prints show, bare or as an operator's part.
pub fn lines_needed<'t>(
    lines: &[crate::message::Import],
    texts: impl Iterator<Item = &'t str>,
) -> Vec<crate::message::Import> {
    lines_shown(lines, texts, true)
}

/// [`lines_needed`]. Unless `every_part`, one part that is shown is enough to count an operator.
fn lines_shown<'t>(
    lines: &[crate::message::Import],
    texts: impl Iterator<Item = &'t str>,
    every_part: bool,
) -> Vec<crate::message::Import> {
    use crate::message::Import;
    let apart = |c: char| c.is_whitespace() || "(){}⦃⦄,;".contains(c);
    // (a sentence quotes in backticks, and a name may hold one)
    let words = (texts.flat_map(|text| text.split(apart)))
        .flat_map(|word| word.split('`').chain([word, word.trim_matches('`')]));
    let words = words.map(|it| crate::names::spelled(antt_text::show::first_name(it)));
    let words: crate::hash::TextSet<_> = words.collect();
    let shown = |name: &&String| {
        let name = name.rsplit('.').next().unwrap_or(name);
        let mut parts = antt_text::atoms::atoms(name).map(|part| words.contains(part));
        words.contains(name)
            || match every_part {
                true => parts.all(|shown| shown),
                false => parts.any(|shown| shown),
            }
    };
    let needed = |line: &Import| Import {
        names: line.names.iter().filter(shown).cloned().collect(),
        ..line.clone()
    };
    let needed = lines.iter().map(needed);
    needed.filter(|line| !line.names.is_empty()).collect()
}

/// The lines that [`goal_text_after`] would put under `goals`, gathered: if with all of them in the header each goal still reads as it is meant. `None`: two goals mean two things by one word, or one shows a part of another's operator.
pub fn lines_for_all(goals: &[&Goal]) -> Option<Vec<crate::message::Import>> {
    use crate::message::Import;
    let shown: Vec<String> = goals.iter().map(|g| goal_text_after(g, None)).collect();
    let names = |lines: &[Import], k: usize, every_part: bool| {
        let lines = lines_shown(lines, std::iter::once(&*shown[k]), every_part).into_iter();
        (lines.flat_map(|line| {
            line.names
                .into_iter()
                .map(move |name| (line.path.clone(), name))
        }))
        .collect::<std::collections::BTreeSet<_>>()
    };
    let mut all: Vec<Import> = Vec::new();
    for (k, g) in goals.iter().enumerate() {
        for line in lines_needed(&g.uses, std::iter::once(&*shown[k])) {
            match all.iter_mut().find(|known| known.path == line.path) {
                Some(known) => known.names.extend(line.names),
                None => all.push(line),
            }
        }
    }
    all.sort_by(|a, b| a.path.cmp(&b.path));
    for line in &mut all {
        line.names.sort();
        line.names.dedup();
    }
    let alike = |(k, g): (usize, &&Goal)| names(&all, k, false) == names(&g.uses, k, true);
    goals.iter().enumerate().all(alike).then_some(all)
}

/// The line under `shown`, a text of `g`, on the `use` lines that it needs: after a line break, `columns` in. Empty if it needs none.
pub fn line_of_names(g: &Goal, shown: &str, columns: usize) -> String {
    match lines_needed(&g.uses, std::iter::once(shown)) {
        lines if lines.is_empty() => String::new(),
        lines => format!("\n{:columns$}({})", "", to_paste(&lines)),
    }
}

/// What stands under prints that suppose the `use` lines `lines`.
pub fn to_paste(lines: &[crate::message::Import]) -> String {
    let lines: Vec<String> = lines.iter().map(crate::names::use_line).collect();
    format!("{TO_PASTE}{}", lines.join("; "))
}

const TO_PASTE: &str = "to paste this, add: ";

/// What to do about operations of native extensions that do not unfold, for a refusal and for the note of the unfolding help: what follows "… does not
/// unfold here: ". `operations`: their whole names, `Prim.Native.Nat.◌+◌`. The line to write comes first, since readers cut long lines. It is said
/// only if the rule set has clauses of one of the operations. The names are those of `lib/native` and of the extension's own module;
/// `the_advice_at_a_native_operation_is_what_the_library_runs` (`crates/antt/tests/fixture_gate.rs`) runs the lines.
pub(crate) fn native_operations<'a>(operations: impl IntoIterator<Item = &'a str>) -> String {
    native_laws_in_words(&native_laws(operations)).to_string()
}

/// Whether `whole` lies in a native extension's module, and is none of the theorems that `omega` writes into its proofs.
pub(crate) fn may_be_a_native_operation(whole: &str) -> bool {
    whole.starts_with(crate::session::NATIVE_MODULE_PREFIX) && !whole.starts_with(ARITH)
}

/// The advice where two sides may differ only in proofs that `omega` wrote.
pub(crate) const DIFFER_IN_PROOFS: &str = "differ only in proofs that `omega` found (each call gives its own term): take the proof as an argument, or join the proofs, by `grind le_prop` or as in `ap f (le_prop _ _)`, with `from native.Bridge use le_prop`; for equations, `ℕ_set _ _ _ _` of `native.Nat`";

/// How a definition that no line can name may unfold all the same.
pub(crate) const BY_ANOTHER_NAME: &str = "A library may open such definitions by another name: a list `pub unfolding K = …`, or an `unfoldable` definition whose own line names them, as `computes` of `native.Int`";

/// How the names of the theorems in `omega`'s proofs begin.
pub(crate) const ARITH: &str = "Prim.Native.Nat.Arith.";

/// Whether `whole` names an operation on native numbers whose laws `omega` knows. (A power it reads at a numeral's base alone, and `/` and `%` at a numeral's divisor.)
pub(crate) fn omega_reads(whole: &str) -> bool {
    let name = whole.strip_prefix("Prim.Native.Nat.");
    name.is_some_and(|it| ["◌+◌", "◌-◌", "◌*◌", "min", "max"].contains(&it))
}

/// Which laws [`native_operations`] speaks of, as a datum of a message.
pub(crate) fn native_laws<'a>(
    operations: impl IntoIterator<Item = &'a str>,
) -> crate::matter::reason::NativeLaws {
    use crate::matter::reason::NativeLaws;
    /// what `unary_clauses` has clauses of
    const COVERED: [&str; 6] = ["◌+◌", "◌-◌", "◌*◌", "◌^◌", "min", "max"];
    let (mut covered, mut of_the_numbers) = (false, false);
    for name in operations {
        if let Some(name) = name.strip_prefix("Prim.Native.Nat.") {
            of_the_numbers = true;
            covered |= COVERED.contains(&name);
        }
    }
    match (covered, of_the_numbers) {
        (true, _) => NativeLaws::UnaryClauses,
        (false, true) => NativeLaws::OfTheNumbers,
        (false, false) => NativeLaws::OfItsModule,
    }
}

/// [`native_operations`]'s words for each.
pub(crate) fn native_laws_in_words(laws: &crate::matter::reason::NativeLaws) -> &'static str {
    use crate::matter::reason::NativeLaws;
    match laws {
        NativeLaws::UnaryClauses => {
            "write `simp unary_clauses at h` to rewrite the type of a term `h`, or `simp unary_clauses t` to rewrite the goal for `t` to prove, with `from native.Numerals use unary_clauses`. A native operation computes only at literals. That set serves `a + suc n`. For `0 + n` and `suc a + n` put `zero-add` and `suc-add` of `native.Nat` beside it, `simp (unary_clauses, zero-add, suc-add) t`, or rewrite by an equation that `omega` proves"
        }
        NativeLaws::OfTheNumbers => {
            "a native operation computes only at literals. Rewrite by its laws: the modules below `Prim.Native.Nat` state the clauses of the operations (`use Prim.Native.Nat.compare`, then `compare.suc-suc`; likewise `div` and `mod`; `bit_and-bitwise`, `shift_right-div` and their kin stand in `Prim.Native.Nat` itself), and the library `native` proves more (`native.Nat` and the modules beside it)"
        }
        NativeLaws::OfItsModule => {
            "a native operation computes only at literals. Rewrite by the laws that its own module and the modules below it state"
        }
    }
}

/// How many different texts of a goal's [`Goal::waiting`] the printed goal shows.
pub(crate) const WAITING_SHOWN: usize = 5;

/// How a goal's [`Goal::normal_note`] begins where the normal form was computed and reads as the type itself, which still shows a call: what
/// follows says what that call waits for.
pub(crate) const READS_THE_SAME: &str = "the normal form reads as the type does: ";

/// The room of a goal's display by shape ([`Goal::by_shape`]). Authors' sessions cut the lines of a check, and `antt check` sets a
/// goal's lines four columns in, which at the line of the `⊢` are six bytes: with those a line has 190 bytes at most, which is what Rattle's gate counts by. A display takes no more bytes than `antt check` shows of one text ([`WHOLE_IN_TEXT`]): a longer type is shown equally far down
/// each branch. One with too many lines is filled, if it fits the room so, and else shown likewise.
pub const BY_SHAPE: antt_text::show::Room = antt_text::show::Room {
    lines: 400,
    width: 190 - 6,
    bytes: WHOLE_IN_TEXT,
};

/// The room of a goal's stated type under its computed form ([`Goal::stated_lines`]): [`BY_SHAPE`]'s, less the two columns that those lines stand further in.
pub const UNDER_A_COMPUTED_FORM: antt_text::show::Room = antt_text::show::Room {
    width: BY_SHAPE.width - 2,
    ..BY_SHAPE
};

/// The most lines that a value, or a normal form beside a stated type that says it all, is filled over: more would push the goals after it out of what a reader
/// takes in. Of a longer one the text has the beginning ([`aside_in_text`]).
pub const LINES_OF_AN_ASIDE: usize = 24;

const fn as_an_aside(room: antt_text::show::Room) -> antt_text::show::Room {
    antt_text::show::Room {
        lines: LINES_OF_AN_ASIDE,
        bytes: LINES_OF_AN_ASIDE * 190,
        ..room
    }
}

/// The room of a goal's normal form ([`Goal::unfolded_lines`]), by whether the goal has a computed form: that is not shown whole then, and the normal form stands in for it.
pub(crate) const fn room_of_a_normal_form(a_computed_form: bool) -> antt_text::show::Room {
    match a_computed_form {
        true => UNDER_A_COMPUTED_FORM,
        false => as_an_aside(UNDER_A_COMPUTED_FORM),
    }
}

/// The room in which a text of a goal's record is filled over lines, and how many bytes stand before the text on its first line and after it on its last.
pub(crate) type Around = (antt_text::show::Room, (usize, usize));

fn is_too_wide(text: Option<&Shown>, (room, (lead, tail)): Around) -> bool {
    text.is_some_and(|text| lead + text.glued.len() + tail > room.width)
}

/// [`is_too_wide`], and not too long for the room.
fn is_to_be_filled(text: Option<&Shown>, around: Around) -> bool {
    is_too_wide(text, around) && text.is_some_and(|text| text.glued.len() <= around.0.bytes)
}

/// Around a hypothesis's type: the name with ` : `, and the entry's note in brackets. Under a value, `: ` stands two columns in.
pub(crate) fn around_a_hypothesis(e: &Entry) -> Around {
    let note = e.note.as_ref().map_or(0, |n| n.len() + "  ()".len());
    match e.value {
        None => {
            let lead = crate::names::written(&e.name).len() + " : ".len();
            (BY_SHAPE, (lead, note))
        }
        Some(_) => (UNDER_A_COMPUTED_FORM, (": ".len(), note)),
    }
}

/// Around a hypothesis's value: the name with ` ≔ `.
pub(crate) fn around_a_value(e: &Entry) -> Around {
    let lead = crate::names::written(&e.name).len() + " ≔ ".len();
    (as_an_aside(BY_SHAPE), (lead, 0))
}

/// Around a face's value: what stands before it on the boundary's first line.
pub(crate) fn around_a_face(f: &Face) -> Around {
    let lead = "boundary ".len() + f.face.len() + " ↦ ".len();
    (as_an_aside(UNDER_A_COMPUTED_FORM), (lead, 0))
}

/// Whether the type of `e` is too wide for its line, so that it is to be filled over lines.
pub(crate) fn hypothesis_is_wide(e: &Entry) -> bool {
    is_too_wide(e.ty.as_ref(), around_a_hypothesis(e))
}

/// [`hypothesis_is_wide`], were the type `more` bytes longer.
pub(crate) fn would_be_wide(e: &Entry, more: usize) -> bool {
    let (room, (lead, tail)) = around_a_hypothesis(e);
    is_too_wide(e.ty.as_ref(), (room, (lead, tail + more)))
}

/// Whether the value of `e` is to be filled over lines.
pub(crate) fn value_is_wide(e: &Entry) -> bool {
    is_to_be_filled(e.value.as_ref(), around_a_value(e))
}

/// Whether the value at the face `f` is to be filled over lines.
pub(crate) fn face_is_wide(f: &Face) -> bool {
    is_to_be_filled(f.term.as_ref(), around_a_face(f))
}

/// Whether a normal form of so many bytes is too wide to stand on one line, as `(unfolded: …)`.
pub(crate) fn unfolded_is_wide(bytes: usize) -> bool {
    bytes + "(unfolded: )".len() > BY_SHAPE.width
}

/// Whether a stated type of so many bytes is too wide to stand on one line under the computed form, as `(computed from: …)`.
pub(crate) fn stated_is_wide(bytes: usize) -> bool {
    bytes + "(computed from: )".len() > BY_SHAPE.width
}

/// A goal whose stated and computed forms take no more bytes than this together is printed on one line.
pub const ONE_LINE: usize = 160;

/// How many bytes of the type as it is stated are shown under its display by shape.
const STATED_UNDER_A_SHAPE: usize = 169;

/// The goal's type without the turnstile, or why the hole is unreachable.
///
/// On one line: the type as it is stated; then its computed form, if it has one ([`Goal::computed`]), or else its normal form, if that differs (under it, if the line would be too wide: [`Goal::unfolded_lines`]); then
/// what [`Goal::normal_note`] says: why no normal form was computed, or what a call waits for. If the stated and the computed form do not fit a line of [`BY_SHAPE`]'s width
/// together, each has a line, the computed form first and the stated type whole under it, and so has what is said after them.
///
/// On several lines where the goal has a display by shape ([`Goal::by_shape`]): that display, or in its place the form that it is made of on one line, if the display leaves
/// something out or does not fit a host's smaller room, and that form leaves nothing out and fits (rare, since such a display holds the form filled where that fits); the type as it is stated, cut short, if the display is of the computed form; and, if anything is left out, where more is to be had. Each line after the first is set four columns in, to stand under the first behind `  ⊢ `.
///
/// With a computed form that is not shown whole, on one line or on several: the type as it is stated, whole if the room holds it, and on a line of its own the normal form, if that
/// is whole and the room holds it too.
///
/// Under any of these, where a name in it has a mark (`x@1`, `_@0`), or an item stands in one (`‹private lib.M.f›`): a line that says what the mark is and, for a hidden name, how to get on.
/// So too for an item in a mark that the context's lines show, and for the constant of an `unfold … in`.
pub fn goal_type_text(g: &Goal) -> String {
    goal_type_text_behind(g, 4)
}

/// [`goal_type_text`] for a caller that writes `columns` columns before it: each line after the first is set so far in.
pub fn goal_type_text_behind(g: &Goal, columns: usize) -> String {
    goal_type_text_in(g, columns, &TextRoom::default())
}

/// [`goal_type_text_behind`] for a host that chooses how much of a long text is shown ([`TextRoom`]).
pub fn goal_type_text_in(g: &Goal, columns: usize, room: &TextRoom<'_>) -> String {
    let mut out = goal_type_forms(g, columns, room);
    // ("It reads back, or says that it does not")
    let marks = marks_in(&out);
    let beside = marks_in(&context_lines_in(g, room).join("\n"));
    let below = marks_in(&blanks_that_wait(g).join("\n"));
    let lines = [
        (marks.hidden, A_HIDDEN_NAME),
        (marks.field, A_FIELD_BY_ITS_LABEL),
        // (the marks of the computed form have each been told of by name: [`what_cannot_be_written`])
        (
            beside.item
                || (marks.item
                    && (g.by_shape.as_ref()).is_none_or(|laid| laid.in_marks.is_empty())),
            AN_ITEM_IN_A_MARK,
        ),
        (marks.form || beside.form || below.form, A_FORMS_CONSTANT),
        (g.left_blank, A_FORM_LEFT_BLANK),
        (marks.folded || beside.folded, ARGUMENTS_IN_A_MARK),
    ];
    for (_, line) in lines.iter().filter(|(there, _)| *there) {
        out.push_str(&format!("\n{:columns$}({line})", ""));
    }
    out
}

/// Under a goal's type that holds `x@1` (docs/elaborator/s7-report-and-formatter.md, "`x@k`").
pub(crate) const A_HIDDEN_NAME: &str = "`x@k` is the `x` behind `k` nearer names of that spelling, such as a record type's label. A form that holds it does not paste back. If that `x` is a variable of yours, rename it. Otherwise name a term that holds it just outside what hides it, `let m = p x in …`, or give the label another binder, `x as y : A`";

/// Under a goal's type that holds `_@0`.
pub(crate) const A_FIELD_BY_ITS_LABEL: &str = "`_@0` is a field meant by its label, `_`. The surface language has no spelling for it, so a form that holds it does not paste back";

/// Under a goal's type of which some form holds an item in a mark, where the goal has no computed form whose marks are told of by name ([`what_cannot_be_written`]). It speaks
/// of a form, as the two above do: another form of the same goal may hold no mark, and paste back.
pub(crate) const AN_ITEM_IN_A_MARK: &str = "`‹private …›`, `‹out of reach …›` and `‹where-bound …›` mark an item that antt has no text for here, so a form that holds one does not paste back. Put `_` for the term that holds the mark: antt fills it in if it can infer it";

/// Under a goal whose type or context shows `‹g..›`.
const ARGUMENTS_IN_A_MARK: &str = "`‹..›` stands for arguments that are left out, and `‹x..›` for such with fields of `x`; a text that shows one does not paste back";

/// Under a goal whose type or context shows `x.@unfold-1` (`elab/unfold.rs`).
pub(crate) const A_FORMS_CONSTANT: &str = "A name such as `x.@unfold-1` is the constant that an `unfold … in` stands for. No text can write that name, so a print that holds one does not paste back: write `_` for the name and its arguments, which serves where antt can infer them. To name the constant, move the term under that `unfold … in` into a definition of its own, with an `unfolding` line";

/// Under a goal with [`Goal::left_blank`].
pub(crate) const A_FORM_LEFT_BLANK: &str = "`_` is a proof that an `unfold … in` gives. No text can write its name, and two `_` may be different proofs. It pastes back where antt can infer it";

/// How the mark begins for an item that antt found no way to write (`antt_text::show::Spelling::OutOfReach`).
const OUT_OF_REACH: &str = "‹out of reach ";

/// Which marks on names a print holds ([`marks_in`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Marks {
    /// one from 1 on, `x@1`: a name that a nearer one hides
    pub hidden: bool,
    /// the mark 0, `_@0`: a field whose label, bare, would be read as something else
    pub field: bool,
    /// an item in a mark of its own, `‹private lib.M.f›`: no text for it was found
    pub item: bool,
    /// the constant that an `unfold … in` stands for, `x.@unfold-1`, which has no mark
    pub form: bool,
    /// arguments in one mark, `‹g..›` ([`crate::session::CheckOptions::folds`])
    pub folded: bool,
}

/// What `antt type` says beside its print `text`, if it shows the constant of an `unfold … in`, as a goal does. (`antt nf` asks too. No print of its is known to show one.)
pub fn line_on_a_forms_constant(text: &str) -> Option<&'static str> {
    marks_in(text).form.then_some(A_FORMS_CONSTANT)
}

/// The marks on names in `text`, a print in surface syntax. A mark is what the surface lexer refuses as one (`token.rs`, "a name with a mark"): an `@` right behind a
/// name, with a number right behind it. A mark for an item begins with one of three words behind `‹`. Nothing in a quoted text or in an escaped atom, `«a@1»`, is one.
pub(crate) fn marks_in(text: &str) -> Marks {
    use antt_text::atoms::{ESCAPE_CLOSE, ESCAPE_OPEN};
    use antt_text::names::Made;
    let mut marks = Marks::default();
    let (mut at, mut before) = (0, ' ');
    while let Some(c) = text[at..].chars().next() {
        let rest = &text[at..];
        // (a quoted text or an escaped atom that a display has cut short runs to its line's end)
        let line = || rest.find('\n').unwrap_or(rest.len());
        let len = match c {
            '"' => antt_text::quoted::scan(rest).map_or_else(|_| line(), |(len, _)| len),
            ESCAPE_OPEN => {
                let line = line();
                (rest[..line].find(ESCAPE_CLOSE)).map_or(line, |i| i + ESCAPE_CLOSE.len_utf8())
            }
            // (`‹` may stand in a name: a mark begins a name, and is closed on its line)
            '‹' if !crate::token::is_name_char(before)
                && ["‹private ", OUT_OF_REACH, "‹where-bound "]
                    .iter()
                    .any(|mark| rest.starts_with(mark))
                && rest[..line()].contains('›') =>
            {
                marks.item = true;
                c.len_utf8()
            }
            '‹' if !crate::token::is_name_char(before)
                && (rest[..line()].split_inclusive('›').next()).is_some_and(|mark| {
                    mark.ends_with(antt_text::show::ENDS_A_FOLD) && !mark.contains(' ')
                }) =>
            {
                marks.folded = true;
                c.len_utf8()
            }
            '@' if crate::token::is_name_char(before) || before == ESCAPE_CLOSE => {
                let number = rest[1..].bytes().take_while(u8::is_ascii_digit).count();
                match &rest[1..1 + number] {
                    "" => {}
                    "0" => marks.field = true,
                    _ => marks.hidden = true,
                }
                1 + number
            }
            '.' if matches!(Made::at_the_start_of(&rest[1..]), Some((Made::Form(_), _))) => {
                marks.form = true;
                1
            }
            c => c.len_utf8(),
        };
        at += len;
        before = text[..at].chars().next_back().unwrap_or(' ');
    }
    marks
}

/// How much of a goal's texts is shown where the goal is printed as text, and what the reader is pointed to for the rest. `antt check` goes by
/// [`TextRoom::default`]. A host that prints goals for readers of its own may choose: it holds the record, with up to [`GOAL_CAP`] bytes of each text, so it can
/// show one goal whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextRoom<'a> {
    /// A text of at most so many bytes is shown whole. Meant to be [`WHOLE_IN_TEXT`] or more. Where no text of a record is longer than that, a text may leave out an implicit
    /// argument that a variable's own line tells. So in a smaller room the line that tells may be cut, and two texts that differ may read alike.
    pub whole: usize,
    /// What has the whole of a text that is cut, as the cut line is to name it. `None`: the line says nothing of it, for a host that tells its readers in words of
    /// its own what they can do.
    pub elsewhere: Option<&'a str>,
}

impl Default for TextRoom<'_> {
    /// [`WHOLE_IN_TEXT`], and `antt report`.
    fn default() -> Self {
        TextRoom {
            whole: WHOLE_IN_TEXT,
            elsewhere: Some("`antt report`"),
        }
    }
}

/// A text of a goal's record as it is shown in `room`: whole, if it has at most [`TextRoom::whole`] bytes. Else its first [`SHOWN_CAP`] bytes (or as many as a
/// whole text may have, if that is fewer), and behind them how long it is and where the whole is to be had.
pub fn in_text<'t>(text: &'t str, room: &TextRoom<'_>) -> std::borrow::Cow<'t, str> {
    let TextRoom { whole, elsewhere } = *room;
    if text.len() <= whole {
        return text.into();
    }
    let mut cut = SHOWN_CAP.min(whole);
    let first = cut;
    while !text.is_char_boundary(cut) {
        cut -= 1;
    }
    // (a text that its printer stopped holds the first [`GOAL_CAP`] bytes of a longer one)
    let (bytes, has) = match text.ends_with(antt_text::print::CUT_MARKER) {
        true => (
            format!("more than {GOAL_CAP}"),
            format!("the first {GOAL_CAP}"),
        ),
        false => (text.len().to_string(), "all of it".to_string()),
    };
    let rest = elsewhere.map_or(String::new(), |it| format!("; {it} has {has}"));
    format!(
        "{}…[cut: the first {first} of {bytes} bytes are shown{rest}]",
        &text[..cut]
    )
    .into()
}

/// Whether `text`, a text of a goal's record, leaves nothing out and has at most `bytes` bytes.
pub(crate) fn is_whole_within(text: &str, bytes: usize) -> bool {
    // (a text that [`capped`] has cut is longer than the cap, by its marker)
    text.len() <= bytes.min(GOAL_CAP)
        && !text.ends_with(antt_text::print::CUT_MARKER)
        && !text.contains(antt_text::show::NOT_REACHED)
}

/// The normal form of `t`, to show under a computed form that is not shown whole, if it leaves nothing out and fits in what the stated type leaves of the room. So a goal's
/// type takes the room of two texts at most.
fn unfolded_whole<'t>(t: &'t Shown, room: &TextRoom<'_>) -> Option<&'t str> {
    let stated = match is_whole_within(&t.glued, room.whole) {
        true => t.glued.len(),
        // (the most that is shown of a text that is cut: [`in_text`])
        false => SHOWN_CAP.min(room.whole),
    };
    (t.normal.as_deref()).filter(|normal| is_whole_within(normal, room.whole - stated))
}

/// [`Goal::stated_lines`], if the room shows all of the stated type `t`.
fn stated_whole<'g>(g: &'g Goal, t: &Shown, room: &TextRoom<'_>) -> Option<&'g [String]> {
    (g.stated_lines.as_deref()).filter(|_| t.glued.len() <= room.whole)
}

/// The stated type whole under a computed form. `next`: a line break and the margin. One line stands behind `(computed from: `. Several follow it, two columns
/// further in.
fn computed_from(lines: &[String], next: &str) -> String {
    match lines {
        [line] if !stated_is_wide(line.len()) => format!("{next}(computed from: {line})"),
        _ => format!(
            "{next}(computed from:{next}  {})",
            lines.join(&format!("{next}  "))
        ),
    }
}

/// The normal form `normal` of the goal's type, on a line of its own, or on several as in [`computed_from`] if it is filled and the room shows all of it.
fn unfolded(g: &Goal, normal: &str, next: &str, room: &TextRoom<'_>) -> String {
    match (g.unfolded_lines.as_deref()).filter(|_| normal.len() <= room.whole) {
        Some(lines) => format!(
            "{next}(unfolded:{next}  {})",
            lines.join(&format!("{next}  "))
        ),
        None => {
            let says_it_all = |t: &Shown| {
                let names = || t.glued.split(|c| !crate::token::is_name_char(c));
                is_whole_within(&t.glued, room.whole)
                    && marks_in(&t.glued) == Marks::default()
                    && (g.context.iter()).all(|e| e.in_scope || names().all(|name| name != e.name))
            };
            match g.computed.is_none() && g.goal.as_ref().is_some_and(says_it_all) {
                true => format!("{next}(unfolded: {})", aside_in_text(normal, next, room)),
                false => format!("{next}(unfolded: {})", in_text(normal, room)),
            }
        }
    }
}

/// [`in_text`] for a text that the reader can do without: if it is longer than [`LINES_OF_AN_ASIDE`] hold, it is cut to a line, and the mark of the cut stands on the next (`next`: a line
/// break and the margin). Not in a room that a host has made larger.
fn aside_in_text<'t>(text: &'t str, next: &str, room: &TextRoom<'_>) -> std::borrow::Cow<'t, str> {
    if text.len() <= as_an_aside(BY_SHAPE).bytes || room.whole > WHOLE_IN_TEXT {
        return in_text(text, room);
    }
    let whole = room.whole.min(150);
    let cut = in_text(text, &TextRoom { whole, ..*room });
    let (head, mark) = cut.split_at(cut.rfind("…[cut: ").expect("it is longer than the room"));
    format!("{head}{next}  {mark}").into()
}

/// [`goal_type_text_behind`], less the lines on marked names.
fn goal_type_forms(g: &Goal, columns: usize, room: &TextRoom<'_>) -> String {
    // (A display is made to fit what `antt check` shows: [`BY_SHAPE`]. In a host's smaller room it is not shown: cut, it would be no display of the type's shape.)
    let fits = |laid: &&ByShape| {
        let bytes: usize = (laid.lines.iter())
            .map(|line| line.len() + 1 + columns)
            .sum();
        bytes <= room.whole
    };
    // (A display that leaves something out, or does not fit, gives way to the computed form on one line, if that leaves nothing out and fits. The line stands where the
    // display would, with the stated type cut short under it.)
    // (where nothing computes, the display is of the type as it is stated)
    let laid_out = (g.computed.as_ref()).or(g.goal.as_ref().map(|t| &t.glued));
    let whole_line = laid_out.filter(|form| is_whole_within(form, room.whole));
    let gives_way = (g.by_shape.as_ref())
        .filter(|laid| !laid.whole || !fits(laid))
        .zip(whole_line)
        .map(|(laid, form)| ByShape {
            lines: vec![form.clone()],
            whole: true,
            out_of_scope: laid.out_of_scope.clone(),
            in_marks: laid.in_marks.clone(),
        });
    let shown = (gives_way.as_ref()).or(g.by_shape.as_ref().filter(fits));
    // A computed form is shown in place of the two others: the stated type is cut short under a display, and the normal form is not shown. One that is not shown whole
    // does not paste back, and takes the place of neither.
    let not_whole = g.computed.is_some() && whole_line.is_none();
    let unfolded_too = (g.goal.as_ref())
        .filter(|_| not_whole)
        .and_then(|t| unfolded_whole(t, room));
    match (&g.goal, shown, &g.unreachable) {
        (Some(t), Some(laid), _) => {
            let next = format!("\n{:columns$}", "");
            let mut out = laid.lines.join(&next);
            let display_ends = out.len();
            let stated_too = not_whole && is_whole_within(&t.glued, room.whole);
            match (&g.computed, &t.normal) {
                (Some(_), _) => {
                    match stated_whole(g, t, room) {
                        Some(lines) => out.push_str(&computed_from(lines, &next)),
                        None if stated_too => {
                            out.push_str(&format!("{next}(computed from: {})", t.glued));
                        }
                        None => {
                            let stated =
                                antt_text::show::cut_by_brackets(&t.glued, STATED_UNDER_A_SHAPE);
                            out.push_str(&format!("{next}(computed from: {stated})"));
                        }
                    }
                    if let Some(normal) = unfolded_too {
                        out.push_str(&unfolded(g, normal, &next, room));
                    }
                }
                // (the display is the stated type's own; its normal form stands under it as it stood behind it)
                (None, Some(normal)) => {
                    out.push_str(&unfolded(g, normal, &next, room));
                }
                (None, None) => {}
            }
            let marked_under = not_whole && marks_in(&out[display_ends..]).item;
            if !laid.whole {
                let mark = antt_text::show::LEFT_OUT_OF_A_SHAPE;
                let rest = room.elsewhere.map_or(String::new(), |it| match g.computed {
                    Some(_) => format!(
                        "; {it} has the stated and the computed type, up to {GOAL_CAP} bytes each"
                    ),
                    None => format!("; {it} has the type on one line, up to {GOAL_CAP} bytes"),
                });
                let whole = match (stated_too, unfolded_too.is_some()) {
                    (false, false) => None,
                    (true, false) => Some("`computed from:`"),
                    (false, true) => Some("`unfolded:`"),
                    (true, true) => Some("`computed from:` and `unfolded:`"),
                };
                let what = whole.map_or("this text", |_| "a form that holds it");
                out.push_str(&format!(
                    "{next}(`{mark}` marks what is left out, so {what} does not paste back. A hole further in shows more{rest})"
                ));
                if let Some(whole) = whole {
                    out.push_str(&format!("{next}(what follows {whole} leaves nothing out)"));
                }
            }
            for note in what_cannot_be_written(laid, laid.whole) {
                out.push_str(&format!("{next}({note})"));
            }
            // (The display's items in marks have been told of by name, so [`goal_type_text_in`] says nothing of such items. The forms under the display may hold some too.)
            if marked_under && !laid.in_marks.is_empty() {
                out.push_str(&format!("{next}({AN_ITEM_IN_A_MARK})"));
            }
            match &g.normal_note {
                Some(why) if t.normal.is_none() && why.starts_with(READS_THE_SAME) => {
                    out.push_str(&format!("{next}({})", &why[READS_THE_SAME.len()..]));
                }
                Some(why) if t.normal.is_some() => out.push_str(&format!("{next}({why})")),
                Some(why) if g.computed.is_none() => {
                    out.push_str(&format!("{next}(normal form not shown: {why})"));
                }
                // (that there is no normal form is nothing to say under a computed form that is shown)
                _ => {}
            }
            out
        }
        (Some(t), None, _) => {
            // (Two forms that do not fit on a line together have a line each, the computed form first. The stated type stands WHOLE under it, and is not cut
            // short as under a display: nothing that stood on the one line is left out. What is said after them then has a line too.)
            let together =
                |computed: &String| t.glued.len() + computed.len() + "  (computed: )".len();
            let apart = (g.computed.as_ref()).filter(|form| together(form) > BY_SHAPE.width);
            let next = format!("\n{:columns$}", "");
            // (the normal form has a line of its own too, where it does not fit behind the stated type)
            let under = (t.normal.as_deref()).filter(|normal| {
                let together = t.glued.len() + normal.len() + "  (unfolded: )".len();
                g.computed.is_none() && together > BY_SHAPE.width
            });
            let under = under.or(unfolded_too);
            let then = match apart.is_some() || under.is_some() {
                true => &*next,
                false => "  ",
            };
            let forms = match (&g.computed, apart) {
                (_, Some(computed)) => match stated_whole(g, t, room) {
                    Some(lines) => {
                        format!("{}{}", in_text(computed, room), computed_from(lines, &next))
                    }
                    // (one that is cut in any case is cut short)
                    None if !not_whole && !is_whole_within(&t.glued, room.whole) => {
                        let stated =
                            antt_text::show::cut_by_brackets(&t.glued, STATED_UNDER_A_SHAPE);
                        format!("{computed}{next}(computed from: {stated})")
                    }
                    None => format!(
                        "{}{next}(computed from: {})",
                        in_text(computed, room),
                        in_text(&t.glued, room)
                    ),
                },
                (Some(computed), None) => {
                    format!(
                        "{}  (computed: {})",
                        in_text(&t.glued, room),
                        in_text(computed, room)
                    )
                }
                (None, None) if under.is_some() => in_text(&t.glued, room).into_owned(),
                (None, None) => shown_text_in(t, room),
            };
            let forms = match under {
                Some(normal) => format!("{forms}{}", unfolded(g, normal, &next, room)),
                None => forms,
            };
            let mut out = match &g.normal_note {
                // (the normal form reads as the type does: what is said is why the type computes no further)
                Some(why) if t.normal.is_none() && why.starts_with(READS_THE_SAME) => {
                    format!("{forms}{then}({})", &why[READS_THE_SAME.len()..])
                }
                Some(why) if t.normal.is_none() => {
                    format!("{forms}{then}(normal form not shown: {why})")
                }
                // (beside a normal form: what a call in it waits for)
                Some(why) => format!("{forms}{then}({why})"),
                None => forms,
            };
            // (a display that is not shown, nor the computed form in its place: what it would have said of that form holds of what is shown of it here)
            for note in (g.by_shape.iter()).flat_map(|laid| what_cannot_be_written(laid, true)) {
                out.push_str(&format!("\n{:columns$}({note})", ""));
            }
            out
        }
        (None, _, Some(phi)) => {
            format!("(unreachable: it stands where `{phi}` would have to hold)")
        }
        (None, _, None) => String::new(),
    }
}

/// What a goal's computed form shows and cannot be written at the hole, a sentence for each kind. `says_so`: nothing else says that the text does not paste back.
fn what_cannot_be_written(laid: &ByShape, says_so: bool) -> Vec<String> {
    let so = match says_so {
        true => ", so this text does not paste back",
        false => "",
    };
    let mut notes = Vec::new();
    if !laid.out_of_scope.is_empty() {
        // (No text for the clause is offered: the name that a goal shows a variable by need not be the label that a clause binds it by.)
        let (names, are) = (listed(&laid.out_of_scope), plural(laid.out_of_scope.len()));
        notes.push(format!(
            "{names} {are} not in scope at this hole{so}. An implicit argument can be bound in the clause first"
        ));
    }
    // (An item that is out of reach may have a name all the same, through a module that was not looked in.)
    let (out_of_reach, others): (Vec<String>, Vec<String>) =
        (laid.in_marks.iter().cloned()).partition(|mark| mark.starts_with(OUT_OF_REACH));
    if !others.is_empty() {
        let names = listed(&others);
        notes.push(format!("{names} cannot be named from this module{so}"));
    }
    if !out_of_reach.is_empty() {
        let names = listed(&out_of_reach);
        // (it is said once)
        let so = if others.is_empty() { so } else { "" };
        notes.push(format!(
            "antt found no way to write {names} here{so}. It can miss a module that this file does not import: a `use` line for one that passes the item on may help"
        ));
    }
    notes
}

/// `glued`, with the normal form after it when it differs.
pub fn shown_text(s: &Shown) -> String {
    shown_text_in(s, &TextRoom::default())
}

fn shown_text_in(s: &Shown, room: &TextRoom<'_>) -> String {
    match &s.normal {
        None => in_text(&s.glued, room).into_owned(),
        Some(n) => format!(
            "{}  (unfolded: {})",
            in_text(&s.glued, room),
            in_text(n, room)
        ),
    }
}

/// A goal's context lines: `x : A` / `x ≔ v : A` for each binder with its note, over several lines where one would be too wide ([`Entry::ty_lines`]), then `unfolding f g`,
/// `given φ` and `boundary f ↦ v | …` when present, each face on a line of its own where one line would be too wide.
pub fn context_lines(g: &Goal) -> Vec<String> {
    context_lines_in(g, &TextRoom::default())
}

/// [`context_lines`] for a host that chooses how much of a long text is shown ([`TextRoom`]).
pub fn context_lines_in(g: &Goal, room: &TextRoom<'_>) -> Vec<String> {
    context_lines_with(g, room, Vec::new())
}

/// `beside` stand after the binders.
fn context_lines_with(g: &Goal, room: &TextRoom<'_>, beside: Vec<String>) -> Vec<String> {
    // (an entry whose type is filled over lines gives several)
    let mut out: Vec<String> = (g.context.iter())
        .flat_map(|e| {
            let text = entry_text_in(e, room);
            text.lines().map(str::to_string).collect::<Vec<_>>()
        })
        .collect();
    out.extend(beside);
    if !g.unfolding.is_empty() {
        let names = g.unfolding.join(" ");
        out.push(format!("unfolding {}", in_text(&names, room)));
    }
    if let Some(phi) = &g.cofibration {
        out.push(format!("given {}", in_text(phi, room)));
    }
    if !g.boundary.is_empty() {
        let faces: Vec<String> = (g.boundary.iter()).map(|f| face_text_in(f, room)).collect();
        let line = format!("boundary {}", faces.join(" | "));
        match line.len() > BY_SHAPE.width {
            true => {
                let faces: Vec<String> = (g.boundary.iter().zip(faces))
                    .map(
                        |(f, on_a_line)| match whole_in_lines(&f.term, &f.lines, room) {
                            Some(lines) => format!("{} ↦ {}", f.face, lines.join("\n  ")),
                            None => on_a_line,
                        },
                    )
                    .collect();
                let text = format!("boundary {}", faces.join("\n  | "));
                out.extend(text.lines().map(str::to_string));
            }
            false => out.push(line),
        }
    }
    out
}

/// [`Goal::opened`] and the fields of [`Goal::records`], each on one line that is cut to [`BY_SHAPE`]'s width, and how many of each are left out.
pub fn lines_beside_the_context(g: &Goal) -> Vec<String> {
    const MARK: &str = " …";
    // (the remark stays whole, and what stands before it gives way)
    let cut = |line: String, note: Option<String>| {
        let note = note.map_or(String::new(), |note| format!("  ({note})"));
        let room = BY_SHAPE.width.saturating_sub(note.len());
        match line.len() > room {
            true => {
                let end = line.floor_char_boundary(room.saturating_sub(MARK.len()));
                format!("{}{MARK}{note}", &line[..end])
            }
            false => line + &note,
        }
    };
    let opened = |e: &Entry| {
        let bare = Entry {
            note: None,
            ..e.clone()
        };
        // (an opened name stands on one line, though `entry_text` may set its type under its value)
        cut(entry_text(&bare).replace("\n  : ", " : "), e.note.clone())
    };
    let field = |r: &RecordInScope, k: usize| {
        let f = &r.fields[k];
        let line = format!("{} : {}", r.term(f), f.ty.glued);
        // (a record whose fields follow needs no piece of its type)
        let its_fields_follow =
            (r.fields.get(k + 1)).is_some_and(|next| next.labels.len() > f.labels.len());
        match its_fields_follow && line.len() > BY_SHAPE.width {
            true => r.term(f),
            false => cut(line, implicit_arguments(&f.implicit)),
        }
    };
    let more = |n: u32, what: &str| (n > 0).then(|| format!("… and {n} more {what}"));
    (g.opened.iter().map(opened))
        .chain(more(g.opened_left_out, "that `open` brought"))
        .chain((g.records.iter()).flat_map(|r| (0..r.fields.len()).map(move |k| field(r, k))))
        .chain(more(g.records.iter().map(|r| r.left_out).sum(), "fields"))
        .collect()
}

pub fn entry_text(e: &Entry) -> String {
    entry_text_in(e, &TextRoom::default())
}

/// The type of `e` as it was stated, if it has a computed form too and fits its line.
fn stated_if_it_fits(e: &Entry) -> Option<&String> {
    let (room, (lead, tail)) = around_a_hypothesis(e);
    (e.ty.as_ref()?.stated.as_ref()).filter(|stated| lead + stated.len() + tail <= room.width)
}

fn entry_text_in(e: &Entry, room: &TextRoom<'_>) -> String {
    let (Some(stated), Some(ty)) = (stated_if_it_fits(e), &e.ty) else {
        return one_form_in(e, room);
    };
    let as_stated = Entry {
        ty: Some(Shown::text(stated.clone())),
        ty_lines: None,
        ..e.clone()
    };
    let computed = (whole_in_lines(&e.ty, &e.ty_lines, room)).map_or_else(
        || in_text(&ty.glued, room),
        |lines| lines.join("\n  ").into(),
    );
    let (text, computed) = (
        one_form_in(&as_stated, room),
        format!("(computed: {computed})"),
    );
    let last = text.rsplit('\n').next().map_or(0, str::len);
    match last + "  ".len() + computed.len() <= BY_SHAPE.width {
        true => format!("{text}  {computed}"),
        false => format!("{text}\n  {computed}"),
    }
}

fn one_form_in(e: &Entry, room: &TextRoom<'_>) -> String {
    let note = e
        .note
        .as_ref()
        .map_or(String::new(), |n| format!("  ({n})"));
    // (the entry holds the name itself; here it is written)
    let name = crate::names::written(&e.name);
    match (&e.ty, &e.value) {
        // (no type: a hypothesis whose type is too large to write out; the note says so)
        (None, _) => format!("{name} : ({})", e.note.as_deref().unwrap_or("")),
        (Some(ty), None) => match whole_in_lines(&e.ty, &e.ty_lines, room) {
            Some(lines) => format!("{name} : {}{note}", lines.join("\n")),
            None => format!("{name} : {}{note}", in_text(&ty.glued, room)),
        },
        (Some(ty), Some(v)) => {
            let value = match e.in_scope {
                true => aside_in_text(&v.glued, "\n", room),
                false => in_text(&v.glued, room),
            };
            let ty = in_text(&ty.glued, room);
            let line = format!("{name} ≔ {value} : {ty}{note}");
            let fits = line.len() <= BY_SHAPE.width;
            // (one that shows a hole or an open blank tells where that stands)
            let finished = || {
                let mut open = crate::hash::Set::default();
                metavariables_shown(&v.glued, &mut open);
                open.is_empty() && !v.glued.contains("?ℓ")
            };
            // (no text can write the constant that an `unfold … in` stands for)
            let left_out = e.value_is_spare
                && (marks_in(&v.glued).form
                    || !fits && is_too_wide(e.value.as_ref(), around_a_value(e)))
                && room.whole <= WHOLE_IN_TEXT
                && finished();
            if fits && !left_out {
                return line;
            }
            let line = format!("{name} ≔ … : {ty}{note}");
            if left_out && line.len() <= BY_SHAPE.width {
                return line;
            }
            let value = match left_out {
                true => "…".into(),
                false => (whole_in_lines(&e.value, &e.value_lines, room))
                    .map_or(value, |lines| lines.join("\n").into()),
            };
            let ty = (whole_in_lines(&e.ty, &e.ty_lines, room))
                .map_or(ty, |lines| lines.join("\n  ").into());
            format!("{name} ≔ {value}\n  : {ty}{note}")
        }
    }
}

/// `lines`, which `text` is filled over, if the room shows all of `text`.
fn whole_in_lines<'l>(
    text: &Option<Shown>,
    lines: &'l Option<Vec<String>>,
    room: &TextRoom<'_>,
) -> Option<&'l [String]> {
    (lines.as_deref()).filter(|_| (text.as_ref()).is_some_and(|t| t.glued.len() <= room.whole))
}

pub fn face_text(f: &Face) -> String {
    face_text_in(f, &TextRoom::default())
}

fn face_text_in(f: &Face, room: &TextRoom<'_>) -> String {
    let face = in_text(&f.face, room);
    match &f.term {
        Some(t) => format!("{face} ↦ {}", in_text(&t.glued, room)),
        None => format!("{face} ↦ …"),
    }
}

/// About how many bytes each side of a comparison keeps on a `tried:` line, and how many of them are
/// its end. Two real reports ran to 18,000 and 19,000 characters of such lines, unfolded eliminators
/// mostly, and one of the two readers read the first line only. The JSON report keeps up to
/// [`SHOWN_CAP`] bytes of each side.
const TRIED_CAP: (usize, usize) = (400, 100);

/// How much of an unsolved metavariable's closed type `antt check`'s text shows, and how much of that
/// is its end.
const CLOSED_CAP: (usize, usize) = (400, 250);

/// What `antt check` prints for the obligations of one declaration: a string for each, in their
/// order, made of whole lines (the last ends in a line break too); some share a string, as said
/// below. A program that hosts antt prints these and holds no copy of antt's words; `antt check`
/// itself prints them.
///
/// A string's first line is `AT: unsolved ?k in \`NAME\`: … was not determined`. After it comes
/// [`obligation_text`], but for the three things below. `name` is the declaration's name as its report
/// holds it (`DeclReport::name`); this function escapes it where it would not read back bare
/// ([`crate::names::shown`]: `in` is written `«in»`). `at` puts a place into words,
/// `FILE:L:C` in `antt check`: it is called once for each obligation, with the obligation's span,
/// so that a host can carry a place in a text that it made back to the user's own file.
///
/// Two things are said here that one obligation alone cannot say:
/// - Several parts of one argument are decided by one edit (`.holds_prop` and `.mono` of `{R}`). The
///   edit is said once, with the first. A later one has "decided by the same edit as ?k, above" (with the type that it asks for, if that reads otherwise and holds no blank) and
///   its own `tried:` lines. The same edit: the same words at the same place under the same note (a
///   level's note says which of the list it is). Of four or more later ones at one place, all but
///   two share a string: `AT: unsolved ?4, …, ?24 in \`NAME\`, 21 in all: decided by the same edit
///   as ?1, above`, and their `tried:` lines as if they were one obligation's.
/// - Where what ANOTHER obligation's edit asks for has this one for its type (`▢ : ?k`), or for the
///   level of its universe (`▢ : Type ?ℓk`), whatever is written there may decide this one too:
///   `length {A = ℕ} []` decides the level of `A`'s universe. A line says so, before this one's own
///   edit. Not where `?k` stands deeper in that type: in `▢ : F (dbl ?k)` nothing can be read off it.
///
/// And a metavariable's type as a function of the variables in scope is left out if no obligation of the declaration has a `tried:` line or an edit whose type holds a `?k`.
pub fn obligations_text(
    name: &str,
    obligations: &[Obligation],
    at: impl Fn(Span) -> String,
) -> Vec<String> {
    type Decided<'a> = (Vec<(&'a str, Span)>, Option<&'a str>);
    let mut said: Vec<(&Obligation, Decided<'_>)> = Vec::new();
    // (by the type of what an edit asks for, as printed: the first obligation that has such an edit)
    let mut asks_for: crate::hash::TextMap<&str, usize> = Default::default();
    for (j, p) in obligations.iter().enumerate() {
        for e in &p.decided_by {
            asks_for.entry(e.slot_type.glued.as_str()).or_insert(j);
        }
    }
    let shown_applied = obligations.iter().any(|o| {
        !o.constraints.is_empty() || (o.decided_by.iter()).any(|e| e.slot_type.glued.contains('?'))
    });
    let mut out = Vec::with_capacity(obligations.len());
    // (the later ones, by the first one and by their place)
    let mut later: Vec<((&str, String), Vec<usize>)> = Vec::new();
    let a_block = name.strip_suffix(".module.@generated");
    let name = match a_block {
        Some(it) => format!("the first line of `{}`", crate::names::shown(it)),
        None => format!("`{}`", crate::names::shown(name)),
    };
    for (i, o) in obligations.iter().enumerate() {
        let place = at(o.span);
        let what = not_determined_text(o);
        let mut block = format!("{place}: unsolved {} in {name}: {what}\n", o.id);
        let edits: Vec<_> = (o.decided_by.iter())
            .map(|e| (e.edit.as_str(), e.at))
            .collect();
        let decided: Decided<'_> = (edits, o.note.as_deref());
        match said
            .iter()
            .find(|(_, d)| !decided.0.is_empty() && *d == decided)
        {
            Some((earlier, _)) => {
                let first = &earlier.id.as_str();
                block.push_str(&format!("  decided by the same edit as {first}, above"));
                // (a clause that covers several cases is checked in each)
                let other = (o.decided_by.iter().zip(&earlier.decided_by))
                    .map(|(here, there)| (&here.slot_type.glued, &there.slot_type.glued))
                    .find(|(here, there)| here != there && !here.contains('?'));
                if let Some((here, _)) = other {
                    let ty = elide_middle(here);
                    block.push_str(&format!("; what is written must also have the type `{ty}`"));
                }
                block.push('\n');
                for line in tried_lines(o) {
                    block.push_str(&format!("  {line}\n"));
                }
                let of = (*first, place);
                match later.iter_mut().find(|(it, _)| *it == of) {
                    Some((_, all)) => all.push(i),
                    None => later.push((of, vec![i])),
                }
            }
            None => {
                let types = [o.id.clone(), format!("Type {}", o.id)];
                let asked = (types.iter())
                    .find_map(|ty| asks_for.get(ty.as_str()).map(|&j| (j, ty)))
                    .filter(|(j, _)| *j != i);
                if let Some((j, ty)) = asked {
                    block.push_str(&format!(
                        "  try the edit for {}, {}, first: what it asks for has the type `{ty}`, so what is written there may decide this too\n",
                        obligations[j].id,
                        if j < i { "above" } else { "below" }
                    ));
                }
                block.push_str(&obligation_lines(o, shown_applied));
                said.push((o, decided));
            }
        }
        out.push(block);
    }
    for ((first, place), all) in &later {
        if let [_, _, shared @ ..] = &all[..]
            && let [from, between @ .., to] = shared
        {
            let dots = if between.is_empty() { "," } else { ", …," };
            let mut block = format!(
                "{place}: unsolved {}{dots} {} in {name}, {} in all: decided by the same edit as {first}, above\n",
                obligations[*from].id,
                obligations[*to].id,
                shared.len()
            );
            let tried = shared.iter().flat_map(|j| &obligations[*j].constraints);
            for line in lines_of_what_was_tried(tried) {
                block.push_str(&format!("  {line}\n"));
            }
            shared.iter().for_each(|j| out[*j].clear());
            out[*from] = block;
        }
    }
    out.retain(|block| !block.is_empty());
    if let Some(block) = out.last_mut().filter(|_| a_block.is_some()) {
        block.push_str("  a block's first line must determine its parameters by itself: write what is left open, or move the parameters to a `mod _ … where` inside the block\n");
    }
    if let Some(block) = out.iter_mut().find(|block| marks_in(block).form) {
        block.push_str(&format!("  ({A_FORMS_CONSTANT})\n"));
    }
    let first_line_whole = |block: &String| {
        let (first, later) = block.split_once('\n').unwrap_or((block, ""));
        format!("{first}\n{}", filled(later))
    };
    out.iter().map(first_line_whole).collect()
}

/// One root cause of a `DependsOnUnadmitted` cascade in a file: the declaration that was not
/// admitted (possibly of another module), the index of the first declaration skipped because of
/// it, and every such declaration as printed — `d2 (via d1)` when it reached the root through
/// another skipped one.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Cascade {
    pub root: String,
    pub first: usize,
    pub members: Vec<String>,
}

impl Cascade {
    /// Whether `d` is a member of a cascade. Its errors then say only what the cascade's line says.
    pub fn holds(d: &crate::session::DeclReport) -> bool {
        d.status == crate::session::Status::Skipped && !d.depends_on_unadmitted.is_empty()
    }

    /// The one line that stands for all the members' errors, without its place, which is the first member's. `decls`: those that [`cascades`] was given. It names `shown` members
    /// at most.
    pub fn words(&self, decls: &[crate::session::DeclReport], shown: usize) -> String {
        use crate::session::Status;
        let (n, verb) = match self.members.len() {
            1 => ("1 declaration that depends".to_string(), "was"),
            k => (format!("{k} declarations that depend"), "were"),
        };
        // (among the declarations that were not admitted: an admitted one of this file may share the name of another module's, and of a module that was taken from its checked file
        // the admitted ones have no row here, or one that holds their notes alone. Nor is a member of a cascade a root.)
        let cause = |r: &&crate::session::DeclReport| {
            r.name == self.root
                && !matches!(r.status, Status::Admitted | Status::Axiom)
                && !Cascade::holds(r)
        };
        let why = match decls.iter().find(cause).map(|r| r.status) {
            Some(Status::HasHoles) => "has holes",
            Some(Status::Unsolved) => "has undetermined implicits",
            Some(_) => "was rejected",
            None => "was not admitted",
        };
        let list = if self.members.len() > shown {
            format!(
                "{} and {} more",
                self.members[..shown].join(", "),
                self.members.len() - shown
            )
        } else {
            self.members.join(", ")
        };
        // (a skipped declaration of this file has the name, and a skipped one is no root, so the root is another module's)
        let so_named = (decls.iter()).any(|d| d.name == self.root && Cascade::holds(d));
        let whose = if so_named { "another module's " } else { "" };
        let root = crate::names::shown(&self.root);
        format!("{n} on {whose}`{root}`, which {why}, {verb} not checked: {list}")
    }
}

/// Group the file's skipped declarations by root cause, in order of first appearance. A skipped
/// declaration's cause is the first unadmitted declaration it names; the root is found by
/// following causes through skipped declarations that come earlier among `decls`. (A later one of
/// the cause's name is not the cause: that is another module's.)
pub fn cascades(decls: &[crate::session::DeclReport]) -> Vec<Cascade> {
    use crate::session::Status;
    let skipped: antt_text::hashed::TextMap<&str, usize> = (decls.iter().enumerate())
        .filter(|(_, d)| d.status == Status::Skipped)
        .map(|(i, d)| (d.name.as_str(), i))
        .collect();
    let mut out: Vec<Cascade> = Vec::new();
    for (i, d) in decls.iter().enumerate() {
        if d.status != Status::Skipped {
            continue;
        }
        let Some(cause) = d.depends_on_unadmitted.first() else {
            continue;
        };
        let (mut root, mut before) = (cause.as_str(), i);
        while let Some(&earlier) = skipped.get(root).filter(|at| **at < before)
            && let Some(next) = decls[earlier].depends_on_unadmitted.first()
        {
            (root, before) = (next.as_str(), earlier);
        }
        use crate::names::shown;
        let member = if cause == root {
            shown(&d.name).into_owned()
        } else {
            format!("{} (via {})", shown(&d.name), shown(cause))
        };
        match out.iter_mut().find(|c| c.root == root) {
            Some(c) => c.members.push(member),
            None => out.push(Cascade {
                root: root.to_string(),
                first: i,
                members: vec![member],
            }),
        }
    }
    out
}

/// How the description of a term that waits for its type ends where the term's text is known, "the term
/// `x`, whose …" (`Origin::describe` in `elab/meta.rs`): a clause set off by a comma. Where no text is
/// known it is "a term whose type antt has not confirmed", which has no comma and wants none.
pub(crate) const NOT_CONFIRMED: &str = ", whose type antt has not confirmed";

/// `… was not determined`, of an obligation: what `antt check`'s text and the editor both begin with.
pub(crate) fn not_determined_text(o: &Obligation) -> String {
    let what = &o.origin.describe;
    // (a clause that a comma opens is closed by one before the verb)
    let comma = if what.ends_with(NOT_CONFIRMED) {
        ","
    } else {
        ""
    };
    format!("{what}{comma} was not determined")
}

/// What stands after the metavariable's own type where that is not the type of what its edit asks for;
/// nothing elsewhere. The own type is closed over the context: under a binder `x : ℕ`, a `_` that wants
/// "a term of type `ℕ`" is `?0 : ℕ → ℕ`, and a `tried:` line has it as `?0 x`. (Not said of a part of
/// another metavariable, `from`: the edit is that one's, so the two types differ anyway.)
pub(crate) fn closed_over_text(o: &Obligation) -> &'static str {
    let another = |e: &Edit| e.slot_type.glued != o.ty.glued;
    if o.origin.from.is_none() && o.decided_by.iter().any(another) {
        "  (as a function of the variables in scope there)"
    } else {
        ""
    }
}

/// The obligation as `antt check` prints it after its
/// `FILE:L:C: unsolved ?k in …: … was not determined` line ([`obligations_text`] has both): what to
/// write comes first, what was tried last and abridged. The type an edit's slot has keeps what a quoted span of a message does
/// ([`SPAN_CAP`]). The metavariable's own type, closed over the whole context (in a section, every
/// parameter of it), keeps its head and its end ([`CLOSED_CAP`]): the end says what is wanted. Where
/// that is not the type of what an edit asks for, as under a binder, the line says why.
pub fn obligation_text(o: &Obligation) -> String {
    obligation_lines(o, true)
}

/// [`obligation_text`]. `shown_applied`: the text may show a metavariable applied to the variables in scope. If not, a type that is closed over them is left out.
fn obligation_lines(o: &Obligation, shown_applied: bool) -> String {
    let mut out = String::new();
    for e in &o.decided_by {
        let mut e = e.clone();
        e.slot_type.glued = elide_middle(&e.slot_type.glued);
        out.push_str(&format!("  {TO_DECIDE_IT} {}\n", edit_text(&e)));
    }
    if let Some(n) = &o.note {
        out.push_str("  note: ");
        out.push_str(n);
        out.push('\n');
    }
    let closed = elide_middle_at(&o.ty.glued, CLOSED_CAP.0, CLOSED_CAP.1);
    let why = closed_over_text(o);
    if why.is_empty() || shown_applied {
        out.push_str(&format!("  ⊢ {} : {closed}{why}\n", o.id));
    }
    for line in tried_lines(o) {
        out.push_str("  ");
        out.push_str(&line);
        out.push('\n');
    }
    out
}

/// The `tried: …` lines of an obligation, for `antt check`'s text and the editor: each equation once
/// and the first few, then how many more there are. One metavariable can stand in hundreds of
/// equations that read alike (four unsolved levels: 720 lines, 17 of them distinct). The JSON report
/// has them all. (The last line says so, with the report's key and no command: a host's user has no
/// `antt report`, and the host can hand the report on.)
pub fn tried_lines(o: &Obligation) -> Vec<String> {
    lines_of_what_was_tried(o.constraints.iter())
}

fn lines_of_what_was_tried<'a>(all: impl Iterator<Item = &'a ConstraintRef>) -> Vec<String> {
    let mut tried: Vec<String> = Vec::new();
    for c in all {
        let line = format!("tried: {}", tried_text(c));
        if !tried.contains(&line) {
            tried.push(line);
        }
    }
    let more = tried.len().saturating_sub(TRIED_SHOWN);
    tried.truncate(TRIED_SHOWN);
    match more {
        0 => {}
        1 => tried.push(
            "(and 1 more equation: antt's JSON report has them all, under `constraints`)".to_string(),
        ),
        _ => tried.push(format!(
            "(and {more} more equations, each different: antt's JSON report has them all, under `constraints`)"
        )),
    }
    tried
}

/// How many `tried:` lines an obligation shows.
const TRIED_SHOWN: usize = 3;

/// What stands before an edit ([`edit_text`]) in `antt check`'s text and in the editor.
pub(crate) const TO_DECIDE_IT: &str = "to decide it, write:";

/// What is said in one line of all the leaves of a file's `use` lines that nothing uses, `leaves` as they are written, more than one: how many, and the
/// first three. For a check of a folder, which says one line of each file. `file`: the file, as the command is to be given it.
pub fn unused_uses_text(leaves: &[&str], file: &str) -> String {
    let named: Vec<String> = leaves
        .iter()
        .take(3)
        .map(|leaf| format!("`{leaf}`"))
        .collect();
    let more = match leaves.len().saturating_sub(named.len()) {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    format!(
        "{} names that this file's `use` lines bring in are used by nothing in it: {}{more}: take them off those lines (`antt check {file}` says where)",
        leaves.len(),
        named.join(", ")
    )
}

/// [`unused_use_text`] of the leaves on one line of the text.
pub fn unused_on_a_line_text(leaves: &[&str]) -> String {
    match leaves {
        [leaf] => unused_use_text(leaf),
        _ => format!(
            "nothing in this file uses `{}`: take them off the `use` line",
            leaves.join("`, `")
        ),
    }
}

/// What is said of a leaf of a `use` line that nothing uses, `leaf` as it is written ([`crate::session::ModuleReport::unused`]).
pub fn unused_use_text(leaf: &str) -> String {
    format!(
        "`{leaf}` is brought in here and nothing in this file uses it: take it off the `use` line"
    )
}

/// The kind of the refusals below, as `antt check` and an editor show it.
pub const AXIOM_NOT_ACCEPTED: &str = "AxiomNotAccepted";

/// The refusals of a file for the axioms that its check does not accept ([`crate::session::Checked::not_accepted`]): for each axiom, the first
/// declaration that is it or rests on it, and the words.
pub fn axioms_not_accepted_in(checked: &crate::session::Checked) -> Vec<(Span, String)> {
    let of = |axiom: &crate::session::RestedOn| {
        let own = checked.module.as_deref().unwrap_or("") == axiom.module;
        let whole = axiom.whole_name();
        let listed_as = if own { &axiom.name } else { &whole };
        let declared = (checked.decls.iter())
            .find(|d| own && d.status == crate::session::Status::Axiom && d.name == axiom.name);
        let users: Vec<_> = (checked.decls.iter())
            .filter(|d| d.depends_on_axioms.contains(listed_as))
            .collect();
        let names: Vec<&str> = users.iter().map(|d| d.name.as_str()).collect();
        let by = match names.len() {
            0 => String::new(),
            1 => format!(", on which {} rests", the_first_few(&names)),
            _ => format!(", on which {} rest", the_first_few(&names)),
        };
        let at = declared.or(users.first().copied());
        (
            at.map_or(Span::default(), |d| d.span),
            not_accepted_text(&whole, &by),
        )
    };
    checked.not_accepted.iter().map(of).collect()
}

/// The refusals of a check of `modules` for the axioms that it does not accept ([`crate::session::ModuleReport::not_accepted`]): the words for each axiom.
pub fn axioms_not_accepted_among(modules: &[crate::session::ModuleReport]) -> Vec<String> {
    let mut by: std::collections::BTreeMap<&crate::session::RestedOn, Vec<&str>> =
        Default::default();
    for m in modules {
        for axiom in &m.not_accepted {
            by.entry(axiom).or_default().push(&m.name);
        }
    }
    (by.into_iter())
        .map(|(axiom, mut modules)| {
            modules.sort_unstable();
            let by = match modules.len() {
                1 => format!(
                    ", which the module {} declares or rests on",
                    the_first_few(&modules)
                ),
                _ => format!(
                    ", which the modules {} declare or rest on",
                    the_first_few(&modules)
                ),
            };
            not_accepted_text(&axiom.whole_name(), &by)
        })
        .collect()
}

/// The words for the axiom `whole`; `by` says what rests on it.
fn not_accepted_text(whole: &str, by: &str) -> String {
    format!(
        "this check does not accept the axiom `{}`{by}. To accept it, add {} to the list \"{}\" at the top of {}, or pass `--allow-axioms {whole}` to `antt check`",
        crate::names::shown(whole),
        serde_json::Value::from(whole),
        crate::project::AXIOMS,
        crate::project::PROJECT_FILE,
    )
}

/// "`a`", "`a` and `b`", "`a`, `b`, `c` and 4 more".
fn the_first_few(names: &[&str]) -> String {
    let quoted = |names: &[&str]| {
        let quoted: Vec<String> = (names.iter())
            .map(|name| format!("`{}`", crate::names::shown(name)))
            .collect();
        quoted.join(", ")
    };
    match names {
        [] | [_] => quoted(names),
        [first @ .., last] if names.len() <= 3 => {
            format!("{} and {}", quoted(first), quoted(&[last]))
        }
        _ => format!("{} and {} more", quoted(&names[..3]), names.len() - 3),
    }
}

/// What is said of something that a header, or a path of the text, is warned of ([`crate::session::ModuleReport::header_warnings`]).
pub fn header_warning_text(w: &crate::scope::HeaderWarning) -> String {
    match w {
        crate::scope::HeaderWarning::Covered(c) => covered_names_text(c),
    }
}

/// What is said of something that a session warns of in a native extension ([`crate::elab::Table::native_warnings`]).
pub fn native_warning_text(w: &crate::session::native_walk::NativeWarning) -> String {
    use crate::session::native_walk::Met;
    let shown = |name: &str| format!("`{}`", crate::names::shown(name));
    let listed = |names: &[std::sync::Arc<str>]| {
        let all: Vec<String> = names.iter().map(|name| shown(name)).collect();
        all.join(", ")
    };
    let head = format!(
        "native extension `{}`, operation {}",
        w.extension,
        shown(&w.operation)
    );
    let page = "antt's docs/native-extensions.md";
    let reaches = |name: &str, which: &str, remedy: &str| {
        let through = match w.through.is_empty() {
            true => String::new(),
            false => format!("through {} ", listed(&w.through)),
        };
        format!(
            "{head}: at literals antt takes the extension's answer and does not compare it with the operation's definition, which may get stuck there: {through}it reaches {}, {which}. Where the operation is unfolded, equality may then fail to be transitive, and a term may lose its type as it computes ({page}, duty 7). {remedy}",
            shown(name)
        )
    };
    let alone = format!(
        "By itself this breaks nothing. It means that, if the operation's definition ever gets stuck, equality fails to be transitive in users' files and not only in the extension's module ({page}, duty 8)."
    );
    match &w.met {
        Met::Assumed { name } => reaches(
            name,
            "which has no body: it is an axiom, or has holes",
            &format!("Define {}, or write the operation without it.", shown(name)),
        ),
        Met::Abstract { name } => reaches(
            name,
            "which is abstract and which the operation does not unfold",
            &format!(
                "Mark {} `abbrev`, or name it on the operation's `unfolding` line, or write the operation without it.",
                shown(name)
            ),
        ),
        Met::Symbol { name } => reaches(
            name,
            "a proposition symbol that does not hold where the operation is unfolded",
            "Take the symbol out of the definition, or seal the operation under it too.",
        ),
        Met::OpenedOutside { by } => format!(
            "{head}: a text outside the extension's module can unfold the operation, by an `unfolding` line that names {}. {alone} Take `unfoldable` off, and export lemmas.",
            listed(by)
        ),
        Met::NotAbstract => format!(
            "{head}: the operation is not abstract, so it equals its definition in every file. {alone} Take `abbrev` off the operation, and export lemmas."
        ),
    }
}

/// The report's `trust.native_warnings` (docs/elaborator/s7-report-and-formatter.md, §7.1): what a session warns of in its native extensions
/// ([`crate::elab::Table::native_warnings`]), each with its kind, its names as data and its words. Every name is the kernel's whole name. `met` is what the
/// operation's definition reaches, and `by` the definitions that an `unfolding` line outside the module can name: a kind has one of the two, or neither.
pub fn native_warnings_json(warnings: &[crate::session::native_walk::NativeWarning]) -> Value {
    use crate::session::native_walk::Met;
    fn listed(names: &[std::sync::Arc<str>]) -> Vec<&str> {
        names.iter().map(|name| &**name).collect()
    }
    (warnings.iter())
        .map(|w| {
            let mut j = json!({
                "kind": w.met.kind(),
                "extension": w.extension,
                "operation": &*w.operation,
                "through": listed(&w.through),
                "message": native_warning_text(w),
            });
            match &w.met {
                Met::Assumed { name } | Met::Abstract { name } | Met::Symbol { name } => {
                    j["met"] = (&**name).into();
                }
                Met::OpenedOutside { by } => j["by"] = listed(by).into(),
                Met::NotAbstract => {}
            }
            j
        })
        .collect()
}

/// How many of the names that are covered a warning's words show ([`covered_names_text`]). The others are counted: a record may have thousands of fields.
const COVERED_SHOWN: usize = 3;

/// What is said of a spelling that a header gives both to an item and to a module, where members of the item cover names of the module.
/// The second way out holds in every text: a written line that names the module brings the module alone, so under another name it leaves the spelling to
/// the item; and beside a glob that brings both, such a line covers the glob's row for the module. The first, the whole path behind `package.`, holds where the file's library
/// declares the module's library. A module that another library's table passed on may come from a library that is not declared: there the whole path is refused.
fn covered_names_text(c: &crate::scope::Covered) -> String {
    let (q, module) = (
        match c.rooted {
            true => crate::names::written_behind_package(&c.spelling).into(),
            false => crate::names::shown(&c.spelling),
        },
        crate::names::written(&c.module),
    );
    let each = |write: &dyn Fn(&str) -> String| {
        let shown: Vec<String> = (c.names.iter().take(COVERED_SHOWN))
            .map(|x| write(&crate::names::shown(x)))
            .collect();
        shown.join(", ")
    };
    let (dotted, rooted) = (
        each(&|x| format!("`{q}.{x}`")),
        each(&|x| format!("`package.{module}.{x}`")),
    );
    let (more, so_on) = match c.names.len().saturating_sub(COVERED_SHOWN) {
        0 => (String::new(), ""),
        more => (
            format!(" and {more} more (antt's JSON report has them all, under `header_warnings`)"),
            " and so on",
        ),
    };
    let (means, that) = match c.names.len() {
        1 => (format!("means the member of `{q}`, not the name"), "that"),
        _ => (format!("mean members of `{q}`, not the names"), "those"),
    };
    let as_a_module = match c.rooted {
        true => q.clone(),
        false => crate::names::written(&c.spelling),
    };
    match &c.through {
        // (a named block of the file itself)
        Some(_) if !c.spelling.contains('.') => format!(
            "{dotted}{more} {means} in the block `mod {q} … where`: to reach {that}, give another name in the block"
        ),
        None => format!(
            "{dotted}{more} {means} of the module `{module}`, which is brought in as `{as_a_module}` too: for {that}, write {rooted}{so_on}, or bring the module in `as` another name"
        ),
        // (It is another module's header that gives the name to both. First the way that holds wherever a `use` path can begin as the path does: a line that ends at the shared name, with no
        // braces, brings the module alone. The module's own whole path may be closed to this file, by a private `mod` line or a library that is not declared.)
        Some(through) => format!(
            "{dotted}{more} {means} of the module `{module}`, which the module `{}` passes on under the same name: for {that}, bring the module in under another name, `use {q} as …`, or write {rooted}{so_on} if that module can be named from here",
            crate::names::written(through)
        ),
    }
}

/// [`constraint_text`] with each side abridged ([`TRIED_CAP`]): what a `tried:` line shows, in
/// `antt check`'s text and in the editor.
pub fn tried_text(c: &ConstraintRef) -> String {
    let short = |side: &str| elide_middle_at(side, TRIED_CAP.0, TRIED_CAP.1);
    constraint_text(&ConstraintRef {
        lhs: short(&c.lhs),
        rhs: short(&c.rhs),
        ..c.clone()
    })
}

/// The note on an unsolved blank whose type, as [`edit_text`] quotes it, shows variables that the text at the blank cannot write: the open `places` of sections, and other `variables`. None
/// if there are none.
pub(crate) fn out_of_scope_at_a_blank(variables: &[String], places: &[String]) -> Option<String> {
    let ticked = |names: &[String]| {
        let each = names
            .iter()
            .map(|name| format!("`{}`", crate::names::shown(name)));
        each.collect::<Vec<_>>().join(", ")
    };
    let (are, them, their) = match variables.len() {
        1 => ("is", "it", "its"),
        _ => ("are", "them", "their"),
    };
    let passed_over = (!variables.is_empty()).then(|| format!(
        "{} {are} not in scope at the blank, so that type does not paste back as it stands: first give {them} a name of {their} own where the text passes {them} over, as `_` or an implicit argument, or rename what hides {them}",
        ticked(variables)
    ));
    let stand = match places.len() {
        1 => {
            "stands for the open place of a section, which has no name in the text, so that type does not paste back as it stands: to name it, write the section as a λ"
        }
        _ => {
            "stand for open places of sections, which have no names in the text, so that type does not paste back as it stands: to name one, write its section as a λ"
        }
    };
    let open = (!places.is_empty()).then(|| format!("{} {stand}", ticked(places)));
    let both: Vec<String> = passed_over.into_iter().chain(open).collect();
    (!both.is_empty()).then(|| both.join("; "))
}

/// The edit in words: `map {B = ▢} with ▢ : Type 0`, or for a bare `▢` (a placeholder)
/// "a term of type `T` in place of `_`".
pub fn edit_text(e: &Edit) -> String {
    if e.edit == "▢" {
        format!("a term of type `{}` in place of `_`", e.slot_type.glued)
    } else {
        format!("{} with ▢ : {}", e.edit, e.slot_type.glued)
    }
}

pub fn constraint_text(c: &ConstraintRef) -> String {
    let under = c
        .under
        .as_ref()
        .map_or(String::new(), |u| format!(" under `{u}`"));
    let pair = match c.kind {
        ConstraintKind::Universe => {
            format!("the universe of {}'s solution ≟ `{}`", c.lhs, c.rhs)
        }
        _ => format!("`{}` ≟ `{}`", c.lhs, c.rhs),
    };
    let why = match (c.kind, &c.stuck) {
        // (the universe of a solution that still mentions an undetermined metavariable)
        (ConstraintKind::Universe, Stuck::TypeNotKnown) => {
            "the solution still mentions an undetermined metavariable, so its universe cannot be read yet".to_string()
        }
        (_, s) => stuck_words(s),
    };
    format!("{pair}{under}: {why}")
}

/// The stuck reason in words, for the text.
pub fn stuck_words(s: &Stuck) -> String {
    match s {
        Stuck::NonPatternSpine => {
            "the metavariable is applied to something other than distinct variables".into()
        }
        Stuck::NonLinear => "a variable occurs twice among the metavariable's arguments".into(),
        Stuck::FlexFlex => "both sides are undetermined".into(),
        Stuck::Scope => "the other side mentions a variable the metavariable may not use, under something not yet determined".into(),
        Stuck::Occurs => "the other side mentions the metavariable itself, under something not yet determined".into(),
        Stuck::ScopeUnread => "the other side mentions a variable the metavariable may not use, but only where the comparison does not look, or may yet turn out not to (beneath a position whose type has one element or is not yet known to have more, in a cofibration whose truth does not depend on it, or in a native call that has not computed yet), so this neither determines the metavariable nor rules it out".into(),
        Stuck::OccursUnread => "the other side mentions the metavariable itself, but only where the comparison does not look, or may yet turn out not to (beneath a position whose type has one element or is not yet known to have more, or in a native call that has not computed yet), so this neither determines the metavariable nor rules it out".into(),
        Stuck::UnderFace(_) => "it holds only on a face (a condition like `i = 0`), which does not determine the metavariable elsewhere".into(),
        Stuck::UnfoldedSince => "it holds inside an `unfold … in`, where more is unfolded than where the metavariable stands, so it does not determine it".into(),
        Stuck::LevelNonUnitary => "a level equation only a later solution can decide".into(),
        Stuck::PruneIllTyped => {
            "pruning the arguments it cannot depend on would leave an ill-typed metavariable".into()
        }
        Stuck::TypeNotKnown => "the type the two sides are compared at is not yet determined".into(),
        Stuck::StuckElimination => "one side cannot compute until a metavariable is solved".into(),
        Stuck::NotInvertible => {
            "the metavariable stands under an elimination the solver does not invert".into()
        }
        Stuck::Hole => "it meets a hole, which is never solved".into(),
        Stuck::TermWaits => "it waits for a term that is itself not yet known to have the type expected of it".into(),
        Stuck::Deferred => "no solver decides it".into(),
    }
}

// ------------------------------------------------------------------------------ JSON

use serde_json::{Value, json};

/// What the KERNEL holds for one declaration of a checked file, for `antt report`'s `kernel` and
/// `depends_on` fields: the content hashes of its kernel items and the items the declaration's terms
/// name. The hashes are made of what the kernel holds (`antt_text::digest`), and the `mentions` are the kernel's own; which items stand
/// under a declaration is decided here, as said at [`kernel_views`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KernelView {
    /// `def`, `data` or `record`
    pub item: &'static str,
    /// the kernel's name for what was declared: the declared name, after the module's name and a
    /// dot when the file is a module of a project; for a sort of a `mutual` data block, that
    /// sort's own name
    pub name: String,
    /// for a data declaration, the kernel names of all its sorts in order: the sorts of one
    /// `mutual` block are ONE kernel item with one hash, which other declarations' `depends_on`
    /// names by the first; empty for a definition or a record
    pub sorts: Vec<String>,
    /// a definition's interface hash (its level arity and type); a data or record declaration's
    /// one hash (its whole signature: names, universe, constructors or fields, derived terms)
    pub interface_hash: String,
    /// a definition's body hash; `None` for one admitted by its signature alone, and for a data
    /// or record declaration (which has no body)
    pub body_hash: Option<String>,
    /// the definitions the report lists as the declaration's `auxiliary` entries (a shared
    /// implicit `f.@0`, a lifted `where`-function `f.@where.g`, a compiled case), in that order and
    /// under the same names, each with its own interface hash and body hash; one the kernel does
    /// not hold is left out (none should be: where `depends_on_holes` is worked out, that is a panic)
    pub auxiliaries: Vec<(String, String, Option<String>)>,
    /// the kernel names of every OTHER admitted item that the declaration's kernel items (the
    /// item itself and those auxiliaries) mention directly, sorted; a data declaration is named
    /// by its first sort, an auxiliary of another declaration by its own name, but for a twin, which goes by its `abbrev`'s
    pub depends_on: Vec<String>,
}

/// The kernel's name for the definition `d`, as `depends_on` has it: asked when the check is over, for what `antt report` shows
/// ([`crate::elab::modules::Carried`]).
pub fn definition_name(
    checked: &crate::session::Checked,
    d: antt_terms::syntax::DefId,
) -> Option<String> {
    let items = crate::items::KernelItems::of(&checked.globals);
    (items.name_of(antt_terms::globals::ItemRef::Def(d))).map(|n| n.to_string())
}

/// [`KernelView`] for each of `checked`'s own declarations, in their order; `None` where the
/// kernel holds nothing for the declaration. A declaration's item is the one the elaborator's
/// table records at the declaring name's place (the rule `session.rs`'s `depends_on_holes` uses:
/// exact, so a refused second declaration of a name does not get the first one's item), and its
/// auxiliaries are the definitions its report already lists
/// ([`crate::session::DeclReport::auxiliary`]), by those names. The definitions GENERATED under a
/// declaration's name (a record's field functions, a data type's `ap_c`, `NoConfusion` and
/// `Below` families) have no entry of their own and are not followed.
pub fn kernel_views(checked: &crate::session::Checked) -> Vec<Option<KernelView>> {
    kernel_views_of(
        &checked.globals,
        &checked.table,
        checked.file,
        &checked.decls,
    )
}

/// [`kernel_views`] for a LIBRARY session ([`crate::session::check_library`],
/// [`crate::session::check_modules`]): one list per module of `checked.modules`, in that order,
/// each aligned with the module's `decls`. A module that was taken from its checked file has
/// reports only of what is not simply admitted, an axiom say, and a view of one only if the kernel
/// holds it in this run: a client that wants every module's views keeps those of the run that
/// elaborated the module. A dependency library's
/// modules get their lists like the library's own.
pub fn library_kernel_views(
    checked: &crate::session::LibraryChecked,
) -> Vec<Vec<Option<KernelView>>> {
    (checked.modules.iter())
        .map(|m| kernel_views_of(&checked.globals, &checked.table, m.file, &m.decls))
        .collect()
}

/// [`kernel_views`] over the pieces every kind of session hands out: the kernel session, the
/// elaborator's table, and one file's id ([`crate::session::ModuleReport::file`]) with its declaration reports.
#[allow(
    clippy::disallowed_methods,
    clippy::disallowed_fields,
    reason = "it lists the kernel's items for a report, between groups or after the end, never inside a group's elaboration"
)]
pub fn kernel_views_of(
    g: &antt_terms::Globals,
    table: &crate::elab::Table,
    file: crate::scope::FileId,
    decls: &[crate::session::DeclReport],
) -> Vec<Option<KernelView>> {
    use crate::elab::KernelRef;
    use antt_terms::globals::{Def, DefBody, ItemRef};
    use antt_terms::syntax::DefId;
    // (a module loaded from its artifact has no reports: no pass over the table for it)
    if decls.is_empty() {
        return Vec::new();
    }
    let by_place = table.kernel_by_place(file);
    let name_of = |r: ItemRef| (crate::items::KernelItems::of(g).name_of(r)).map(|n| n.to_string());
    // (CONTENT hashes, which a renamed bound variable does not move: not the table's, which are the cache's)
    let content = antt_text::digest::Digests::default();
    let (kept, held) = (
        content.of(g),
        "there is a hash of every item that the kernel holds",
    );
    let hashes = |id: DefId, d: &Def| {
        let body = match d.body {
            DefBody::Checked(_) | DefBody::Withheld => {
                Some(kept.body_hash(id).expect(held).to_hex())
            }
            DefBody::Assumed | DefBody::Sealed | DefBody::Symbol(_) => None,
        };
        (kept.iface_hash(id).expect(held).to_hex(), body)
    };
    (decls.iter())
        .map(|rep| {
            // (a nameless report is a scope error outside any group: it declares nothing)
            if rep.name.is_empty() {
                return None;
            }
            let family: Vec<(DefId, &Def)> = (rep.auxiliary.iter())
                .filter_map(|a| g.lookup(&a.name))
                .filter_map(|id| Some((id, g.def(id)?)))
                .collect();
            let (item, name, sorts, interface_hash, body_hash, own_mentions): (
                _,
                String,
                Vec<String>,
                _,
                _,
                &[ItemRef],
            ) = match by_place.of(
                rep.span,
                &rep.name,
                rep.status == crate::session::Status::Admitted || rep.assumed,
            )? {
                KernelRef::Def(id) | KernelRef::Sealed(id) | KernelRef::Field(id) => {
                    let d = g.def(id)?;
                    let (i, b) = hashes(id, d);
                    ("def", d.name.to_string(), Vec::new(), i, b, &d.mentions)
                }
                KernelRef::Sort(s) => {
                    let d = g.data(s.data)?;
                    let sorts: Vec<String> = d.sorts.iter().map(|x| x.name.to_string()).collect();
                    let own = sorts.get(s.sort as usize)?.clone();
                    let hash = kept.data_hash(s.data).expect(held).to_hex();
                    ("data", own, sorts, hash, None, &d.mentions)
                }
                KernelRef::Con(c) => {
                    let d = g.data(c.data)?;
                    let sorts: Vec<String> = d.sorts.iter().map(|x| x.name.to_string()).collect();
                    let own = sorts.first()?.clone();
                    let hash = kept.data_hash(c.data).expect(held).to_hex();
                    ("data", own, sorts, hash, None, &d.mentions)
                }
                KernelRef::Record(id) => {
                    let r = g.record(id)?;
                    let name = r.name.to_string();
                    (
                        "record",
                        name,
                        Vec::new(),
                        kept.record_hash(id).expect(held).to_hex(),
                        None,
                        &r.mentions,
                    )
                }
                KernelRef::Set | KernelRef::Tactic(_) | KernelRef::Unadmitted => return None,
                // (of a module that was loaded by need: an axiom, say, that nothing asked for)
                KernelRef::Waiting(_) => return None,
            };
            let own = |n: &str| {
                n == name
                    || sorts.iter().any(|s| s == n)
                    || family.iter().any(|(_, a)| &*a.name == n)
            };
            let mut depends_on: Vec<String> = (own_mentions.iter())
                .chain(family.iter().flat_map(|(_, a)| a.mentions.iter()))
                .filter_map(|r| name_of(*r))
                // (a twin goes by the name of the `abbrev` that it holds the body of, which is what the text mentions)
                .map(|n| match crate::elab::twin::wrapper_name(&n) {
                    Some(wrapper) => wrapper.to_string(),
                    None => n,
                })
                .filter(|n| !own(n))
                .collect();
            depends_on.sort();
            depends_on.dedup();
            let auxiliaries = (family.iter())
                .map(|(id, a)| {
                    let (i, b) = hashes(*id, a);
                    (a.name.to_string(), i, b)
                })
                .collect();
            Some(KernelView {
                item,
                name,
                sorts,
                interface_hash,
                body_hash,
                auxiliaries,
                depends_on,
            })
        })
        .collect()
}

/// `antt report`'s `kernel` field for a declaration: the view's item, name and hashes with its
/// auxiliaries, or null.
pub fn kernel_json(v: Option<&KernelView>) -> Value {
    match v {
        None => Value::Null,
        Some(v) => json!({
            "item": v.item,
            "name": v.name,
            "sorts": v.sorts,
            "interface_hash": v.interface_hash,
            "body_hash": v.body_hash,
            "auxiliaries": v.auxiliaries.iter().map(|(n, i, b)| json!({
                "name": n, "interface_hash": i, "body_hash": b,
            })).collect::<Vec<_>>(),
        }),
    }
}

/// The report's `trust.plugins` (docs/elaborator/s7-report-and-formatter.md, §7.1): the plug-ins behind the run
/// ([`crate::session::Checked::plugins`]).
pub fn plugins_json(behind: &[crate::plugin::Behind]) -> Value {
    (behind.iter())
        .map(|b| json!({"root": b.root, "plugin": b.plugin, "modules": b.modules}))
        .collect()
}

/// §7.1's `Span` object for a span of `src` (named `file`). For the place of what a host built, a ticket, it has the host's own handle and no
/// line or byte; `handles` are the module's ([`crate::session::ModuleReport::handles`]).
pub fn span_json(
    file: &str,
    src: &str,
    lines: &LineMap,
    handles: &[crate::span::Handle],
    s: Span,
) -> Value {
    if let crate::span::Placed::Ticket(k) = s.placed() {
        return json!({"file": file, "handle": handles.get(k as usize).map(|h| h.0)});
    }
    let (l0, c0) = lines.line_col(src, s.start);
    let (l1, c1) = lines.line_col(src, s.end);
    json!({"file": file, "start": [l0, c0], "end": [l1, c1], "bytes": [s.start, s.end]})
}

/// [`span_json`] for the place `s` in the report of the module `m`, over whose `src` `lines` is. In a module that its plug-in builds, a written
/// place is said in the plug-in's terms: `handle` is its handle for the stretch ([`crate::plugin::Stretch`]), `bytes` are counted from the
/// stretch's first byte, and lines from its first line. Columns are the author's, since antt lays a stretch out at the author's column. What is
/// nowhere in such a module has the file alone.
pub fn place_json(file: &str, m: &crate::session::ModuleReport, lines: &LineMap, s: Span) -> Value {
    use crate::session::Placed;
    match m.placed(s) {
        Placed::Host(handle) => json!({"file": file, "handle": handle.0}),
        Placed::Written { stretch, bytes } => {
            // (where the stretch begins in the buffer)
            let from = s.start - bytes.start;
            let above = lines.line_col(&m.src, from).0 - lines.line_col(&m.src, 0).0;
            let (l0, c0) = lines.line_col(&m.src, from + bytes.start);
            let (l1, c1) = lines.line_col(&m.src, from + bytes.end);
            json!({
                "file": file,
                "handle": stretch.0,
                "start": [l0 - above, c0],
                "end": [l1 - above, c1],
                "bytes": [bytes.start, bytes.end],
            })
        }
        // (of a built module's buffer no place is handed out)
        Placed::Nowhere if m.plugin.as_ref().is_some_and(|p| p.built.is_some()) => {
            json!({"file": file})
        }
        Placed::Text(_) | Placed::Nowhere => span_json(file, &m.src, lines, &m.handles, s),
    }
}

pub fn shown_json(s: &Shown) -> Value {
    let mut o = match &s.normal {
        None => json!({"glued": s.glued}),
        Some(n) => json!({"glued": s.glued, "normal": n}),
    };
    if s.cut {
        o["abridged"] = json!(true);
    }
    if let Some(stated) = &s.stated {
        o["stated"] = json!(stated);
    }
    o
}

fn part_json(part: &crate::elab::error::PartOfTheGoal, span: &dyn Fn(Span) -> Value) -> Value {
    json!({
        "kind": "part-of-the-goal",
        "of": part.of,
        "place": part.place,
        "span": span(part.at),
        "stated": &*part.stated.print(),
        "computed": part.computed.as_ref().map(crate::message::antt_syntax::part),
    })
}

pub fn goal_json(g: &Goal, span: &dyn Fn(Span) -> Value) -> Value {
    let entry = |e: &Entry| {
        let mut entry = json!({
            // (as a text writes it, `«use»`)
            "name": crate::names::shown(&e.name),
            "kind": e.kind.name(),
            "type": e.ty.as_ref().map(shown_json),
            "value": e.value.as_ref().map(shown_json),
            "in_scope": e.in_scope,
            "note": e.note,
        });
        // (absent where the type stands on one line)
        if let Some(lines) = &e.ty_lines {
            entry["type_lines"] = json!(lines);
        }
        if let Some(lines) = &e.value_lines {
            entry["value_lines"] = json!(lines);
        }
        entry
    };
    let mut o = json!({
        "id": g.id,
        "name": g.name,
        "span": span(g.span),
        "context": g.context.iter().map(entry).collect::<Vec<_>>(),
        "cofibration": g.cofibration,
        "goal": g.goal.as_ref().map(shown_json),
        "boundary": g.boundary.iter().map(|f| {
            let shown = f.term.as_ref().map(shown_json);
            // (`call` is absent where the face is listed by its value)
            let mut face = match f.is_the_call {
                true => json!({"face": f.face, "term": null, "call": shown}),
                false => json!({"face": f.face, "term": shown}),
            };
            // (absent where the value stands on one line)
            if let Some(lines) = &f.lines {
                face["lines"] = json!(lines);
            }
            face
        }).collect::<Vec<_>>(),
        "probe": g.probe.as_ref().map(|p| {
            // (the probe's words abridged as an error's message is: `message_json`)
            let error = p.error.as_deref().map(abridged);
            let mut cut = error.as_deref() != p.error.as_deref();
            let mut o = json!({"fits": p.fits, "error": error});
            // the same error as data, beside the message: absent when it fits
            if let Some(r) = &p.refusal {
                let mut d = json!({"kind": r.kind.name(), "span": span(r.span)});
                if !r.related.is_empty() {
                    d["related"] = (r.related.iter())
                        .map(|x| related_json(x, span))
                        .collect::<Vec<_>>()
                        .into();
                }
                cut |= sides_json(&mut d, r.expected.as_deref(), r.actual.as_deref());
                o["refusal"] = d;
            }
            if let Some(u) = &p.unchecked {
                let shown = abridged(u);
                cut |= shown != *u;
                o["unchecked"] = json!(shown);
            }
            // (absent where nothing of that text waits for a hole outside the contents)
            if !p.owed.is_empty() {
                o["owed"] = (p.owed.iter())
                    .map(|w| json!({"site": span(w.site), "text": w.text}))
                    .collect::<Vec<_>>()
                    .into();
            }
            if cut {
                o["abridged"] = json!(true);
            }
            o
        }),
        "unreachable": g.unreachable,
        "normal_note": g.normal_note,
        "computed": g.computed,
    });
    if !g.parts.0.is_empty() {
        let part = |it: &crate::elab::error::PartOfTheGoal| part_json(it, span);
        o["parts"] = json!(g.parts.0.iter().map(part).collect::<Vec<_>>());
    }
    // (absent where the text unfolds nothing)
    if !g.unfolding.is_empty() {
        o["unfolding"] = json!(g.unfolding);
    }
    // (absent where no `open` line is in force)
    if !g.opened.is_empty() || g.opened_left_out > 0 {
        o["opened"] = json!(g.opened.iter().map(entry).collect::<Vec<_>>());
        o["opened_left_out"] = json!(g.opened_left_out);
    }
    // (absent where the text binds no record)
    if !g.records.is_empty() {
        let record = |r: &RecordInScope| {
            let field = |f: &FieldLine| {
                let names = |only_instances: bool| {
                    let these = (f.implicit.iter()).filter(|b| b.instance || !only_instances);
                    these.map(|b| &*b.name).collect::<Vec<_>>()
                };
                let mut line = json!({"labels": f.labels, "term": r.term(f), "type": shown_json(&f.ty), "implicit": names(false)});
                if f.implicit.iter().any(|b| b.instance) {
                    line["instance"] = json!(names(true));
                }
                line
            };
            json!({
                "variable": crate::names::shown(&r.variable),
                "module": r.module,
                "record": r.record,
                "fields": r.fields.iter().map(field).collect::<Vec<_>>(),
                "left_out": r.left_out,
            })
        };
        o["records"] = json!(g.records.iter().map(record).collect::<Vec<_>>());
    }
    // (absent where the goal is printed on one line)
    if let Some(laid) = &g.by_shape {
        o["by_shape"] = json!({
            "lines": laid.lines,
            "whole": laid.whole,
            "out_of_scope": laid.out_of_scope,
            "in_marks": laid.in_marks,
        });
    }
    // (absent where there are none)
    if let Some(lines) = &g.stated_lines {
        o["stated_lines"] = json!(lines);
    }
    if let Some(lines) = &g.unfolded_lines {
        o["unfolded_lines"] = json!(lines);
    }
    // (absent where there are none)
    if !g.uses.is_empty() {
        o["uses"] = g.uses.iter().map(crate::names::use_line).collect();
    }
    if g.left_blank {
        o["left_blank"] = true.into();
    }
    if !g.stated_from.is_empty() {
        o["stated_from"] = json!(g.stated_from);
    }
    // (absent where there are none, or they are not known)
    if let Some(projections) = g.projections.as_ref().filter(|all| !all.is_empty()) {
        o["projections"] = (projections.iter())
            .map(|p| json!({"variable": p.variable, "labels": p.labels}))
            .collect::<Vec<_>>()
            .into();
    }
    // (absent where no other hole is shown)
    if !g.shows.is_empty() {
        o["shows"] = (g.shows.iter())
            .map(|h| json!({"shown_as": format!("?{}", h.number), "name": h.name, "site": span(h.at)}))
            .collect::<Vec<_>>()
            .into();
    }
    // (absent where nothing waits for the hole)
    if !g.waiting.is_empty() {
        o["waiting"] = (g.waiting.iter())
            .map(|w| json!({"site": span(w.site), "text": w.text}))
            .collect::<Vec<_>>()
            .into();
    }
    // (absent where no blank belongs to the hole)
    if !g.decides.is_empty() {
        o["decides"] = (g.decides.iter())
            .map(|blank| obligation_json(blank, span))
            .collect::<Vec<_>>()
            .into();
    }
    o
}

/// One entry of an error's `related` (s7 §7.2): a place its message's legend names, as data.
pub fn related_json(r: &crate::elab::error::Related, span: &dyn Fn(Span) -> Value) -> Value {
    use crate::elab::error::Related;
    match r {
        Related::Introduced { name, describe, at } => json!({
            "kind": "metavariable-introduced",
            "name": name,
            "describe": describe,
            "span": span(*at),
        }),
        Related::Decided { placeholder, by } => json!({
            "kind": "placeholder-decided",
            "span": span(*placeholder),
            "by": span(*by),
        }),
        Related::Clause { at } => json!({
            "kind": "clause",
            "span": span(*at),
        }),
        Related::Pattern { at } => json!({
            "kind": "pattern",
            "span": span(*at),
        }),
        Related::Abstract { definition } | Related::Guessed { definition } => json!({
            "kind": "does-not-unfold",
            "definition": definition,
        }),
        Related::Unlike { sides, places } => json!({
            "kind": "only-difference",
            "sides": sides.iter().map(|(is, half)| json!({"is": is, "text": &*half.print()})).collect::<Vec<_>>(),
            "places": places,
        }),
        Related::RefusedAt {
            sides,
            beneath,
            waits_for,
        } => json!({
            "kind": "refused-at",
            "sides": sides.iter().flat_map(|sides| sides.iter()).map(|(is, half)| json!({"is": is, "text": &*half.print()})).collect::<Vec<_>>(),
            "beneath": beneath,
            "waits_for": waits_for,
        }),
        Related::NotInScope { name } => json!({
            "kind": "not-in-scope",
            "name": name,
        }),
        Related::Beneath { binders } => json!({
            "kind": "beneath",
            "binders": binders,
        }),
        Related::PartOfTheGoal(part) => part_json(part, span),
        Related::PartLeft(part) => json!({
            "kind": "part-left",
            "binders": part.binders.iter().map(|(name, ty)| json!({"name": name, "type": crate::message::antt_syntax::part(ty)})).collect::<Vec<_>>(),
            "stated": &*part.stated.print(),
            "computed": part.computed.as_ref().map(crate::message::antt_syntax::part),
            "normal": part.normal.as_ref().map(crate::message::antt_syntax::part),
            "within": part.within.as_ref().map(|(under, record)| json!({"under": under, "record": crate::message::antt_syntax::part(record)})),
        }),
        Related::HeadOf(head) => json!({
            "kind": "head-of",
            "shown": crate::message::antt_syntax::term(head.shown.plain()),
            "call": head.call.as_ref().map(call_json),
        }),
    }
}

fn call_json(call: &crate::elab::error::Call) -> Value {
    use crate::elab::error::Then;
    let step = |it: &Then| match it {
        Then::Argument { term, call } => {
            let term = term.as_ref().map(|it| it.print().into_text());
            json!({"argument": term, "call": call.as_ref().map(call_json)})
        }
        Then::Field(label) => json!({"field": label}),
    };
    let (item, levels) = call.item();
    json!({"item": item, "levels": levels, "then": Vec::from_iter(call.then.iter().map(step))})
}

/// An [`Origin`] as the report's JSON.
fn origin_json(origin: &Origin, span: &dyn Fn(Span) -> Value) -> Value {
    json!({
        "kind": origin.kind.name(),
        // (both as a text writes them, as `describe` beside them does)
        "head": origin.head.as_ref().map(crate::names::shown),
        "binder": origin.binder.as_ref().map(crate::names::shown),
        "from": origin.from,
        "site": span(origin.site),
        "describe": origin.describe,
    })
}

pub fn own_row_json(row: &OwnRow, span: &dyn Fn(Span) -> Value) -> Value {
    json!({
        "doing": row.doing,
        "origin": row.whose.as_ref().map(|origin| origin_json(origin, span)),
        "span": row.whose.as_ref().map(|origin| span(origin.site)),
        "steps": row.steps,
        "largest": row.term.map(|(nodes, written_out)| json!({
            "term": if row.whose.is_some() { "found" } else { "term" },
            "nodes": nodes,
            "nodes_are_a_floor": written_out.is_none(),
            "written_out_at_most": written_out.filter(|it| *it < 10u64.pow(15)),
        })),
    })
}

pub fn obligation_json(o: &Obligation, span: &dyn Fn(Span) -> Value) -> Value {
    json!({
        "id": o.id,
        "span": span(o.span),
        "origin": origin_json(&o.origin, span),
        "type": shown_json(&o.ty),
        "constraints": o.constraints.iter().map(|c| {
            let mut j = json!({
                "kind": c.kind.name(),
                "lhs": c.lhs,
                "rhs": c.rhs,
                "under": c.under,
                "site": span(c.site),
                "stuck": c.stuck.name(),
            });
            if c.cut {
                j["abridged"] = json!(true);
            }
            j
        }).collect::<Vec<_>>(),
        "decided_by": o.decided_by.iter().map(|e| json!({
            "edit": e.edit,
            "at": span(e.at),
            "slot_type": shown_json(&e.slot_type),
        })).collect::<Vec<_>>(),
        "note": o.note,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        SHOWN_CAP, SPAN_CAP, SUMMARY_CAP, WaitedFor, Waits, abridged, advice_json, message_json,
        metavariables_shown, metavariables_shown_within, note_kind, summary, waited_for_text,
        waiting_more_text, waiting_note, waiting_note_text, where_they_differ,
    };
    use crate::span::Span;

    /// [`where_they_differ`] case by case. `{H}` and `{L}` stand for long names, which make a text
    /// long enough to get a clause, and `{CUT}` for the printer's mark on a text that it cut.
    #[test]
    fn where_two_printed_terms_differ() {
        let written = |s: &str| {
            s.replace(
                "{H}",
                "mathlib.Mathlib.Order.Lat.◌≡◌ {0} mathlib.Core.Nat.ℕ",
            )
            .replace("{L}", "Algebra.Structures.CommutativeMonoid")
            .replace("{CUT}", antt_text::print::CUT_MARKER)
        };
        // (each row that fails, with what is said and what was to be said)
        let mut wrong: Vec<String> = Vec::new();
        for (expected, found, said) in [
            // a binder apart from its label on one side alone is no difference, also where the other side's label is its record's last
            (
                "{H} record {x : A; y : B x; z : C}",
                "{H} record {x as x' : A; y : B x'; z : D}",
                "as printed, the two types differ only where one has `C` (expected), right after `… {0} mathlib.Core.Nat.ℕ record {x : A; y : B x; z :`, and the other has `D` (found): ",
            ),
            (
                "{H} record {x : A}",
                "{H} record {x as x' : D; y : B x}",
                "as printed, the two types differ only where one has `A` (expected), right after `{H} record {x :`, and the other has `D; y : B x` (found): ",
            ),
            // one part differs, and nothing else
            (
                "{H} (hf n) zero",
                "{H} (hf n) (hf n)",
                "as printed, the two types differ only where one has `zero` (expected), right after `{H} (hf n)`, and the other has `(hf n)` (found): ",
            ),
            (
                "F {0, 0} {L} {L}",
                "F {0, 1} {L} {L}",
                "as printed, the two types differ only where one has `0` (expected), right after `F {0,`, and the other has `1` (found): ",
            ),
            (
                "{L}·snd x {L}",
                "{L}·fst x {L}",
                "as printed, the two types differ only where one has `{L}·snd` (expected), at the start, and the other has `{L}·fst` (found): ",
            ),
            // the names that a λ binds past an implicit binder, or in one, are bound names too: two sides that spell them unlike do not differ there
            (
                "P {L} (record {m = λ {A} a. f a zero})",
                "P {L} (record {m = λ {A} b. f b one})",
                "as printed, the two types differ only where one has `zero` (expected), right after `P {L} (record {m = λ {A} a. f a`, and the other has `one` (found): ",
            ),
            (
                "P {L} (λ {B = a} (x : N) y. f a x y zero)",
                "P {L} (λ {B = c} (u : N) v. f c u v one)",
                "as printed, the two types differ only where one has `zero` (expected), right after `P {L} (λ {B = a} (x : N) y. f a x y`, and the other has `one` (found): ",
            ),
            // (the run ends at a full stop that stands alone, behind a binder with its type: what follows is the body)
            (
                "P {L} (λ (x : N). f x zero)",
                "P {L} (λ (u : N). g u zero)",
                "as printed, the two types differ only where one has `f` (expected), right after `P {L} (λ (x : N).`, and the other has `g` (found): ",
            ),
            // more than one part differs: "first", never "only"
            (
                "{H} a b",
                "{H} b a",
                "as printed, the two types first differ where one has `a` (expected), right after `{H}`, and the other has `b` (found): ",
            ),
            (
                "{H} (f a) (g c)",
                "{H} (f x) (g y)",
                "as printed, the two types first differ where one has `a` (expected), right after `{H} (f`, and the other has `x` (found): ",
            ),
            // the sides fall out of step: the rest of the group, or both groups whole where one ends
            (
                "(x : {L}) → B x",
                "(x : {L}) → {L}",
                "as printed, the two types differ only where one has `B x` (expected), right after `(x : {L}) →`, and the other has `{L}` (found), the one beneath the binder `x`: ",
            ),
            (
                "{H} (f x y) z",
                "{H} (f x) z",
                "as printed, the two types differ only where one has `(f x y)` (expected), right after `{H}`, and the other has `(f x)` (found): ",
            ),
            (
                "F {0, 1} {L} {L}",
                "F {0} {L} {L}",
                "as printed, the two types differ only where one has `{0, 1}` (expected), right after `F`, and the other has `{0}` (found): ",
            ),
            // a projection stands after its brackets, and belongs to the part
            (
                "{H} (g a).0 {L}",
                "{H} (f a b) {L}",
                "as printed, the two types differ only where one has `(g a).0` (expected), right after `{H}`, and the other has `(f a b)` (found): ",
            ),
            (
                "{H} (g a).0 y {L}",
                "{H} x y {L}",
                "as printed, the two types differ only where one has `(g a).0` (expected), right after `{H}`, and the other has `x` (found): ",
            ),
            (
                "{H} (g a).0 {L}",
                "{H} (g b).0 {L}",
                "as printed, the two types differ only where one has `a` (expected), right after `{H} (g`, and the other has `b` (found): ",
            ),
            (
                "({H} a {L}).0",
                "({H} b {L}).1",
                "as printed, the two types first differ where one has `a` (expected), right after `({H}`, and the other has `b` (found): ",
            ),
            // an operator stands after its first operand: two groups with other operators are what differs, and no half reaches beyond an operand
            (
                "{H} (e (lf a) && e (lf b)) tt",
                "{H} (e (nd (lf a) (lf b))) ff",
                "as printed, the two types first differ where one has `e (lf a) && e (lf b)` (expected), right after `{H} (`, and the other has `e (nd (lf a) (lf b))` (found): ",
            ),
            (
                "{H} (e (lf a) ⊕ c) {L}",
                "{H} (e (lf a) c) {L}",
                "as printed, the two types differ only where one has `e (lf a) ⊕ c` (expected), right after `{H} (`, and the other has `e (lf a) c` (found): ",
            ),
            (
                "{H} (f a b + c) {L}",
                "{H} (f a + c) {L}",
                "as printed, the two types differ only where one has `f a b` (expected), right after `{H} (`, and the other has `f a` (found): ",
            ),
            (
                "{H} (f a + g b c) {L}",
                "{H} (f a + g x) {L}",
                "as printed, the two types differ only where one has `b c` (expected), right after `{H} (f a + g`, and the other has `x` (found): ",
            ),
            (
                "{H} (a + b * c) {L}",
                "{H} (a + d * c) {L}",
                "as printed, the two types differ only where one has `b` (expected), right after `{H} (a +`, and the other has `d` (found): ",
            ),
            (
                "{H} (a + b) {L}",
                "{H} (a * b) {L}",
                "as printed, the two types differ only where one has `a + b` (expected), right after `{H} (`, and the other has `a * b` (found): ",
            ),
            // (after an operator that both have, the halves begin behind it)
            (
                "{L} ≡ 1 ∷ 2 ∷ {L}",
                "{L} ≡ keep {L}",
                "as printed, the two types differ only where one has `1 ∷ 2 ∷ {L}` (expected), right after `{L} ≡`, and the other has `keep {L}` (found): ",
            ),
            (
                "{L} ≡ e (lf a) && e (lf {L})",
                "{L} ≡ e (nd (lf a) (lf {L}))",
                "as printed, the two types differ only where one has `e (lf a) && e (lf {L})` (expected), right after `{L} ≡`, and the other has `e (nd (lf a) (lf {L}))` (found): ",
            ),
            // (what comes after the operator that ends the operand is not asked)
            (
                "(x : {L}) → (y : {L}) → {L}",
                "(x : {H}) → {L}",
                "as printed, the two types first differ where one has `{L}` (expected), right after `(x :`, and the other has `{H}` (found): ",
            ),
            (
                "{H} (a + b + c) {L}",
                "{H} (d + b) {L}",
                "as printed, the two types differ only where one has `a + b + c` (expected), right after `{H} (`, and the other has `d + b` (found): ",
            ),
            // (the two go on with other operators: from the operand on)
            (
                "{H} F {κ' ⊔ κ'' ⊔ ℓ ⊔ ℓ'} {L} x",
                "{H} F {κ'' ⊔ ℓ} {L} y",
                "as printed, the two types first differ where one has `κ' ⊔ κ'' ⊔ ℓ ⊔ ℓ'` (expected), right after `{H} F {`, and the other has `κ'' ⊔ ℓ` (found): ",
            ),
            // (two operands differ: the halves take in both, with the operator)
            (
                "f {L} {L} ≡ b / a",
                "f {L} {L} ≡ a ⁻¹ / b ⁻¹",
                "as printed, the two types differ only where one has `b / a` (expected), right after `f {L} {L} ≡`, and the other has `a ⁻¹ / b ⁻¹` (found): ",
            ),
            // (a list of items is read as it was: no operator is looked for in a record value, a tuple or a system)
            (
                "{H} record {val = 𝟙; inv = {L}; law = a + b}",
                "{H} record {val = h x; inv = {L}; law = a * b}",
                "as printed, the two types differ only where one has `𝟙; inv = {L}; law = a + b` (expected), right after `{H} record {val =`, and the other has `h x; inv = {L}; law = a * b` (found): ",
            ),
            (
                "{H} (a × b, {L})",
                "{H} (a × (b × c), {L})",
                "as printed, the two types differ only where one has `b` (expected), right after `{H} (a ×`, and the other has `(b × c)` (found): ",
            ),
            // (halves are not widened to the two texts whole, which would say nothing: a variable that is wrong twice keeps its pointer)
            (
                "S x ≡ T x {L} {L}",
                "S y ≡ T y {L} {L}",
                "as printed, the two types first differ where one has `x` (expected), right after `S`, and the other has `y` (found): ",
            ),
            (
                "M {L} → {L} → C",
                "M {H} → D",
                "as printed, the two types first differ where one has `{L}` (expected), right after `M`, and the other has `{H}` (found): ",
            ),
            // (nor where the wider halves leave a later difference too)
            (
                "{H} (a + b) (c + d)",
                "{H} (x + b) (c + y)",
                "as printed, the two types first differ where one has `a` (expected), right after `{H} (`, and the other has `x` (found): ",
            ),
            // (one of the two groups is a list: both are read by brackets alone)
            (
                "{H} (x + y) {L}",
                "{H} (x + y, w) {L}",
                "as printed, the two types differ only where one has `(x + y)` (expected), right after `{H}`, and the other has `(x + y, w)` (found): ",
            ),
            // (no half is empty: `∅` is taken for an operator, so the operand before it would be)
            (
                "{H} (s ≡ ∅ ∪ t) {L}",
                "{H} (s ≡ compl ∅ ∪ t) {L}",
                "as printed, the two types differ only where one has `∅ ∪ t` (expected), right after `{H} (s ≡`, and the other has `compl ∅ ∪ t` (found): ",
            ),
            (
                "{H} {} {L}",
                "{H} {a + b} {L}",
                "as printed, the two types differ only where one has `{}` (expected), right after `{H}`, and the other has `{a + b}` (found): ",
            ),
            // (two halves that would read alike, the operator in the middle that is left out: by brackets alone)
            (
                "{H} ({L} {L} {L} a + {L} {L}) x",
                "{H} ({L} {L} {L} a * {L} {L}) x",
                "as printed, the two types differ only where one has `+` (expected), right after `… {L} {L} a`, and the other has `*` (found): ",
            ),
            // (the last piece of a mixfix name stands right before an operator)
            (
                "f {L} h ^⟦ n ⟧ ≡ f {L} (h ^⟦ n ⟧) k",
                "f {L} h ^⟦ n ⟧ ≡ f {L} h ^⟦ n ⟧",
                "as printed, the two types differ only where one has `f {L} (h ^⟦ n ⟧) k` (expected), right after `f {L} h ^⟦ n ⟧ ≡`, and the other has `f {L} h ^⟦ n ⟧` (found): ",
            ),
            // (an operand begins after the binders: the operators are the body's)
            (
                "{H} (λ n e. Vc n → Id {L} e → ℕ) x",
                "{H} (λ n e. Id {L} e → ℕ) y",
                "as printed, the two types first differ where one has `Vc n → Id {L} e → ℕ` (expected), right after `{H} (λ n e.`, and the other has `Id {L} e → ℕ` (found), the one beneath the binders `n e`, the other beneath the binder `e`: ",
            ),
            // (a name in prefix form is no operator between operands)
            (
                "{H} (◌+◌ a b) {L}",
                "{H} (◌+◌ a c) {L}",
                "as printed, the two types differ only where one has `b` (expected), right after `{H} (◌+◌ a`, and the other has `c` (found): ",
            ),
            // names bound at the same place are no difference; a bound name never matches a free one, and a record's field is not bound
            (
                "(x : {L}) → P x → {L}",
                "(y : {L}) → P y → {L}",
                "as printed, the two types are identical apart from the names of bound variables: ",
            ),
            (
                "{H} (List.◌∷◌ a List.[]) {L}",
                "{H} (List.◌∷◌ b List.[]) {L}",
                "as printed, the two types differ only where one has `a` (expected), right after `{H} (List.◌∷◌`, and the other has `b` (found): ",
            ),
            (
                "{H} (λ s t. g s t) (λ s. s)",
                "{H} (λ a b. g a c) (λ s. s)",
                "as printed, the two types differ only where one has `t` (expected), right after `{H} (λ s t. g s`, and the other has `c` (found), the one beneath the binder `t`: ",
            ),
            (
                "{H} (λ x. x)",
                "{H} (λ y. x)",
                "as printed, the two types differ only where one has `x` (expected), right after `{H} (λ x.`, and the other has `x` (found), the one beneath the binder `x`: ",
            ),
            (
                "{a : {L}; b : {L}} → {L}",
                "{c : {L}; b : {L}} → {L}",
                "as printed, the two types differ only where one has `a` (expected), right after `{`, and the other has `c` (found): ",
            ),
            (
                "{H} (λ g. g)",
                "{H} (λ g x. x)",
                "as printed, the two types differ only where one has `g. g` (expected), right after `{H} (λ`, and the other has `g x. x` (found): ",
            ),
            // nothing is said where the first difference has an unsolved `?N`, alone or applied, on either side
            ("{H} ℕ (suc big)", "{H} ?0 big", ""),
            ("{H} (List ℕ) x", "{H} (?1 a) y", ""),
            // (a level that is not solved yet is passed over, and the next difference is the first and never the only one)
            (
                "Listℓ {?ℓ7} {L} x {L}",
                "Listℓ {?ℓ4} {L} y {L}",
                "as printed, the two types first differ where one has `x` (expected), right after `Listℓ {?ℓ7} {L}`, and the other has `y` (found): ",
            ),
            ("f {L} {L} ≡ ?0 + b", "f {L} {L} ≡ c", ""),
            ("f {L} {L} ≡ c * d", "f {L} {L} ≡ ?0 a", ""),
            (
                "{H} (suc big) ℕ",
                "{H} big ?0",
                "as printed, the two types first differ where one has `(suc big)` (expected), right after `{H}`, and the other has `big` (found): ",
            ),
            // identical: always said, however short
            ("Big", "Big", "as printed, the two types are identical: "),
            (
                "P  big",
                "P big",
                "as printed, the two types are identical: ",
            ),
            (
                "λ x. f x",
                "λ y. f y",
                "as printed, the two types are identical apart from the names of bound variables: ",
            ),
            (
                "P {CUT}",
                "P {CUT}",
                "as printed, the first 4096 bytes of the two types are identical: ",
            ),
            // a difference inside two implicit arguments of one name gives way to a later one, and is told where there is none
            (
                "P {L} {L} (f {X = A} x) a",
                "P {L} {L} (f {X = g B} x) b",
                "as printed, the two types first differ where one has `a` (expected), right after `… {L} (f {X = A} x)`, and the other has `b` (found), past a difference in implicit arguments: ",
            ),
            (
                "P {L} {L} (f {X = A} x) a",
                "P {L} {L} (f {X = B} x) a",
                "as printed, the two types differ only where one has `A` (expected), right after `… {L} (f {X =`, and the other has `B` (found): ",
            ),
            // (the braces of a record update hold no implicit argument)
            (
                "P {L} {L} (record (x.f).g {a = A}) a",
                "P {L} {L} (record (x.f).g {a = B}) b",
                "as printed, the two types first differ where one has `A` (expected), right after `… {L} (record (x.f).g {a =`, and the other has `B` (found): ",
            ),
            (
                "P {L} {L} (f {X = A {CUT}",
                "P {L} {L} (f {X = B {CUT}",
                "as printed, the two types first differ where one has `A` (expected), right after `… {L} (f {X =`, and the other has `B` (found): ",
            ),
            (
                "P {L} {L} (f {X = a]b} x) c",
                "P {L} {L} (f {X = a} x) d",
                "as printed, the two types first differ where one has `{X = a]` (expected), right after `P {L} {L} (f`, and the other has `{X = a}` (found): ",
            ),
            // a name bound at the same place on both sides is no difference, as far as its scope goes: under a second binder
            (
                "(u : ℕ) → (w : ℕ) → {L} u w u a",
                "(v : ℕ) → (u : ℕ) → {L} v u v b",
                "as printed, the two types differ only where one has `a` (expected), right after `(u : ℕ) → (w : ℕ) → {L} u w u`, and the other has `b` (found): ",
            ),
            // not past the item of a list in which its binder stands: a later label, and a use of it, are other names
            (
                "record {f : (u : ℕ) → {L} u; v : ℕ; g : {L} v; h : V a}",
                "record {f : (v : ℕ) → {L} v; v : ℕ; g : {L} v; h : V b}",
                "as printed, the two types differ only where one has `a` (expected), right after `… ; v : ℕ; g : {L} v; h : V`, and the other has `b` (found): ",
            ),
            (
                "elim c as (λ x. {L}) [ p ↦ λ u. u | q ↦ v a ]",
                "elim c as (λ x. {L}) [ p ↦ λ v. v | q ↦ v b ]",
                "as printed, the two types differ only where one has `a` (expected), right after `elim c as (λ x. {L}) [ p ↦ λ u. u | q ↦ v`, and the other has `b` (found): ",
            ),
            // nor in its binder's own type
            (
                "(w : V (record {w : ℕ; k : {L} w})) → P w a",
                "(x : V (record {w : ℕ; k : {L} w})) → P x b",
                "as printed, the two types differ only where one has `a` (expected), right after `(w : V (record {w : ℕ; k : {L} w})) → P w`, and the other has `b` (found): ",
            ),
            // a string is one token: a `;` or a bracket in it ends nothing, and it is quoted whole
            (
                "(u : ℕ) → T \";\" → {L} u a",
                "(v : ℕ) → T \";\" → {L} v b",
                "as printed, the two types differ only where one has `a` (expected), right after `(u : ℕ) → T \";\" → {L} u`, and the other has `b` (found): ",
            ),
            (
                "{H} (λ u. dd \")\" u) a",
                "{H} (λ v. dd \")\" v) b",
                "as printed, the two types differ only where one has `a` (expected), right after `{H} (λ u. dd \")\" u)`, and the other has `b` (found): ",
            ),
            (
                "{H} \"a;b\" x",
                "{H} \"a;c\" x",
                "as printed, the two types differ only where one has `\"a;b\"` (expected), right after `{H}`, and the other has `\"a;c\"` (found): ",
            ),
            (
                "{H} \"a \\\" b\" x",
                "{H} \"a \\\" c\" x",
                "as printed, the two types differ only where one has `\"a \\\" b\"` (expected), right after `{H}`, and the other has `\"a \\\" c\"` (found): ",
            ),
            // a text that the printer cut: never "only"
            (
                "{H} a {L} {CUT}",
                "{H} b {L} {CUT}",
                "as printed, the two types first differ where one has `a` (expected), right after `{H}`, and the other has `b` (found): ",
            ),
            // a long part keeps its head and its end, and the text before it its end
            (
                "P {L} {L} {L} (f {L} {L} {L} {L} {L} a)",
                "P {L} {L} {L} (g {L} {L} {L} {L} {L} a)",
                "as printed, the two types differ only where one has `f` (expected), right after `… {L} {L} (`, and the other has `g` (found): ",
            ),
            (
                "P {L} {L} {L} (f {L} {L} {L} {L} {L} a)",
                "P {L} {L} {L} x",
                "as printed, the two types differ only where one has `(f {L} {L} Algebra.Structures.Comm…[30 bytes]…es.CommutativeMonoid {L} a)` (expected), right after `… {L} {L}`, and the other has `x` (found): ",
            ),
            // the text before it begins after the last name whose binder it would leave out; a binder that it holds keeps its names
            (
                "P (λ n e. f {L} {L} (g n) {L} (h a))",
                "P (λ n e. f {L} {L} (g n) {L} (h b))",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P {L} {L} (λ n e. f (g n) {L} (h a))",
                "P {L} {L} (λ n e. f (g n) {L} (h b))",
                "as printed, the two types differ only where one has `a` (expected), right after `… (λ n e. f (g n) {L} (h`, and the other has `b` (found): ",
            ),
            // (a name of that spelling past the binder's scope is another name)
            (
                "P (λ n. g n) {L} {L} (h n a)",
                "P (λ n. g n) {L} {L} (h n b)",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} {L} (h n`, and the other has `b` (found): ",
            ),
            // nothing is left of it, at once or because the binder of `m` is left out in its turn: no place is said
            (
                "P (λ n e. f {L} {L} {L} n a)",
                "P (λ n e. f {L} {L} {L} n b)",
                "as printed, the two types differ only where one has `a` (expected) and the other has `b` (found): ",
            ),
            (
                "P (λ n. f {L} {L} (λ m. g n m {L} (h m a)))",
                "P (λ n. f {L} {L} (λ m. g n m {L} (h m b)))",
                "as printed, the two types differ only where one has `a` (expected) and the other has `b` (found): ",
            ),
            // so for every binder that antt prints: several names with one type, an implicit function type's, a `let`'s, those of an `elim`'s case, a line's, a tube's
            (
                "P ((i j : 𝕀) → f {L} {L} (g j) {L} (h a))",
                "P ((i j : 𝕀) → f {L} {L} (g j) {L} (h b))",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P ({n : ℕ} → f {L} {L} (g n) {L} (h a))",
                "P ({n : ℕ} → f {L} {L} (g n) {L} (h b))",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P (let n : ℕ = c in f {L} {L} (g n) {L} (h a))",
                "P (let n : ℕ = c in f {L} {L} (g n) {L} (h b))",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P (elim c as Q [ k {l = u} (v → w) n ↦ f {L} {L} (g u) (g v) (g w) (g n) {L} (h a) ])",
                "P (elim c as Q [ k {l = u} (v → w) n ↦ f {L} {L} (g u) (g v) (g w) (g n) {L} (h b) ])",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P (coe 0 1 (n. f {L} {L} (g n) {L} (h a)) c)",
                "P (coe 0 1 (n. f {L} {L} (g n) {L} (h b)) c)",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P (hcom 0 1 c [ i = 0 ↦ n. f {L} {L} (g n) {L} (h a) ])",
                "P (hcom 0 1 c [ i = 0 ↦ n. f {L} {L} (g n) {L} (h b) ])",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            // (so too for a label of a record type, which the later fields' types name)
            (
                "P (record {n : ℕ; m : f {L} {L} (g n) {L} (h a)})",
                "P (record {n : ℕ; m : f {L} {L} (g n) {L} (h b)})",
                "as printed, the two types differ only where one has `a` (expected), right after `… ) {L} (h`, and the other has `b` (found): ",
            ),
            // (not for what only looks like one: a face of a system binds nothing, nor does a label of a record value or of a named argument, and a `let`'s name is not bound in what it stands for)
            (
                "P [ n = 0 ↦ f {L} {L} (g n) {L} (h a) ]",
                "P [ n = 0 ↦ f {L} {L} (g n) {L} (h b) ]",
                "as printed, the two types differ only where one has `a` (expected), right after `… (g n) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P (record {n = c; m = f {L} {L} (g n) {L} (h a)})",
                "P (record {n = c; m = f {L} {L} (g n) {L} (h b)})",
                "as printed, the two types differ only where one has `a` (expected), right after `… (g n) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P (let n : ℕ = f {L} {L} (g n) {L} (h a) in n)",
                "P (let n : ℕ = f {L} {L} (g n) {L} (h b) in n)",
                "as printed, the two types differ only where one has `a` (expected), right after `… (g n) {L} (h`, and the other has `b` (found): ",
            ),
            (
                "P (λ _. f {L} {L} (g _) {L} (h a))",
                "P (λ _. f {L} {L} (g _) {L} (h b))",
                "as printed, the two types differ only where one has `a` (expected), right after `… (g _) {L} (h`, and the other has `b` (found): ",
            ),
            // each of those binders may be spelled unlike on the two sides, and is no difference; a label may not
            (
                "{L} (let u : ℕ = c in elim u as Q [ k {l = v} (w → x) ↦ coe 0 1 (y. hcom 0 1 u [ y = 0 ↦ z. f u v w x y z ]) a ])",
                "{L} (let n : ℕ = c in elim n as Q [ k {l = o} (p → q) ↦ coe 0 1 (r. hcom 0 1 n [ r = 0 ↦ s. f n o p q r s ]) b ])",
                "as printed, the two types differ only where one has `a` (expected) and the other has `b` (found): ",
            ),
            (
                "({u : ℕ} → (v w : 𝕀) → {L} u v w) → {L}",
                "({x : ℕ} → (y z : 𝕀) → {L} x y z) → {L}",
                "as printed, the two types are identical apart from the names of bound variables: ",
            ),
            (
                "record {u : {L}; v : {L} u}",
                "record {w : {L}; v : {L} w}",
                "as printed, the two types first differ where one has `u` (expected), right after `record {`, and the other has `w` (found): ",
            ),
            // a `let`'s `in` ends the scope of what is bound between the `let` and it, and of nothing else
            (
                "{L} (λ u. let x : ℕ = (λ w. w) in f w u a)",
                "{L} (λ v. let x : ℕ = (λ z. z) in f w v b)",
                "as printed, the two types differ only where one has `a` (expected), right after `{L} (λ u. let x : ℕ = (λ w. w) in f w u`, and the other has `b` (found): ",
            ),
            (
                "{L} {L} (let x : ℕ = λ w. w in f w a)",
                "{L} {L} (let x : ℕ = λ z. z in f w b)",
                "as printed, the two types differ only where one has `a` (expected), right after `… {L} (let x : ℕ = λ w. w in f w`, and the other has `b` (found): ",
            ),
            // a quoted part that shows a name whose binder stands before it says so: both parts, one of them, or each with its own spelling; not for a name that the part itself binds
            (
                "{H} (λ y. {L} (suc y))",
                "{H} (λ y. {L} y)",
                "as printed, the two types differ only where one has `(suc y)` (expected), right after `… {0} mathlib.Core.Nat.ℕ (λ y. {L}`, and the other has `y` (found), both beneath the binder `y`: ",
            ),
            (
                "{H} (λ u. elim u as Q [ k v ↦ {L} (f u v) ])",
                "{H} (λ x. elim x as Q [ k y ↦ {L} (f y x) ])",
                "as printed, the two types first differ where one has `u` (expected), right after `… (λ u. elim u as Q [ k v ↦ {L} (f`, and the other has `y` (found), the one beneath the binder `u`, the other beneath the binder `y`: ",
            ),
            (
                "{H} (λ y. {L} zero)",
                "{H} (λ y. {L} (f y))",
                "as printed, the two types differ only where one has `zero` (expected), right after `… {0} mathlib.Core.Nat.ℕ (λ y. {L}`, and the other has `(f y)` (found), the other beneath the binder `y`: ",
            ),
            (
                "{H} (λ y. {L} (λ y. y))",
                "{H} (λ y. {L} (λ y. f {y = zero}))",
                "as printed, the two types differ only where one has `y` (expected), right after `… {0} mathlib.Core.Nat.ℕ (λ y. {L} (λ y.`, and the other has `f {y = zero}` (found), the one beneath the binder `y`: ",
            ),
            (
                "{H} (λ _. {L} (f _))",
                "{H} (λ _. {L} zero)",
                "as printed, the two types differ only where one has `(f _)` (expected), right after `… {0} mathlib.Core.Nat.ℕ (λ _. {L}`, and the other has `zero` (found): ",
            ),
            // (nor for a binder with nothing in its scope)
            (
                "{H} ((x : ℕ)) {L}",
                "{H} zero {L}",
                "as printed, the two types differ only where one has `((x : ℕ))` (expected), right after `{H}`, and the other has `zero` (found): ",
            ),
            // (nor for a name in the middle of a part that is left out)
            (
                "P (λ y z. {L} (f {L} {L} {L} y {L} z {L} a))",
                "P (λ y z. {L} x)",
                "as printed, the two types differ only where one has `(f {L} {L} Algebra.Structures.Comm…[34 bytes]….CommutativeMonoid z {L} a)` (expected), right after `P (λ y z. {L}`, and the other has `x` (found), the one beneath the binder `z`: ",
            ),
            (
                "{H} (λ y. {L} (g (λ y. y)))",
                "{H} (λ y. {L} zero)",
                "as printed, the two types differ only where one has `(g (λ y. y))` (expected), right after `… {0} mathlib.Core.Nat.ℕ (λ y. {L}`, and the other has `zero` (found): ",
            ),
            // (nor is a typed binder inside the part a use of an outer name so spelled)
            (
                "{H} (λ y. {L} ((y : ℕ) → g))",
                "{H} (λ y. {L} zero)",
                "as printed, the two types differ only where one has `((y : ℕ) → g)` (expected), right after `… {0} mathlib.Core.Nat.ℕ (λ y. {L}`, and the other has `zero` (found): ",
            ),
            // (the outermost binder's name comes first, whatever was bound and closed before it)
            (
                "{H} (k (λ y. z)) (λ x. k (λ y. {L} (plus x y)))",
                "{H} (k (λ y. z)) (λ x. k (λ y. {L} (suc (plus x y))))",
                "as printed, the two types differ only where one has `plus x y` (expected), right after `… (k (λ y. z)) (λ x. k (λ y. {L} (`, and the other has `suc (plus x y)` (found), both beneath the binders `x y`: ",
            ),
            // nothing to add: the texts whole, one going on where a short one ends, short ones, a `?N` in front, a backtick in a name
            ("{L} → {L} → {L} → {L}", "Bool", ""),
            ("{L} {L} {L}", "{L} {L} {L} x", ""),
            ("Type 0", "Type 1", ""),
            ("?0 {L} → ?1 {L}", "Pair {L} {L}", ""),
            ("{H} a`b {L}", "{H} c {L}", ""),
        ] {
            let (e, f) = (written(expected), written(found));
            let says = where_they_differ("types", ("expected", &e), ("found", &f));
            if says != written(said) {
                wrong.push(format!(
                    "{expected} / {found}:\n  {says}\n  {}",
                    written(said)
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        // (of a text that nothing cut, no more is read than the printer's cap would have left)
        let long = |end: &str| format!("P {}{end}", "(suc ".repeat(1000));
        assert_eq!(
            where_they_differ("types", ("expected", &long("a")), ("found", &long("b"))),
            "as printed, the first 4096 bytes of the two types are identical: "
        );
    }

    #[test]
    fn a_summary_leaves_out_the_clauses_before_a_refusals_own_sentence() {
        let own = "expected type `ℕ`, but this has type `Bool`";
        for clauses in [
            "as printed, the two types differ only where one has `(x : A)` (expected), right after `P`, and the other has `b; c` (found): ",
            "what the two types compute to is not shown, because one could not be computed (expected: computing it took more than 200000 steps): ",
            "as printed, the first 4096 bytes of the two types are identical; computed as far as they go, the two types are `a` (expected) and `b` (found): ",
        ] {
            assert_eq!(summary(&format!("{clauses}{own}")), own, "{clauses}");
        }
        // (a clause with no end is no clause)
        assert_eq!(
            summary("as printed, the two types"),
            "as printed, the two types"
        );
    }

    /// But for what joins its pieces, `lines` holds the characters of `message`'s one line: nothing is lost, nothing is made up.
    fn holds_the_one_lines_letters(message: &crate::message::Message, lines: &[String]) {
        let letters = |text: &str| {
            let mut all: Vec<char> = text.chars().filter(|c| !super::joins(*c)).collect();
            all.sort_unstable();
            all
        };
        let words = crate::message::antt_syntax::message(message);
        assert_eq!(letters(&lines.join("\n")), letters(&words), "{lines:#?}");
    }

    const CLAUSE: &str = "as printed, the two types differ only where one has `x` (expected) and the other has `y` (found)";

    /// A message that fits its line is as it is. Whether it fits goes by bytes, as `cut -c` does, and counts what the caller writes around it.
    #[test]
    fn a_message_that_fits_is_one_line() {
        use crate::message::Message;
        let short = Message::from(crate::m![
            "expected type `A`, but this has type `B`",
            " — a reason"
        ]);
        let one_line = "expected type `A`, but this has type `B` — a reason";
        assert_eq!(
            super::laid_out(&short, super::LINE - one_line.len()),
            [one_line]
        );
        assert_eq!(
            super::laid_out(&short, super::LINE - one_line.len() + 1),
            ["expected type `A`, but this has type `B`", "  a reason"]
        );
        // 100 characters, 300 bytes
        let wide = Message::from(crate::m!["∷".repeat(100), " — a reason"]);
        assert_eq!(
            super::laid_out(&wide, 0),
            ["∷".repeat(100), "  a reason".to_string()]
        );
    }

    /// A backtick in a quoted text that a message or a note quotes ends no span, so nothing of the text is taken for punctuation.
    #[test]
    fn a_backtick_in_a_quoted_text_ends_no_span() {
        let long = "a".repeat(super::LINE);
        let term = format!("P \"{long} `, ` or `: ` and `a — b; c. d` {long}\"");
        let words = format!("expected `{term}` here");
        let message = crate::message::Message::from(crate::m![words.clone(), " — a reason"]);
        assert_eq!(
            super::laid_out(&message, 0)[0],
            format!("expected `{term}`")
        );
        assert_eq!(
            super::note_laid_out(&words, 0, "")[0],
            format!("expected `{term}`")
        );
    }

    /// A note that fits its line is as it is, counting what the caller writes before it and its label. Of any other, each sentence begins a line, and
    /// the label ends the first sentence.
    #[test]
    fn a_note_in_lines() {
        let short = "`simp` made 2 round(s) and never applied `f`. It may go.";
        let label = " (in `t`)";
        let room = super::LINE - short.len() - label.len();
        assert_eq!(
            super::note_laid_out(short, room, label),
            [format!("{short}{label}")]
        );
        assert_eq!(
            super::note_laid_out(short, room + 1, label),
            [
                "`simp` made 2 round(s) and never applied `f`. (in `t`)",
                "  It may go."
            ]
        );
        // a line break that the note itself has ends a sentence, also in a note that would fit; and of an empty note the label is left
        assert_eq!(
            super::note_laid_out("One.\nTwo.", 0, label),
            ["One. (in `t`)", "  Two."]
        );
        assert_eq!(super::note_laid_out("", 2 * super::LINE, label), [label]);
        // A full stop ends no sentence inside backticks, before anything but a space, or in "e.g." and "i.e."; a bracket or a quotation
        // mark that closes right after it goes with the sentence.
        let stops = format!(
            "?2 stands for `r.0`, which waits, e.g. for `A.b`, i.e. version 1.5 of it. (An aside. Its second sentence.) He said \"no.\" {}.",
            "w".repeat(150)
        );
        assert_eq!(
            super::note_laid_out(&stops, 0, ""),
            [
                "?2 stands for `r.0`, which waits, e.g. for `A.b`, i.e. version 1.5 of it."
                    .to_string(),
                "  (An aside.".to_string(),
                "  Its second sentence.)".to_string(),
                "  He said \"no.\"".to_string(),
                format!("  {}.", "w".repeat(150)),
            ]
        );
    }

    /// A sentence of a note that does not fit its line is broken after a long span, as a refusal's is. What closes the words before it stays with them, and
    /// the label is parted from the end of its sentence by nothing.
    #[test]
    fn a_long_sentence_of_a_note_is_broken() {
        let label = " (in `t`)";
        let (a, b) = ("a".repeat(150), "b".repeat(190));
        assert_eq!(
            super::note_laid_out(
                &format!("One has `{a}` and the other `{b}`. So it goes."),
                0,
                label
            ),
            [
                format!("One has `{a}`"),
                format!("  and the other `{b}`. (in `t`)"),
                "  So it goes.".to_string(),
            ]
        );
        // a bracket,
        let (a, b, c) = ("a".repeat(70), "b".repeat(130), "b".repeat(100));
        assert_eq!(
            super::note_laid_out(
                &format!("Added: `{a}` (`{b}`), `{a}` (`{c}`). These suffice."),
                0,
                ""
            ),
            [
                format!("Added: `{a}`"),
                format!("  (`{b}`)"),
                format!("  `{a}` (`{c}`)."),
                "  These suffice.".to_string(),
            ]
        );
        // and a quotation mark
        let (a, b) = ("a".repeat(120), "b".repeat(120));
        assert_eq!(
            super::note_laid_out(
                &format!(
                    "It differs at one place of those that it has in all: for \"`{a}`\" it has \"`{b}`\". The end."
                ),
                50,
                label
            ),
            [
                format!("It differs at one place of those that it has in all: for \"`{a}`\""),
                format!("  it has \"`{b}`\". (in `t`)"),
                "  The end.".to_string(),
            ]
        );
    }

    /// A sentence of a note that does not fit its line is taken apart at each dash and semicolon outside backticks and brackets, and the label ends the last
    /// part. These are the notes that a check of Rattle's logic prints: one sentence each, with short terms. One that fits is left whole.
    #[test]
    fn a_long_sentence_of_a_note_is_taken_apart() {
        let label = " (in `t`)";
        let words = "w ".repeat(60);
        let words = words.trim_end();
        assert_eq!(
            super::note_laid_out(
                &format!("large solution: the implicit argument {{x}} was filled in with a large term (9 steps; not few) `a; b`; {words}, so writing it may help — {words}"),
                40,
                label
            ),
            [
                "large solution: the implicit argument {x} was filled in with a large term (9 steps; not few) `a; b`".to_string(),
                format!("  {words}, so writing it may help"),
                format!("  {words} (in `t`)"),
            ]
        );
        // two joints that overlap are one
        assert_eq!(
            super::note_laid_out(&format!("{words}; — {words}"), 100, label),
            [words.to_string(), format!("  {words} (in `t`)")]
        );
        // not inside quotation marks; and a joint at the end of the sentence leaves no part for the label to stand alone on
        assert_eq!(
            super::note_laid_out(
                &format!("{words} for \"`a`; `b`\" it has {words}; "),
                0,
                label
            ),
            [format!("{words} for \"`a`; `b`\" it has {words} (in `t`)")]
        );
        assert_eq!(
            super::note_laid_out(
                &format!("{words}. These suffice; fewer may do. {words}."),
                100,
                label
            ),
            [
                format!("{words}. (in `t`)"),
                "  These suffice; fewer may do.".to_string(),
                format!("  {words}."),
            ]
        );
    }

    /// A refusal that a note quotes after a colon has its clauses on lines of their own, the first with the words that lead up to it. In the first sentence
    /// too, whose end the label keeps. A colon inside backticks begins nothing.
    #[test]
    fn a_refusal_that_a_note_quotes_is_laid_out_as_one() {
        let label = " (in `t`)";
        let (a, b) = ("a".repeat(150), "b".repeat(190));
        let refusal = format!(
            "{CLAUSE}; computed as far as they go, the two types differ only where one has `p` (expected) and the other has `q` (found): expected type `{a}`, but this has type `{b}`"
        );
        assert_eq!(
            super::note_laid_out(
                &format!("It was refused too. The end. That run's refusal: {refusal}."),
                0,
                label
            ),
            [
                "It was refused too. (in `t`)".to_string(),
                "  The end.".to_string(),
                format!("  That run's refusal: {CLAUSE}"),
                "  computed as far as they go, the two types differ only where one has `p` (expected) and the other has `q` (found)".to_string(),
                format!("  expected type `{a}`"),
                format!("  but this has type `{b}`."),
            ]
        );
        let (a, b) = ("a".repeat(70), "b".repeat(70));
        assert_eq!(
            super::note_laid_out(
                &format!(
                    "dead end: it will then be refused for this: {CLAUSE}: expected type `{a}`, but this has type `{b}`"
                ),
                0,
                label
            ),
            [
                format!("dead end: it will then be refused for this: {CLAUSE}"),
                format!("  expected type `{a}`, but this has type `{b}` (in `t`)"),
            ]
        );
        let a = "a".repeat(150);
        assert_eq!(
            super::note_laid_out(
                &format!(
                    "It was refused for `f \": as printed, the x; y\" {a}` and for more words still. So it goes."
                ),
                0,
                ""
            ),
            [
                format!("It was refused for `f \": as printed, the x; y\" {a}`"),
                "  and for more words still.".to_string(),
                "  So it goes.".to_string(),
            ]
        );
    }

    /// Nothing of a note is left out, however long it is: it may show what its reader is to write, and say last what to do. (A refusal's very long spans lose
    /// their middles, and a refusal is capped.) What joined two pieces on one line is not printed, as in a refusal.
    #[test]
    fn a_note_is_printed_whole() {
        let (a, b) = (
            "a".repeat(3 * super::SPAN_CAP),
            "b".repeat(super::SHOWN_CAP),
        );
        let note = format!(
            "Write `{a}`. That run's refusal: {CLAUSE}: expected type `{b}`, but this has type `{a}`. Mark it so."
        );
        let lines = super::note_laid_out(&note, 50, " (in `t`)");
        assert_eq!(
            lines,
            [
                format!("Write `{a}`. (in `t`)"),
                format!("  That run's refusal: {CLAUSE}"),
                "  expected type".to_string(),
                format!("    `{b}`"),
                "  but this has type".to_string(),
                format!("    `{a}`."),
                "  Mark it so.".to_string(),
            ]
        );
    }

    /// What a trial run came to is its note's first sentence, and how the run was made the next. So where the note is printed in lines, the first line is the
    /// outcome and the label, and the second begins with the run's line, however long that is. Every sentence on the run
    /// says that it is a trial's, and "this refusal" comes before the run's own refusal, where that is quoted.
    #[test]
    fn a_trial_runs_outcome_leads_its_note() {
        use super::{HelpOutcome, UnfoldingHelp};
        let a_long_line = format!(
            "unfolding {}",
            ["a-definition-with-a-long-name"; 8].join(" ")
        );
        for (outcome, words) in [
            (HelpOutcome::Admitted, "was admitted by the kernel."),
            (
                HelpOutcome::HolesLeft,
                "was not refused: it has holes, as the text has.",
            ),
            (HelpOutcome::StillRefused, "was refused too."),
            (
                HelpOutcome::NotKnown("a reason".into()),
                "came to no verdict: a reason.",
            ),
        ] {
            for (runs, begins) in [
                (1, "a trial run of this declaration"),
                (3, "the last of 3 trial runs of this declaration"),
            ] {
                let help = UnfoldingHelp {
                    outcome: outcome.clone(),
                    added: Vec::new(),
                    shut: Vec::new(),
                    asks_still: Vec::new(),
                    leads_to: Vec::new(),
                    line: Some(a_long_line.clone()),
                    as_declared: false,
                    of_an_abbreviation: false,
                    runs,
                    steps: 0,
                    refusal: Some(format!(
                        "{CLAUSE}: expected type `A`, but this has type `B`"
                    )),
                    with_use_lines: None,
                    no_use_line: Vec::new(),
                    refused_alike: false,
                    apart_at: None,
                    found_no_proof: false,
                    of_a_mismatch: true,
                    under_what_is_shown: false,
                    on_the_line: None,
                };
                let lines =
                    super::note_laid_out(&super::unfolding_help_text(&help), 60, " (in `t`)");
                assert_eq!(lines[0], format!("{begins} {words} (in `t`)"), "{lines:#?}");
                assert!(60 + lines[0].len() <= super::LINE, "{lines:#?}");
                assert_eq!(
                    lines[1],
                    format!("  That run had the line `{a_long_line}`"),
                    "{lines:#?}"
                );
                assert_eq!(lines[2], "  under its signature.", "{lines:#?}");
                assert_eq!(
                    lines[3], "  antt tried what this refusal may wait on.",
                    "{lines:#?}"
                );
                // (only a run that was refused too has a refusal to quote, and it comes last)
                let quoted = lines
                    .iter()
                    .position(|l| l.starts_with("  That run's refusal: "));
                assert_eq!(
                    quoted,
                    (outcome == HelpOutcome::StillRefused).then_some(lines.len() - 2),
                    "{lines:#?}"
                );
            }
        }
    }

    /// The order of the pieces: what to do (the hints, then the advice), the clauses in front, the sentence, the remarks, the asides. A long span
    /// ends its line where what follows would pass the end.
    #[test]
    fn a_message_in_lines() {
        use crate::message::{Message, Part};
        let (a, b) = ("a".repeat(250), "b".repeat(70));
        let mut long = Message::from(crate::m![
            Part::AsPrinted(format!("{CLAUSE}; ")),
            // (a clause that is made of words and terms, as where a text was cut)
            crate::message::words(
                "computed as far as they go, the two types differ only where one has `"
            ),
            "p",
            crate::message::words("` (expected) and the other has `q` (found): "),
            format!("expected type `{a}`, but this has type `{b}`"),
            " — a reason",
            "; ",
            Part::ToDo("`f` does not unfold here: name it".to_string())
        ]);
        long.advise("or use a lemma");
        long.add_aside("(an aside)");
        let lines = super::laid_out(&long, 0);
        assert_eq!(
            lines,
            [
                "`f` does not unfold here: name it; or use a lemma".to_string(),
                format!("  {CLAUSE}"),
                "  computed as far as they go, the two types differ only where one has `p` (expected) and the other has `q` (found)".to_string(),
                format!("  expected type `{a}`"),
                format!("  but this has type `{b}`"),
                "  a reason".to_string(),
                "  (an aside)".to_string(),
            ]
        );
        holds_the_one_lines_letters(&long, &lines);
    }

    /// The first line also says what the advice is about, if it has room: the whole sentence, or what stands before its first colon, its first full stop or its last bracket.
    #[test]
    fn the_sentence_goes_behind_what_to_do() {
        let long = "word ".repeat(40);
        for (found, around, first, second) in [
            (
                format!("`f` is open — {long}"),
                0,
                "mend it — `f` is open",
                &*long,
            ),
            (
                format!("`f: g` is open: {long}"),
                0,
                "mend it — `f: g` is open",
                &long,
            ),
            (
                format!("`f` is open. {long}"),
                0,
                "mend it — `f` is open.",
                &long,
            ),
            (
                format!("`f` is open — {long}"),
                185,
                "mend it",
                "`f` is open",
            ),
            (
                format!("`f` is open ({long})"),
                0,
                "mend it — `f` is open",
                &format!("({long})"),
            ),
            (
                format!("`rw`: no room: {long}"),
                0,
                "mend it — `rw`: no room",
                &long,
            ),
            (
                format!("`rw`: {long}"),
                0,
                "mend it",
                &format!("`rw`: {long}"),
            ),
            (
                format!("one (`x`: y) {long}"),
                0,
                "mend it",
                &format!("one (`x`: y) {long}"),
            ),
            (long.clone(), 0, "mend it", &long),
        ] {
            let mut message = crate::message::Message::from(found);
            message.advise("mend it");
            let lines = super::laid_out(&message, around);
            assert_eq!((&*lines[0], lines[1].trim()), (first, second.trim()));
        }
    }

    /// The line of `use` lines stands last and set in, behind the advice, and the cap on a long message spares it.
    #[test]
    fn the_line_to_paste_stands_last() {
        let line = format!("({}from a use b)", super::TO_PASTE);
        for words in [1, super::SHOWN_CAP] {
            let mut message = crate::message::Message::from("no ".repeat(words) + "proof");
            message.advise("mend it");
            message.add_a_line(format!("\n{line}"));
            let lines = super::laid_out(&message, 0);
            assert!(lines[0].ends_with("mend it"), "{lines:?}");
            assert_eq!(lines.last(), Some(&format!("  {line}")));
        }
    }

    /// A wide line is broken at spaces, and nothing else of it moves. What is quoted stays on one line if it fits one; a mark and a quoted text are not broken.
    #[test]
    fn a_wide_line_is_filled() {
        let words = |n| vec!["word"; n].join(" ");
        let text = format!("\"a ` {}\"", words(90));
        for (line, whole) in [
            (format!("  {}\t {}", words(79), words(90)), "word\t"),
            (format!("  {} `{}`.", words(70), words(70)), &*words(70)),
            (format!("  so `f {text} {}`", words(90)), &text),
            (format!("    x : P {text} {}", words(90)), &text),
            (
                format!("  {} ‹out of reach a.b› c", words(78)),
                "‹out of reach a.b›",
            ),
            (format!("  {} …[+691 bytes]", words(78)), "…[+691 bytes]"),
        ] {
            let filled = super::filled(&line);
            let margin = if line.starts_with("    ") { 6 } else { 4 };
            assert_eq!(filled.replace(&format!("\n{:margin$}", ""), " "), line);
            assert!(filled.contains('\n') && filled.contains(whole), "{filled}");
            let fits = |it: &str| it.len() <= super::LATER_LINE || it.contains(&text);
            assert!(filled.lines().all(fits), "{filled}");
        }
        assert_eq!(super::filled("a\n  b\n"), "a\n  b\n");
        // (in time by its length)
        for odd in ["\\\" ", "‹ ", "…[ ", "` "] {
            assert!(super::filled(&odd.repeat(200_000)).contains('\n'));
        }
    }

    /// How long a quoted span must be to end its line, in a piece that does not fit: over 20 bytes in a clause, over 60 in prose, and never in what to
    /// do. In a piece that fits, none does.
    #[test]
    fn which_spans_end_a_line() {
        use crate::message::{Message, Part};
        let filler = "word ".repeat(40);
        type Make = fn(String) -> Part;
        let lines = |span: &str, make: Make| {
            let piece = make(format!("as printed, the two {filler}have `{span}` here: "));
            super::laid_out(&Message::from(crate::m![piece, "the sentence"]), 0).len()
        };
        let (clause, to_do): (Make, Make) = (Part::AsPrinted, Part::ToDo);
        let prose: Make = |text| Part::Unsorted(format!("so {text}"));
        // (the piece and "the sentence" are two lines; a span that ends its line makes a third)
        for (n, in_a_clause, in_prose) in [(20, 2, 1), (21, 3, 1), (60, 3, 1), (61, 3, 2)] {
            let span = "s".repeat(n);
            assert_eq!(
                (lines(&span, clause), lines(&span, prose)),
                (in_a_clause, in_prose),
                "{n}"
            );
            assert_eq!(lines(&span, to_do), 2, "{n}");
        }
        let fits = Message::from(crate::m![
            Part::AsPrinted(format!(
                "as printed, the two have `{}` here: ",
                "s".repeat(50)
            )),
            "x".repeat(super::LINE)
        ]);
        assert_eq!(super::laid_out(&fits, 0).len(), 2);
    }

    /// Where no clause speaks of the two sides as they are printed and the sentence fits its line, the sentence comes before what the sides compute to.
    /// A sentence that does not fit keeps its place. So does one behind a clause on the printed sides, and one behind a clause that says all that
    /// differs between the computed sides and fits its line.
    #[test]
    fn a_short_sentence_comes_before_what_its_sides_compute_to() {
        use crate::message::{Message, Part};
        let unfolded = format!("(List ℕ × {})", "x".repeat(super::LINE));
        let computed = format!(
            "computed as far as they go, the two types differ only where one has `{unfolded}` (expected) and the other has `ℕ` (found)"
        );
        let first_words = |message: &Message, around: usize| -> Vec<String> {
            (super::laid_out(message, around).iter())
                .map(|line| line.trim().chars().take(12).collect())
                .collect()
        };
        let short = "expected type `Toks`, but this has type `Lft`".to_string();
        let message = |clauses: String, sentence: &str| {
            Message::from(crate::m![
                Part::AsPrinted(format!("{clauses}: ")),
                sentence.to_string()
            ])
        };
        let led_by_the_sentence = ["expected typ", "computed as ", "(expected) a"];
        let moved = message(computed.clone(), &short);
        assert_eq!(first_words(&moved, 60), led_by_the_sentence);
        holds_the_one_lines_letters(&moved, &super::laid_out(&moved, 60));
        // (the line has what the caller writes on it too)
        let around = super::LINE - short.len();
        assert_eq!(first_words(&moved, around), led_by_the_sentence);
        assert_eq!(first_words(&moved, around + 1)[0], "computed as ");
        let long = format!("expected type `{}`, but this has type `B`", "a".repeat(250));
        assert_eq!(
            first_words(&message(computed.clone(), &long), 0)[0],
            "computed as "
        );
        let with_the_printed = message(format!("{CLAUSE}; {computed}"), &short);
        assert_eq!(
            first_words(&with_the_printed, 0)[..2],
            ["as printed, ", "computed as "]
        );
        // (a clause that says all that differs, whole on its line, leads; one that says where the two first differ does not)
        let wide = format!(
            "expected type `F {}`, but this has type `G`",
            "a".repeat(100)
        );
        for (says, leads) in [
            ("differ only", "computed as "),
            ("first differ", "expected typ"),
        ] {
            let pointing = format!(
                "computed as far as they go, the two types {says} where one has `bytes` (expected) and the other has `hbits` (found)"
            );
            assert_eq!(
                first_words(&message(pointing, &wide), 40)[0],
                leads,
                "{says}"
            );
        }
        // (what to do still leads, and the sentence then has two columns before it and no more)
        let mut parts = crate::m![Part::AsPrinted(format!("{computed}: ")), short.clone()];
        parts.push(Part::ToDo(" — do this".to_string()));
        assert_eq!(
            first_words(&Message::from(parts), around + 1)[..3],
            ["do this", "expected typ", "computed as "]
        );
    }

    /// A hint that may not bear on the refusal does not lead. It follows what is known: what to do, and where the two sides differ. With neither, it
    /// follows the sentence. Where a trial run has borne it out, it leads. Advice that may not bear is placed likewise.
    #[test]
    fn a_hint_that_may_not_bear_does_not_lead() {
        use crate::message::{Message, Part};
        let sentence = format!("expected type `{}`, but this has type `B`", "a".repeat(250));
        let may_do = |hint: &str, unfolds: &[&str]| {
            Part::MayDo(Box::new(crate::message::MayDo {
                hint: hint.to_string(),
                unfolds: unfolds.iter().map(|name| name.to_string()).collect(),
                on_unfolding: !unfolds.is_empty(),
                on_natives: false,
            }))
        };
        let hint = || {
            may_do(
                " — `f` does not unfold here: if the body needs it, name it",
                &["M.f"],
            )
        };
        let first_words = |message: &Message| -> Vec<String> {
            (super::laid_out(message, 0).iter())
                .map(|line| line.trim().chars().take(12).collect())
                .collect()
        };
        let with_a_clause = Message::from(crate::m![
            Part::AsPrinted(format!("{CLAUSE}: ")),
            sentence.clone(),
            " — a reason",
            hint()
        ]);
        assert_eq!(
            first_words(&with_a_clause),
            [
                "as printed, ",
                "`f` does not",
                "expected typ",
                "but this has",
                "a reason"
            ]
        );
        holds_the_one_lines_letters(&with_a_clause, &super::laid_out(&with_a_clause, 0));
        // Clauses that show nothing do not lead: the sentence comes before them. With one beside them that shows a term, all keep
        // their place.
        const SILENT: &str = "what the two types compute to is not shown, because one could not be computed (computing it took more than 200000 steps)";
        let with_a_silent_clause = Message::from(crate::m![
            Part::AsPrinted(format!("{SILENT}: ")),
            sentence.clone(),
            " — a reason",
            hint()
        ]);
        assert_eq!(
            first_words(&with_a_silent_clause),
            [
                "expected typ",
                "but this has",
                "what the two",
                "`f` does not",
                "a reason"
            ]
        );
        let lines = super::laid_out(&with_a_silent_clause, 0);
        holds_the_one_lines_letters(&with_a_silent_clause, &lines);
        let with_both = Message::from(crate::m![
            Part::AsPrinted(format!("{CLAUSE}; {SILENT}: ")),
            sentence.clone()
        ]);
        assert_eq!(
            first_words(&with_both),
            [
                "as printed, ",
                "what the two",
                "expected typ",
                "but this has"
            ]
        );
        // (whatever the reason in the brackets quotes; so too "the first 4096 bytes …"; and what to do still leads)
        for silent in [
            "what the two types compute to is not shown, because one could not be computed (it holds an `unfold … in`)",
            "as printed, the first 4096 bytes of the two types are identical",
            "computed as far as they go, the first 4096 bytes of the two types are identical",
        ] {
            let message = Message::from(crate::m![
                Part::AsPrinted(format!("{silent}: ")),
                sentence.clone(),
                Part::ToDo(" — do this".to_string())
            ]);
            let first: String = silent.chars().take(12).collect();
            assert_eq!(
                first_words(&message),
                ["do this", "expected typ", "but this has", &first]
            );
        }
        // (that the two print alike from end to end is a finding: it leads)
        let alike = Message::from(crate::m![
            Part::AsPrinted("as printed, the two types are identical: ".to_string()),
            sentence.clone()
        ]);
        assert_eq!(
            first_words(&alike),
            ["as printed, ", "expected typ", "but this has"]
        );
        let alone = Message::from(crate::m![sentence.clone(), " — a reason", hint()]);
        assert_eq!(
            first_words(&alone),
            ["expected typ", "but this has", "`f` does not", "a reason"]
        );
        let after_what_is_known = Message::from(crate::m![
            sentence.clone(),
            Part::ToDo(" — do this".to_string()),
            hint()
        ]);
        assert_eq!(
            first_words(&after_what_is_known),
            ["do this", "`f` does not", "expected typ", "but this has"]
        );
        let mut advised = Message::from(crate::m![
            Part::AsPrinted(format!("{CLAUSE}: ")),
            sentence.clone()
        ]);
        let mut after_advice = advised.clone();
        advised.advise_perhaps("write it out if you mean another");
        assert_eq!(
            first_words(&advised),
            [
                "as printed, ",
                "write it out",
                "expected typ",
                "but this has"
            ]
        );
        holds_the_one_lines_letters(&advised, &super::laid_out(&advised, 0));
        // (after advice that is known to bear it goes along with that)
        after_advice.advise("do this");
        after_advice.advise_perhaps("write it out if you mean another");
        assert_eq!(
            first_words(&after_advice),
            [
                "do this; wri",
                "as printed, ",
                "expected typ",
                "but this has"
            ]
        );
        // A trial run bears out the hint that advises all that the run unfolded, and no other hint.
        let both = || {
            Message::from(crate::m![
                Part::AsPrinted(format!("{CLAUSE}: ")),
                sentence.clone(),
                hint(),
                may_do(" — `g` has holes", &[])
            ])
        };
        let hedged = [
            "as printed, ",
            "`f` does not",
            "`g` has hole",
            "expected typ",
            "but this has",
        ];
        let one_line = crate::message::antt_syntax::message(&both());
        assert_eq!(first_words(&both()), hedged);
        for (unfolded, leads) in [
            (&["M.f"][..], true),
            // (the run unfolded something else, or more than the hint names: to follow the hint is not what was tried)
            (&["M.secret"][..], false),
            (&["M.f", "M.secret"][..], false),
            (&[][..], false),
        ] {
            let mut message = both();
            message.a_trial_bore_the_hint_out(unfolded);
            match leads {
                true => assert_eq!(
                    first_words(&message),
                    [
                        "`f` does not",
                        "as printed, ",
                        "`g` has hole",
                        "expected typ",
                        "but this has"
                    ]
                ),
                false => assert_eq!(first_words(&message), hedged, "{unfolded:?}"),
            }
            assert_eq!(crate::message::antt_syntax::message(&message), one_line);
        }
    }

    /// Where a line is broken, the words that lead up to a span go with it to the next line.
    #[test]
    fn a_label_stays_beside_its_term() {
        use crate::message::{Message, Part};
        let [x, at, y] = ["x".repeat(50), "p".repeat(50), "y".repeat(50)];
        let message = Message::from(crate::m![
            Part::AsPrinted(format!(
                "as printed, the two types differ only where one has `{x}` (expected), right after `{at}`, and the other has `{y}` (found): "
            )),
            "the sentence"
        ]);
        assert_eq!(
            super::laid_out(&message, 0),
            [
                format!(
                    "as printed, the two types differ only where one has `{x}` (expected), right after `{at}`"
                ),
                format!("  and the other has `{y}` (found)"),
                "  the sentence".to_string(),
            ]
        );
    }

    /// The first line holds the first long span, also where the message begins with it.
    #[test]
    fn the_first_line_holds_a_term() {
        let name = "a_constructor_with_a_name_that_is_longer_than_sixty_bytes_by_some_way";
        let message = crate::message::Message::from(format!(
            "`{name}`, a constructor of {}",
            "word ".repeat(40)
        ));
        let lines = super::laid_out(&message, 0);
        assert_eq!(lines[0], format!("`{name}`"), "{lines:#?}");
        holds_the_one_lines_letters(&message, &lines);
        let (a, b) = ("a".repeat(250), "b".repeat(250));
        let message =
            crate::message::Message::from(format!("expected type `{a}`, but this has type `{b}`"));
        assert_eq!(
            super::laid_out(&message, 40),
            [
                format!("expected type `{a}`"),
                format!("  but this has type `{b}`")
            ]
        );
    }

    /// One cap for the whole message, as on one line. What is counted and not shown is the end of the last pieces.
    #[test]
    fn the_lines_have_one_cap() {
        use crate::message::{Message, Part};
        let remarks: Vec<String> = (0..8)
            .map(|k| format!(" — remark {k} {}", "word ".repeat(200)))
            .collect();
        let message = Message::from(crate::m![
            "the sentence",
            remarks.concat(),
            Part::ToDo(" — do this".to_string())
        ]);
        let lines = super::laid_out(&message, 0);
        assert_eq!(lines[0], "do this — the sentence");
        let shown: usize = lines.iter().map(|line| line.trim().len()).sum();
        assert!(shown <= SHOWN_CAP + "…[+99999 bytes]".len(), "{shown}");
        assert!(
            lines.last().unwrap().contains("…[+") && lines.last().unwrap().ends_with(" bytes]"),
            "{lines:#?}"
        );
    }

    /// A place is written as the caller writes it, in what was found and in the advice, whether the message fits one line or not.
    #[test]
    fn the_lines_write_places_as_the_caller_does() {
        use crate::message::{Message, Place};
        let src = "ab\ncd\n";
        let map = crate::span::LineMap::new(src);
        let place = |at: u32| {
            Place::new(
                src,
                &map,
                crate::span::Span {
                    start: at,
                    end: at + 1,
                },
            )
        };
        let written = |place: &Place| format!("<{}>", place.at().start);
        for filler in ["", &"word ".repeat(50)] {
            let mut message =
                Message::from(crate::m!["see ", place(0), format!(" {filler}— a remark")]);
            message.advise(crate::m!["look at ", place(3)]);
            let theirs = super::laid_out_placing(&message, 0, &written).join("\n");
            assert!(
                theirs.contains("see <0>") && theirs.contains("look at <3>"),
                "{theirs}"
            );
            let ours = super::laid_out(&message, 0).join("\n");
            assert!(
                ours.contains("see 1:1") && ours.contains("look at 2:1"),
                "{ours}"
            );
        }
    }

    /// A pair as a text: long halves lose their middles; a half that cannot be quoted, or two that then read alike, give nothing.
    #[test]
    fn a_pair_as_a_text() {
        use crate::message::Part;
        let told = |x: &str, y: &str| {
            let (x, y) = (Part::AsPrinted(x.into()), Part::AsPrinted(y.into()));
            super::the_pair_as_text("types", ("expected", &x), ("found", &y), 2)
        };
        assert_eq!(
            told("x", "y").as_deref(),
            Some(
                "computed as far as they go, the two types differ only where one has `x` (expected) and the other has `y` (found), in 2 places"
            )
        );
        let long = |middle: &str| format!("{}{middle}{}", "a".repeat(150), "b".repeat(150));
        assert!(told(&long("x"), "y").is_some_and(|said| said.contains(" bytes]…")));
        // (though the shorter of two parts may have 400 bytes, and one of these would stand whole)
        assert_eq!(told(&long("x"), &long("y")), None);
        // (the shorter of two stands whole up to 424 bytes, on either side; the longer keeps 100 and 60)
        let (short, longer) = ("s".repeat(424), "t".repeat(900));
        for said in [told(&short, &longer), told(&longer, &short)] {
            let said = said.expect("a pair");
            assert!(said.contains(&format!("`{short}`")), "{said}");
            assert!(
                said.contains(&format!(
                    "`{}…[740 bytes]…{}`",
                    "t".repeat(100),
                    "t".repeat(60)
                )),
                "{said}"
            );
        }
        assert_eq!(told("a `b`", "y"), None);
        assert_eq!(
            told(&format!("a {}", antt_text::print::CUT_MARKER), "y"),
            None
        );
    }

    /// Of the two parts that a clause quotes, the shorter may have 400 bytes and the longer 160: one of 300 bytes beside one of 900 stands whole. Two of
    /// 900 both lose their middles, the shorter at 400.
    #[test]
    fn the_shorter_of_two_differing_parts_is_quoted_further() {
        let long = "AFamilyOverManyArgumentsWithAVeryLongNameThatFillsTheLineOfTheMessage";
        let told = |x: &str, y: &str| {
            let (x, y) = (format!("{long} ({x}) z"), format!("{long} ({y}) z"));
            where_they_differ("types", ("expected", &x), ("found", &y))
        };
        let (short, longer) = ("a b ".repeat(75), "c d ".repeat(225));
        let (short, longer) = (short.trim_end(), longer.trim_end());
        let said = told(short, longer);
        assert!(
            said.contains(&format!("one has `{short}` (expected)")),
            "{said}"
        );
        assert!(
            said.contains("the other has `c d ") && said.contains(" bytes]…"),
            "{said}"
        );
        // (whichever side it is)
        let said = told(longer, short);
        assert!(
            said.contains(&format!("the other has `{short}` (found)")),
            "{said}"
        );
        let nearly = "e f ".repeat(224);
        let said = told(nearly.trim_end(), longer);
        assert_eq!(said.matches(" bytes]…").count(), 2, "{said}");
        let halves: Vec<&str> = said.split('`').skip(1).step_by(2).collect();
        assert!(
            halves[0].len() > 400 && halves[0].len() < 440,
            "{}",
            halves[0].len()
        );
        assert!(halves.last().is_some_and(|half| half.len() < 200), "{said}");
    }

    /// A level that is not solved yet, against another level, is passed over: the next difference is told, as the first and never as the only one. Two whole texts that differ in
    /// such levels alone get no clause. Two that are cut and agree so far are said to.
    #[test]
    fn an_unsolved_level_is_passed_over() {
        let long = "AFamilyOverManyArgumentsWithAVeryLongNameThatFillsTheLineOfTheMessage";
        let told = |x: &str, y: &str| {
            let (x, y) = (format!("{long} {x}"), format!("{long} {y}"));
            where_they_differ("types", ("expected", &x), ("found", &y))
        };
        let said = told("{0} {A = ℕ} (f a) c", "{?ℓ2} {A = ℕ} (f b) c");
        assert!(
            said.starts_with(
                "as printed, the two types first differ where one has `a` (expected), right after `"
            ),
            "{said}"
        );
        // (on either side; against a compound level, in one, and against another that is open; level by level in a list of them. Levels are printed with `+` and `⊔`)
        for (x, y) in [
            ("{?ℓ2}", "{0}"),
            ("{κ + 1}", "{?ℓ2}"),
            ("{?ℓ1}", "{?ℓ2}"),
            ("{1}", "{?ℓ0 + 1}"),
            ("{κ + 2}", "{?ℓ0 + 1}"),
            ("{κ ⊔ 1}", "{?ℓ0 ⊔ ?ℓ1}"),
            ("{0, κ + 1}", "{?ℓ0, ?ℓ1}"),
            ("{0, κ + 1}", "{0, ?ℓ1 + 1}"),
            ("{1}", "{1 ⊔ ?ℓ0}"),
            ("{1 ⊔ ?ℓ0, κ}", "{1, κ}"),
        ] {
            let said = told(&format!("{x} (f a) c"), &format!("{y} (f b) c"));
            assert!(
                said.contains("first differ where one has `a` (expected)"),
                "{x} / {y}: {said}"
            );
        }
        assert_eq!(told("{0} {A = ℕ} (f a)", "{?ℓ2} {A = ℕ} (f a)"), "");
        // (a level after the difference too)
        let said = told("(f a) {0} c", "(f b) {?ℓ2} c");
        assert!(said.contains("first differ where one has `a`"), "{said}");
        // (a closed level beside an open one is held to its own: the first of these two lists differs)
        let said = told("{0, κ} (f a) c", "{1, ?ℓ1} (f b) c");
        assert!(said.contains("first differ where one has `0"), "{said}");
        // (a term's `?N` is not passed over, nor a named argument that holds one)
        assert_eq!(told("(g 0) (f a) c", "(g ?2) (f b) c"), "");
        assert_eq!(told("{A = ℕ} (f a) c", "{A = ?2} (f b) c"), "");
        let cut = antt_text::print::CUT_MARKER;
        let said = told(
            &format!("{{0}} (f a) {cut}"),
            &format!("{{?ℓ2}} (f a) {cut}"),
        );
        assert_eq!(
            said,
            "as printed, the first 4096 bytes of the two types are identical apart from levels that are not solved yet: "
        );
        assert!(super::shows_nothing(&said));
        // (the printer cuts by bytes, so past the level the two are cut at unlike places, and perhaps within a word)
        for (x, y) in [
            ("plus x y", "plus x"),
            ("plus x", "pl"),
            ("plus (x", "plus (x y) z"),
        ] {
            let again = told(
                &format!("{{0}} (f a) {x} {cut}"),
                &format!("{{?ℓ2}} (f a) {y} {cut}"),
            );
            assert_eq!(again, said, "{x} / {y}");
        }
    }

    /// Two names of one bound variable can differ in length, so that two texts that agree are cut at unlike places. A last whole word that differs is a difference all the same.
    #[test]
    fn a_cut_behind_a_renamed_binder_is_no_difference() {
        let cut = antt_text::print::CUT_MARKER;
        let long = "AFamilyOverManyArgumentsWithAVeryLongNameThatFillsTheLineOfTheMessage";
        let told = |x: &str, y: &str| {
            let x = format!("(longer : ℕ) → {long} longer × {x} {cut}");
            let y = format!("(y : ℕ) → {long} y × {y} {cut}");
            where_they_differ("types", ("expected", &x), ("found", &y))
        };
        for (x, y) in [("P", "P y"), ("al", "alpha y"), ("P lon", "P y × Q")] {
            let said = told(x, y);
            assert!(super::agree_as_far_as_read(&said), "{x} / {y}: {said}");
        }
        let said = told("alpha", "beta");
        assert!(said.contains("first differ where one has `alpha"), "{said}");
    }

    /// Of two texts that agree as far as one of them was written out nothing is said; a difference before the mark is told, and never as the only one.
    #[test]
    fn a_text_that_ends_in_the_mark_for_what_was_not_reached_is_read_up_to_the_mark() {
        let long = "AFamilyOverManyArgumentsWithAVeryLongNameThatFillsTheLineOfTheMessage";
        let told = |x: &str, y: &str| {
            let (x, y) = (format!("{long} {x}"), format!("{long} {y}"));
            where_they_differ("types", ("expected", &x), ("found", &y))
        };
        assert_eq!(told("(c 0 …[not reached]", "(c 0 …[not reached]"), "");
        assert_eq!(told("(c 0 …[not reached]", "(c 0 0 0 0 …[not reached]"), "");
        assert_eq!(told("(c 0 …[not reached]", "(c 0 0 0 1)"), "");
        let said = told("(c 1 0 …[not reached]", "(c 0 0 0 1)");
        assert!(
            said.starts_with(
                "as printed, the two types first differ where one has `1 0` (expected)"
            ),
            "{said}"
        );
    }

    /// The table of groups that a printed text is read with says what a search from each position says, also where brackets do not pair.
    #[test]
    fn the_table_of_groups_is_what_a_search_finds() {
        let pieces = ["(", ")", "{", "]", "x", ","];
        let mut texts = vec![String::new()];
        let mut longest = texts.clone();
        for _ in 0..5 {
            longest = (longest.iter())
                .flat_map(|t| pieces.map(|p| format!("{t} {p}")))
                .collect();
            texts.extend(longest.clone());
        }
        for text in &texts {
            let p = super::Printed::of(text, super::SHOWN_CAP);
            for i in 0..=p.len() {
                let mut depth = 0;
                let mut start = 0;
                for j in (0..i).rev() {
                    if p.opens(j) && depth == 0 {
                        start = j + 1;
                        break;
                    } else if p.opens(j) {
                        depth -= 1;
                    } else if p.closes(j) {
                        depth += 1;
                    }
                }
                let (mut depth, mut end) = (0, p.len());
                for j in i..p.len() {
                    if p.opens(j) {
                        depth += 1;
                    } else if p.closes(j) {
                        if depth == 0 {
                            end = j;
                            break;
                        }
                        depth -= 1;
                    }
                }
                assert_eq!(
                    (p.group_start(i), p.group_end(i)),
                    (start, end),
                    "{text}: {i}"
                );
            }
        }
    }

    /// Every text of up to `most` of `pieces`, with a blank before each piece.
    fn texts_of(pieces: &[&str], most: usize) -> Vec<String> {
        let mut texts = vec![String::new()];
        let mut longest = texts.clone();
        for _ in 0..most {
            longest = (longest.iter())
                .flat_map(|t| pieces.iter().map(move |p| format!("{t} {p}")))
                .collect();
            texts.extend(longest.clone());
        }
        texts
    }

    /// Where the item that holds position `from` of the tokens `t` ends, by a search from there.
    fn item_end_by_a_search(t: &[&str], from: usize) -> usize {
        let (mut depth, mut lets) = (0, 0);
        for (j, token) in t.iter().enumerate().skip(from) {
            match *token {
                "(" | "{" | "[" => depth += 1,
                ")" | "}" | "]" if depth == 0 => return j,
                ")" | "}" | "]" => depth -= 1,
                _ if depth > 0 => {}
                "," | ";" | "|" => return j,
                "let" => lets += 1,
                "in" if lets == 0 => return j,
                "in" => lets -= 1,
                _ => {}
            }
        }
        t.len()
    }

    /// What [`super::binders`] is to say of the token at `i` of `t`, by a search from that token for each form of binder. Texts that no printer writes can fit several
    /// forms: then the form counts whose first token stands nearest, and a `λ`'s run counts last.
    fn bound_by_a_search(t: &[&str], i: usize) -> Option<super::Bound> {
        let n = t.len();
        let is = |k: usize, what: &str| k < n && t[k] == what;
        let opens = |k: usize| matches!(t[k], "(" | "{" | "[");
        let closes = |k: usize| matches!(t[k], ")" | "}" | "]");
        let a_name = |k: usize| {
            k < n
                && !opens(k)
                && !closes(k)
                && !matches!(
                    t[k],
                    "," | ";"
                        | ":"
                        | "="
                        | "."
                        | "|"
                        | "↦"
                        | "→"
                        | "λ"
                        | "let"
                        | "in"
                        | "elim"
                        | "as"
                        | "record"
                )
        };
        let ends_a_run = |k: usize| t[k].ends_with('.');
        // the bracket that opens the group around position `k`, and the one that closes it
        let opener = |k: usize| {
            let mut depth = 0;
            (0..k).rev().find(|j| {
                let found = opens(*j) && depth == 0;
                depth += usize::from(closes(*j));
                depth -= usize::from(opens(*j) && !found);
                found
            })
        };
        let closer = |k: usize| {
            let mut depth = 0;
            let found = (k..n).find(|j| {
                let found = closes(*j) && depth == 0;
                depth += usize::from(opens(*j));
                depth -= usize::from(closes(*j) && !found);
                found
            });
            found.unwrap_or(n)
        };
        let part_end = |k: usize| match opens(k) {
            true => (closer(k + 1) + 1).min(n),
            false => k + 1,
        };
        let from = |at: usize| super::Bound {
            scope: (at, item_end_by_a_search(t, at.min(n))),
            label: false,
        };
        // the items of the group that `open` opens, each from its first position up to its end
        let items = |open: usize| {
            let (close, mut at, mut all) = (closer(open + 1), open + 1, Vec::new());
            while at < close {
                all.push((at, item_end_by_a_search(t, at)));
                at = all[all.len() - 1].1 + 1;
            }
            all
        };
        // (each with the position of the form's first token)
        let mut found: Vec<(usize, super::Bound)> = Vec::new();
        // `(x y : A)` and `(x y. t)`
        let names_before = (0..i).rev().take_while(|k| a_name(*k) && !ends_a_run(*k));
        if let Some(open) = i.checked_sub(names_before.count() + 1)
            && t[open] == "("
            && a_name(i)
        {
            let after = (i..n).find(|k| !a_name(*k) || ends_a_run(*k)).unwrap_or(n);
            if is(after, ":") {
                found.push((open, from(closer(i) + 1)));
            } else if a_name(after) {
                found.push((open, from(after + 1)));
            }
        }
        // `{x : A} → B` and `record {x : A; y : B}`
        if let Some(open) = opener(i)
            && t[open] == "{"
            && a_name(open + 1)
            && is(open + 2, ":")
        {
            let close = closer(i);
            let after_record = open > 0 && t[open - 1] == "record";
            if !after_record
                && items(open).len() == 1
                && items(open)[0].1 == close
                && is(close + 1, "→")
            {
                if i == open + 1 {
                    found.push((open, from(close + 1)));
                }
            } else if let Some((_, end)) = items(open).into_iter().find(|item| item.0 == i)
                && a_name(i)
                && is(i + 1, ":")
                && end < close
            {
                let scope = (end + 1, close);
                found.push((open, super::Bound { scope, label: true }));
            }
        }
        // `elim e as P [ c x {l = y} (z → h) ↦ t ]`: the part of the case's pattern that holds the token, which is the token itself or a group of five tokens
        let part = match opener(i).filter(|open| a_name(open + 1) && a_name(open + 3)) {
            Some(open) if is(open, "(") && is(open + 2, "→") && is(open + 4, ")") => {
                [open + 1, open + 3].contains(&i).then_some(open)
            }
            Some(open) if is(open, "{") && is(open + 2, "=") && is(open + 4, "}") => {
                (i == open + 3).then_some(open)
            }
            _ => None,
        };
        let part = part.or(a_name(i).then_some(i));
        if let Some(part) = part
            && let Some(open) = opener(part)
            && t[open] == "["
        {
            // (how far an `elim e as P` has been read when the bracket comes)
            let (mut read, mut k) = (0, opener(open).map_or(0, |outer| outer + 1));
            while k < open {
                read = match t[k] {
                    "elim" => 1,
                    "as" if read == 1 => 2,
                    "[" | ")" | "}" | "]" | "," | ";" | "|" => 0,
                    _ => read,
                };
                k = part_end(k);
            }
            let item = items(open)
                .into_iter()
                .find(|(at, end)| (*at..*end).contains(&part));
            if let (2, Some((at, end))) = (read, item) {
                let mut arrow = at;
                while arrow < end && t[arrow] != "↦" {
                    arrow = part_end(arrow);
                }
                if at < part && part < arrow && arrow < end {
                    found.push((open, from(arrow + 1)));
                }
            }
        }
        // `let x : A = d in u`, `let x = d in u`
        if i > 0 && t[i - 1] == "let" && a_name(i) && (is(i + 1, ":") || is(i + 1, "=")) {
            let its_in = item_end_by_a_search(t, i);
            if is(its_in, "in") {
                found.push((i - 1, from(its_in + 1)));
            }
        }
        // `φ ↦ j. u`
        if i > 0 && t[i - 1] == "↦" && a_name(i) && ends_a_run(i) {
            found.push((i - 1, from(i + 1)));
        }
        if let Some((_, bound)) = found.into_iter().max_by_key(|(first, _)| *first) {
            return Some(bound);
        }
        // `λ x {A} {B = b} (y : T) z. t`: backward over what a λ's binders may hold: words that end no run, braces, `=`, and a binder with its type in its brackets
        let mut k = i;
        let in_a_run = loop {
            let Some(before) = k.checked_sub(1) else {
                break false;
            };
            k = before;
            match t[k] {
                "λ" => break true,
                "{" | "}" | "=" => {}
                ")" => {
                    let mut depth = 1;
                    while let (true, Some(before)) = (depth > 0, k.checked_sub(1)) {
                        k = before;
                        match t[k] {
                            ")" => depth += 1,
                            "(" => depth -= 1,
                            _ => {}
                        }
                    }
                    if depth > 0 {
                        break false;
                    }
                }
                "(" | "[" | "]" | "," | ";" => break false,
                word if word.ends_with('.') => break false,
                _ => {}
            }
        };
        let a_word = !matches!(
            t[i],
            "λ" | "(" | ")" | "{" | "}" | "=" | "." | "[" | "]" | "," | ";"
        );
        (a_word && in_a_run && !is(i + 1, "="))
            .then(|| from(if is(i + 1, "}") { i + 2 } else { i }))
    }

    /// So do the tables of where an item ends and of which tokens bind a name, and where.
    #[test]
    fn the_tables_of_items_and_of_binders_are_what_a_search_finds() {
        let after = |head: &str, texts: Vec<String>| -> Vec<String> {
            texts.iter().map(|t| format!("{head}{t}")).collect()
        };
        let before = |texts: Vec<String>, tail: &str| -> Vec<String> {
            texts.iter().map(|t| format!("{t} {tail}")).collect()
        };
        let texts = [
            // a λ's run, a binder with its type, a line
            texts_of(
                &["(", ")", "{", "}", "=", ",", ".", "|", "λ", "x", "y.", ":"],
                4,
            ),
            texts_of(&["let", "in", "x", ":", "=", "(", ")", "|", "λ", "y."], 5),
            texts_of(&["↦", "y.", "x", "(", ")", "[", "]", "|"], 4),
            // an `elim`'s cases, and what tells them from a system
            after(
                "elim x as x [",
                texts_of(&["x", "(", ")", "→", "{", "}", "=", "↦", "|", "]"], 5),
            ),
            after(
                "elim x as x [ x ( x → x ) { x = x }",
                texts_of(&["x", "(", ")", "↦", "|", "]", "let", "in"], 4),
            ),
            before(
                texts_of(&["elim", "as", "x", "(", ")", "[", "]", ","], 5),
                "[ x x ↦ x ]",
            ),
            // an implicit function type and a record type
            after("{ x :", texts_of(&["x", ":", ";", "}", "→", "{"], 5)),
            after("record { x :", texts_of(&["x", ":", ";", "}", "→", "{"], 5)),
        ];
        for text in texts.iter().flatten() {
            let p = super::Printed::of(text, super::SHOWN_CAP);
            let tokens: Vec<&str> = (0..p.len()).map(|i| p.at(i)).collect();
            for (i, end) in (super::item_ends(&|i| p.at(i), &p.groups).iter()).enumerate() {
                assert_eq!(*end, item_end_by_a_search(&tokens, i), "{text}: {i}");
            }
            for i in 0..p.len() {
                assert_eq!(p.bound[i], bound_by_a_search(&tokens, i), "{text}: {i}");
            }
        }
    }

    /// Never panics on brackets that do not pair or texts that end early: every text of up to three
    /// pieces against every seventh such text, alone, after a long name, and in an `elim`'s cases under a binder.
    #[test]
    fn where_they_differ_takes_any_text() {
        let long = "Algebra.Structures.CommutativeMonoid".repeat(2);
        for pieces in [
            &["(", ")", ",", "λ", "x.", "?0", ":", "ℕ", "+"][..],
            &["[", "]", "{", "}", "let", "in", "↦", "x.", "x", ":", "|"][..],
        ] {
            let texts = texts_of(pieces, 3);
            for a in &texts {
                for b in texts.iter().step_by(7) {
                    where_they_differ("types", ("expected", a), ("found", b));
                    for head in [&long, &format!("{long} (λ x. elim x as x [")] {
                        let (a, b) = (format!("{head}{a}"), format!("{head}{b}"));
                        where_they_differ("types", ("expected", &a), ("found", &b));
                    }
                }
            }
        }
    }

    /// A text that ends where the other goes on is told so, with what follows: a pair against its first equation begins and can end as that does.
    #[test]
    fn a_text_that_ends_where_the_other_goes_on_is_told_so() {
        let one = format!("Path A (f {}) []", "(g x) ".repeat(40));
        let pair = format!("{one} × Path A (h x) []");
        assert_eq!(
            where_they_differ("types", ("expected", &pair), ("found", &one)),
            "as printed, the two types agree until one ends (found), and the other goes on with `× Path A (h x) []` (expected): "
        );
        assert_eq!(
            where_they_differ("types", ("expected", &one), ("found", &pair)),
            "as printed, the two types agree until one ends (expected), and the other goes on with `× Path A (h x) []` (found): "
        );
        let under = |text: &str| format!("(y : A) → {text}");
        let said = where_they_differ(
            "types",
            ("expected", &under(&format!("{one} × P y"))),
            ("found", &under(&one)),
        );
        assert!(said.ends_with("beneath the binder `y`: "), "{said}");
        // (a short text is seen to end)
        assert_eq!(
            where_they_differ("types", ("expected", "A × B"), ("found", "A")),
            ""
        );
    }

    /// A side that could not be written out is named as such, with the head of the other side,
    /// instead of the clause saying nothing.
    #[test]
    fn an_unwritten_side_is_named_with_the_others_head() {
        let shown = crate::elab::NOT_SHOWN;
        let said = where_they_differ(
            "types",
            ("expected", shown),
            ("found", "shows c.reg whole 0"),
        );
        assert!(
            said.starts_with(
                "as printed, the two types cannot be compared, the expected side could not be written out"
            ) && said.contains("the other side begins `shows c.reg whole 0` (found)")
                && super::shows_nothing(&said),
            "{said}"
        );
        let said = where_they_differ("types", ("expected", "A × B"), ("found", shown));
        assert!(
            said.contains("the found side could not be written out"),
            "{said}"
        );
        let said = where_they_differ("types", ("expected", shown), ("found", shown));
        assert!(
            said.contains("neither side could be written out") && super::shows_nothing(&said),
            "{said}"
        );
    }

    /// What to write comes before what was tried, and a long side of a comparison keeps its head and
    /// its end.
    #[test]
    fn an_obligation_s_text_says_what_to_write_first_and_abridges_what_was_tried() {
        use super::{
            ConstraintKind, ConstraintRef, Edit, Obligation, Origin, OriginKind, Shown, Stuck,
        };
        let at = crate::span::Span::at(0);
        let long = format!("elim Option {} end", "(λ x. x) ".repeat(400));
        let o = Obligation {
            id: "?1".into(),
            span: at,
            origin: Origin {
                kind: OriginKind::Implicit,
                head: Some("f".into()),
                binder: Some("a".into()),
                from: None,
                site: at,
                describe: "the implicit argument {a} of `f`".into(),
            },
            ty: Shown::text("A"),
            constraints: vec![ConstraintRef::new(
                ConstraintKind::Value,
                "?1".into(),
                long.clone(),
                at,
                Stuck::FlexFlex,
            )],
            decided_by: vec![Edit {
                edit: "f {a = ▢}".into(),
                at,
                slot_type: Shown::text("A"),
            }],
            note: Some("a note".into()),
        };
        let text = super::obligation_text(&o);
        let starts: Vec<&str> = text.lines().map(|l| &l[..l.len().min(9)]).collect();
        assert_eq!(
            starts,
            ["  to deci", "  note: a", "  ⊢ ?1 ", "  tried: "],
            "{text}"
        );
        let tried = text.lines().last().expect("a line");
        assert!(tried.len() < 700 && long.len() > 3000, "{tried}");
        // an equation is said once, and of many the first three
        let mut many = o.clone();
        let equation = |rhs: &str| {
            ConstraintRef::new(
                ConstraintKind::Value,
                "?1".into(),
                rhs.into(),
                at,
                Stuck::FlexFlex,
            )
        };
        many.constraints = ["a", "a", "b", "a", "c", "d", "e", "b"]
            .map(equation)
            .to_vec();
        let lines = super::tried_lines(&many);
        assert_eq!(lines.len(), 4, "{lines:?}");
        assert!(lines[2].starts_with("tried: `?1` ≟ `c`"), "{lines:?}");
        assert_eq!(
            lines[3],
            "(and 2 more equations, each different: antt's JSON report has them all, under `constraints`)"
        );
        assert!(
            tried.contains("`?1` ≟ `elim Option (λ x. x)")
                && tried.contains("(λ x. x)  end`: both sides"),
            "{tried}"
        );
    }

    /// [`super::DeclKind::ALL`] lists every kind, each once, and a kind reads back from its name.
    /// (`after` names every variant in a `match`, so a kind added to the enum stops this test
    /// compiling until it is given a place here, and then fails it until it is in `ALL`.)
    #[test]
    fn every_declaration_kind_is_listed_and_reads_back_from_its_name() {
        use super::DeclKind;
        let after = |k: DeclKind| match k {
            DeclKind::Definition => Some(DeclKind::Data),
            DeclKind::Data => Some(DeclKind::Record),
            DeclKind::Record => Some(DeclKind::Lifted),
            DeclKind::Lifted => Some(DeclKind::Set),
            DeclKind::Set => Some(DeclKind::None),
            DeclKind::None => None,
        };
        let walked: Vec<DeclKind> =
            std::iter::successors(Some(DeclKind::Definition), |k| after(*k)).collect();
        assert_eq!(walked, DeclKind::ALL);
        for k in DeclKind::ALL {
            assert_eq!(DeclKind::from_name(k.name()), Some(k));
        }
        assert_eq!(DeclKind::from_name("datum"), None);
    }

    /// The kind of an origin reads back from its name. (`after` names every variant in a `match`, so a variant
    /// added to the enum stops this test compiling until it has a place here, and then fails it until `from_name` knows it.)
    #[test]
    fn every_kind_of_origin_reads_back_from_its_name() {
        use super::OriginKind as K;
        let after = |k: K| match k {
            K::Placeholder => Some(K::Implicit),
            K::Implicit => Some(K::ResultDetermined),
            K::ResultDetermined => Some(K::Field),
            K::Field => Some(K::Level),
            K::Level => Some(K::Pruned),
            K::Pruned => Some(K::Projected),
            K::Projected => Some(K::Refined),
            K::Refined => Some(K::ConType),
            K::ConType => None,
        };
        for k in std::iter::successors(Some(K::Placeholder), |k| after(*k)) {
            assert_eq!(K::from_name(k.name()), Some(k));
        }
    }

    /// An auxiliary entry's texts: a short one is written as it is with no key; a body over the cap
    /// is cut there, ends with the count of what is gone, and the entry says so.
    #[test]
    fn an_auxiliary_entry_is_cut_at_the_cap_and_says_so() {
        let aux = |name: &str, what: &str, ty: &str, body: &str| crate::session::AuxReport {
            name: name.into(),
            what: what.to_string().into(),
            ty: ty.to_string().into(),
            body: body.to_string().into(),
        };
        let short = super::aux_json(&aux(
            "f.@0",
            "the implicit argument {A} of `f`",
            "Type 0",
            "ℕ",
        ));
        assert_eq!(
            short,
            serde_json::json!({"name": "f.@0", "what": "the implicit argument {A} of `f`", "type": "Type 0", "body": "ℕ"})
        );
        let body = "x".repeat(5000);
        let long = super::aux_json(&aux(
            "g.@where.go",
            "the `where`-bound function `go`",
            "ℕ → ℕ",
            &body,
        ));
        assert_eq!(long["abridged"], true);
        assert_eq!(long["type"], "ℕ → ℕ");
        let b = long["body"].as_str().unwrap();
        assert!(
            b.starts_with(&"x".repeat(SHOWN_CAP)) && b.ends_with("…[+904 bytes]"),
            "{}",
            &b[b.len() - 30..]
        );
    }

    /// A shown text says when it is not the whole of what would print: cut here at the cap, or
    /// stopped by the printer before (its marker ends the text); a text within the cap says nothing.
    #[test]
    fn a_shown_text_that_was_cut_says_so() {
        use super::{GOAL_CAP, Shown, shown_json};
        let whole = Shown::text("ℕ → ℕ");
        assert_eq!(shown_json(&whole), serde_json::json!({"glued": "ℕ → ℕ"}));
        let long = Shown::text("x".repeat(GOAL_CAP + 10));
        assert!(
            long.glued.ends_with("…[+10 bytes]"),
            "{}",
            &long.glued[GOAL_CAP - 5..]
        );
        // (a goal's record holds more than a message quotes)
        assert!(!Shown::text("x".repeat(SHOWN_CAP + 10)).cut);
        assert_eq!(shown_json(&long)["abridged"], true);
        let stopped = Shown::text(format!("suc (suc {}", antt_text::print::CUT_MARKER));
        assert_eq!(shown_json(&stopped)["abridged"], true);
        // (a printer's marker wins over the length, as in `cap`: such a text is left as it is)
        let both = Shown::text(format!(
            "{} {}",
            "x".repeat(GOAL_CAP),
            antt_text::print::CUT_MARKER
        ));
        assert!(both.cut && both.glued.ends_with(antt_text::print::CUT_MARKER));
        // (either text of a pair; a normal form that reads as `glued` is dropped)
        let unfolded = Shown::pair("f x".into(), "y".repeat(GOAL_CAP + 1));
        assert_eq!(
            (
                unfolded.normal.is_some(),
                shown_json(&unfolded)["abridged"].clone()
            ),
            (true, serde_json::json!(true))
        );
        let same = Shown::pair("f x".into(), "f x".into());
        assert_eq!(shown_json(&same), serde_json::json!({"glued": "f x"}));
    }

    /// What `antt check` shows of a text of a goal's record: all of it up to [`WHOLE_IN_TEXT`] bytes. Of a longer one, the first [`SHOWN_CAP`] bytes, how long it is, and
    /// what `antt report` has of it.
    #[test]
    fn a_long_text_of_a_goal_is_shown_whole_or_short() {
        use super::{GOAL_CAP, Shown, TextRoom, WHOLE_IN_TEXT, in_text, shown_text};
        let room = TextRoom::default();
        let just = "x".repeat(WHOLE_IN_TEXT);
        assert_eq!(in_text(&just, &room), just);
        let over = format!("{just}y");
        assert_eq!(
            in_text(&over, &room),
            format!(
                "{}…[cut: the first 4096 of 16385 bytes are shown; `antt report` has all of it]",
                "x".repeat(SHOWN_CAP)
            )
        );
        // (cut at a character's boundary)
        let wide = "→".repeat(WHOLE_IN_TEXT);
        assert!(in_text(&wide, &room).starts_with(&format!("{}…[cut", "→".repeat(SHOWN_CAP / 3))));
        // (what the record itself holds only the beginning of)
        let stopped = format!(
            "{} {}",
            "x".repeat(GOAL_CAP - 60),
            antt_text::print::CUT_MARKER
        );
        assert!(
            in_text(&stopped, &room).ends_with(
                "…[cut: the first 4096 of more than 65536 bytes are shown; `antt report` has the first 65536]"
            ),
            "{}",
            &in_text(&stopped, &room)[SHOWN_CAP..]
        );
        // (each form by itself: a short type stays whole before a long unfolded form)
        let pair = shown_text(&Shown::pair("f x".into(), over.clone()));
        assert!(
            pair.starts_with("f x  (unfolded: xxx") && pair.ends_with("has all of it])"),
            "{}",
            &pair[pair.len() - 60..]
        );
        assert!(pair.len() < SHOWN_CAP + 200);
        // (a host chooses: all that the record holds, or little, and its own words for where the whole is)
        let all = TextRoom {
            whole: GOAL_CAP,
            ..room
        };
        assert_eq!(in_text(&over, &all), over);
        let little = TextRoom {
            whole: 100,
            elsewhere: Some("`host check --goal`"),
        };
        assert_eq!(
            in_text(&over, &little),
            format!(
                "{}…[cut: the first 100 of 16385 bytes are shown; `host check --goal` has all of it]",
                "x".repeat(100)
            )
        );
        let silent = TextRoom {
            elsewhere: None,
            ..little
        };
        assert!(
            in_text(&over, &silent).ends_with("…[cut: the first 100 of 16385 bytes are shown]")
        );
    }

    /// An obligation's constraint says when one of its two sides is not the whole of what would
    /// print, as a shown term does; a constraint whose sides are whole has no such key.
    #[test]
    fn a_constraint_whose_side_was_cut_says_so() {
        use super::{
            ConstraintKind, ConstraintRef, Edit, Obligation, Origin, OriginKind, Shown, Stuck,
        };
        let at = crate::span::Span { start: 0, end: 1 };
        let stopped = format!("?0 (suc (suc {}", antt_text::print::CUT_MARKER);
        let o = Obligation {
            id: "?0".into(),
            span: at,
            origin: Origin {
                kind: OriginKind::Placeholder,
                head: None,
                binder: None,
                from: None,
                site: at,
                describe: "`_`".into(),
            },
            ty: Shown::text("ℕ"),
            constraints: vec![
                ConstraintRef::new(
                    ConstraintKind::Value,
                    "?0".into(),
                    "zero".into(),
                    at,
                    Stuck::Deferred,
                ),
                ConstraintRef::new(
                    ConstraintKind::Value,
                    stopped,
                    "zero".into(),
                    at,
                    Stuck::Deferred,
                ),
                // (a level constraint's sides do not go through the printer: only the cut at the cap)
                ConstraintRef::new(
                    ConstraintKind::Level,
                    "?ℓ0".into(),
                    "x".repeat(SHOWN_CAP + 3),
                    at,
                    Stuck::Deferred,
                ),
            ],
            decided_by: Vec::<Edit>::new(),
            note: None,
        };
        let j = super::obligation_json(&o, &|_| serde_json::Value::Null);
        let flags: Vec<_> = j["constraints"]
            .as_array()
            .expect("a list")
            .iter()
            .map(|c| c.get("abridged").cloned())
            .collect();
        assert_eq!(flags, [None, Some(true.into()), Some(true.into())]);
        assert!(
            j["constraints"][2]["rhs"]
                .as_str()
                .unwrap()
                .ends_with("…[+3 bytes]")
        );
    }

    /// An error that advises has its two parts as keys of their own; one that does not has neither.
    /// Each part is cut as a message is.
    #[test]
    fn a_report_error_that_advises_has_its_two_parts_as_keys() {
        let mut o = serde_json::json!({});
        advice_json(&mut o, "a tuple needs a type here", None);
        assert_eq!(o, serde_json::json!({}));
        advice_json(
            &mut o,
            "a tuple needs a type here",
            Some("use a typed `let`"),
        );
        assert_eq!(
            o,
            serde_json::json!({
                "finding": "a tuple needs a type here",
                "advice": "use a typed `let`",
            })
        );
        let long = format!("write `{}` here", vec!["ℕ"; 400].join(" → "));
        advice_json(&mut o, "a tuple needs a type here", Some(&long));
        assert_eq!(o["advice"], abridged(&long));
        assert_ne!(o["advice"], long);
        assert_eq!(o["abridged"], true);
    }

    /// The report's own writer: a short error is written as it is, with no `abridged` key; a long
    /// quoted type is cut in its middle in the message AND in the side that repeats it, the two
    /// still agree, and the object says `"abridged": true`.
    #[test]
    fn a_report_error_is_cut_like_the_text_form_and_says_so() {
        let mut short = serde_json::json!({});
        message_json(
            &mut short,
            "expected type `ℕ`, but this has type `Bool`",
            Some("ℕ"),
            Some("Bool"),
        );
        assert_eq!(
            short,
            serde_json::json!({
                "message": "expected type `ℕ`, but this has type `Bool`",
                "expected": {"glued": "ℕ"},
                "actual": {"glued": "Bool"},
            })
        );
        let long_ty = vec!["ℕ"; 400].join(" → ");
        let msg = format!("expected type `{long_ty}`, but this has type `Bool`");
        let mut long = serde_json::json!({});
        message_json(&mut long, &msg, Some(&long_ty), Some("Bool"));
        assert_eq!(long["abridged"], true);
        let (m, e) = (
            long["message"].as_str().unwrap(),
            long["expected"]["glued"].as_str().unwrap(),
        );
        assert!(
            m.len() <= SHOWN_CAP + 20 && e.len() <= SPAN_CAP + 40,
            "{} {}",
            m.len(),
            e.len()
        );
        // (the side is exactly what stands between the message's first pair of backticks)
        assert_eq!(m.split('`').nth(1), Some(e));
        assert!(
            e.contains("bytes]…") && e.starts_with("ℕ → ℕ") && e.ends_with("→ ℕ"),
            "{e}"
        );
        assert_eq!(long["actual"]["glued"], "Bool");
        assert!(m.ends_with(", but this has type `Bool`"), "{m}");
        // the wording with the most PRINTED terms at or before its sides (a constructor's index
        // against the expected type's): three long terms, the sides second and third, each still
        // its span
        let (t1, t2, t3) = (
            vec!["a"; 700].join(" "),
            vec!["b"; 700].join(" "),
            vec!["c"; 700].join(" "),
        );
        let msg3 =
            format!("this `{t1}` lands at index `{t2}` but the expected type `{t3}` has it there");
        let mut three = serde_json::json!({});
        message_json(&mut three, &msg3, Some(&t3), Some(&t2));
        let m3 = three["message"].as_str().unwrap();
        let spans: Vec<&str> = m3.split('`').collect();
        assert_eq!(three["actual"]["glued"].as_str(), Some(spans[3]), "{m3}");
        assert_eq!(three["expected"]["glued"].as_str(), Some(spans[5]), "{m3}");
        assert!(m3.len() <= SHOWN_CAP, "{}", m3.len());
        // a message cut only at its END, by a marker exactly as long as what it replaces (14
        // bytes past the cap), is still flagged: the flag compares the strings, not their lengths
        let just_over = "x".repeat(SHOWN_CAP + 14);
        let mut o = serde_json::json!({});
        message_json(&mut o, &just_over, None, None);
        assert_eq!(o["message"].as_str().unwrap().len(), just_over.len());
        assert_eq!(o["abridged"], true);
    }

    #[test]
    fn long_quoted_spans_keep_head_and_tail_and_the_summary_is_a_sentence() {
        let big = "x ".repeat(2000);
        let msg = format!(
            "hcom: two tubes disagree on their overlap: `f a` versus `{big}END` (at `hcom 0 1 A [{big}] a`) (in `h`)"
        );
        let a = abridged(&msg);
        assert!(a.len() < msg.len() / 2 && a.len() <= SHOWN_CAP + 20, "{a}");
        assert!(a.starts_with("hcom: two tubes disagree on their overlap: `f a` versus `x x x"));
        // the END of a long span survives (where two long types differ), the middle is counted
        assert!(a.contains("bytes]…") && a.contains("x END` (at `") && a.ends_with("(in `h`)"));
        // a span a little over the cap is left alone (the marker would be longer than the cut);
        // well over it, head and tail do not overlap and the count is what was dropped
        let just = format!("`{}`", "y".repeat(SPAN_CAP + 10));
        assert_eq!(abridged(&just), just);
        let over = format!("`{}`", "y".repeat(SPAN_CAP + 100));
        let o = abridged(&over);
        assert!(o.contains("…[100 bytes]…") && o.len() == over.len() - 100 + "…[100 bytes]…".len());
        // a short message is untouched
        assert_eq!(abridged("fine `x` here"), "fine `x` here");
        // the summary stops before ` (at `; here that part is itself long, so it is cut back to
        // a clause boundary with a count of what the message holds beyond it
        // (each quoted term kept short, so both sides of "versus" show)
        let s = summary(&msg);
        assert!(
            s.starts_with("hcom: two tubes disagree on their overlap: `f a` versus `x x"),
            "{s}"
        );
        assert!(
            !s.contains("(at") && s.contains("…` …[+") && s.len() <= SUMMARY_CAP + 24,
            "{s}"
        );
        // a multi-line elaborator message: its first line, with a count of what follows
        assert_eq!(
            summary(
                "this call is not structural — no split above it expresses it:\n  (long table)"
            ),
            "this call is not structural — no split above it expresses it: …[+15 bytes]"
        );
        // a one-line message that fits: itself, no marker
        assert_eq!(summary("`x` is not in scope"), "`x` is not in scope");
        // one enormous span (a 20 000-arrow type) still comes back capped with its end kept
        let ty = format!("expected `{}ℕ` but this is `zero`", "ℕ → ".repeat(20_000));
        assert!(abridged(&ty).len() <= SHOWN_CAP + 20);
        assert!(abridged(&ty).contains("→ ℕ` but this is `zero`"));
    }

    fn shown_in(text: &str) -> Vec<u32> {
        let mut shown: crate::hash::Set<u32> = Default::default();
        metavariables_shown(text, &mut shown);
        shown.into_sorted().collect()
    }

    #[test]
    fn a_metavariable_is_told_from_what_only_looks_like_one() {
        // as antt prints them: alone, applied, in brackets, in a pair, straight after a backtick
        assert_eq!(shown_in("?2"), [2]);
        assert_eq!(shown_in("x ≔ ?2 a b : Vec ℕ (?5 y)"), [2, 5]);
        assert_eq!(shown_in("tried: `?0` ≟ `?2 ?0`"), [0, 2]);
        assert_eq!(shown_in("⟨?3, ?4⟩ {?6} [?7]"), [3, 4, 6, 7]);
        assert_eq!(shown_in("first line\n?8 begins the second"), [8]);
        // the whole number, not its beginning
        assert_eq!(shown_in("?32"), [32]);
        // a name may hold `?`; a goal's id is an ordinal; a level metavariable has no digit there
        let none: [u32; 0] = [];
        assert_eq!(shown_in("x?2 : ℕ"), none);
        assert_eq!(shown_in("goal ? in `g?2`"), none);
        assert_eq!(shown_in("f/?2"), none);
        assert_eq!(shown_in("?ℓ0 ? ?name"), none);
        // through `Debug`, as the session reads a whole structure: a string's opening quote counts,
        // and a line break or a tab inside a string, which `Debug` writes as `\n`, `\t`
        let mut within: crate::hash::Set<u32> = Default::default();
        metavariables_shown_within(
            &vec!["?9", "x?1", "a\n?10 b\t?11", "say \"?12\""],
            &mut within,
        );
        assert_eq!(within.into_sorted().collect::<Vec<_>>(), [9, 10, 11, 12]);
    }

    #[test]
    fn a_place_in_a_note_becomes_a_note_at_that_place() {
        let (at, site) = (Span { start: 20, end: 23 }, Span { start: 7, end: 8 });
        let waits = |in_the_header| Waits {
            n: 2,
            at,
            said: waiting_note_text(2, "`f x`", "which waits: fill the hole "),
            place: Some(WaitedFor {
                site,
                in_the_header,
                what: "this hole".to_string(),
                then: ". Until then …".to_string(),
            }),
        };
        // no line and no column is counted: the place is the second note's span
        let (first, second) = waits(false).notes();
        let said = "?2 stands for `f x`, which waits: fill the hole (another note on ?2 marks the place). Until then …";
        assert_eq!(first, (at, said.to_string()));
        assert_eq!(second, Some((site, "?2 waits for this hole.".to_string())));
        // in the header of a block round the declaration: no second note
        let (first, second) = waits(true).notes();
        let said = "?2 stands for `f x`, which waits: fill the hole in the header of a `mod _` round this declaration. Until then …";
        assert_eq!((first, second), ((at, said.to_string()), None));
        // a sentence that speaks of no place: as it is
        let said = waiting_note_text(2, "`f x`", "which does NOT have the type expected here.");
        let plain = Waits {
            said: said.clone(),
            place: None,
            ..waits(false)
        };
        assert_eq!(plain.notes(), ((at, said), None));
        // as data: the first is of the term, the second of what it waits for, and the strings are these spelled
        let (first, second) = waits(false).noted();
        let second = second.expect("the place is in the declaration");
        assert_eq!(
            (first.kind, second.kind),
            (super::NoteKind::WaitingTerm, super::NoteKind::WaitedFor)
        );
        assert_eq!(
            waits(false).notes(),
            (first.spelled(), Some(second.spelled()))
        );
    }

    #[test]
    fn the_note_on_a_term_that_waits_is_known_by_its_first_words() {
        let note = waiting_note_text(12, "`f x`", "which waits: …");
        assert_eq!(note, "?12 stands for `f x`, which waits: …");
        assert_eq!(waiting_note(&note), Some(12));
        assert_eq!(note_kind(&note), Some("waiting-term"));
        let second = waited_for_text(12, "this `_`");
        assert_eq!(second, "?12 waits for this `_`.");
        assert_eq!(waiting_note(&second), Some(12));
        assert_eq!(note_kind(&second), Some("waited-for"));
        for k in [1, 1993] {
            assert_eq!(note_kind(&waiting_more_text(k)), Some("waiting-term"));
            assert_eq!(waiting_note(&waiting_more_text(k)), None);
        }
        assert!(waiting_more_text(1).starts_with(
            "1 more metavariable that is shown for this declaration stands for a term"
        ));
        assert!(waiting_more_text(2).starts_with(
            "2 more metavariables that are shown for this declaration stand for terms"
        ));
        for other in [
            "? stands for nothing",
            "?x stands for y",
            "?12 is solved",
            "12 stands for",
        ] {
            assert_eq!(waiting_note(other), None, "{other}");
            assert_eq!(note_kind(other), None, "{other}");
        }
        assert_eq!(note_kind("internal: something broke"), Some("internal"));
    }

    /// Each kind has a key of its own, which reads back as the kind. The ten kinds that `antt report` names have there the names that [`note_kind`] reads off the fixed first
    /// words, and one kind is a warning.
    #[test]
    fn a_kind_of_note_has_a_key_of_its_own_and_ten_have_a_name_in_the_report() {
        use super::{Note, NoteKind};
        for kind in NoteKind::ALL {
            assert_eq!(NoteKind::of_key(kind.key()), Some(kind));
            assert!(
                kind.name().is_none_or(|name| name == kind.key()),
                "{kind:?}"
            );
        }
        assert_eq!(NoteKind::of_key("remark"), None);
        let fixed = [
            (NoteKind::Internal, super::internal_note("a fault")),
            (
                NoteKind::LargeSolution,
                format!("{} …", super::LARGE_SOLUTION_NOTE),
            ),
            (
                NoteKind::SolvedLate,
                format!("{} …", super::SOLVED_LATE_NOTE),
            ),
            (
                NoteKind::ProbeNotJudged,
                format!("{} …", super::PROBE_NOT_JUDGED_NOTE),
            ),
            (
                NoteKind::ImplicitBinders,
                super::implicit_binders_note(&[&crate::ast::ImplicitBinder::in_braces("m")]),
            ),
            (
                NoteKind::VariableLikeAConstructor,
                super::like_a_constructor_note("zero", "ℕ"),
            ),
            (
                NoteKind::WaitingTerm,
                waiting_note_text(2, "`f x`", "which waits: …"),
            ),
            (NoteKind::WaitingTerm, waiting_more_text(3)),
            (NoteKind::WaitedFor, waited_for_text(2, "this hole")),
            (
                NoteKind::TacticReadByOthers,
                "`cc` stands in …, so it is part of what others read".to_string(),
            ),
            (
                NoteKind::TacticReadByOthers,
                "`reify` stands in …, so these are part of what others read".to_string(),
            ),
            (
                NoteKind::TacticChoseData,
                format!("`grind`{}", super::CHOSE_DATA_NOTE),
            ),
        ];
        for (kind, words) in &fixed {
            assert_eq!(kind.name(), note_kind(words), "{words}");
            assert_eq!(kind.is_a_warning(), super::is_a_warning(words), "{words}");
        }
        let named = NoteKind::ALL.into_iter().filter(|k| k.name().is_some());
        assert!(
            named
                .clone()
                .all(|k| fixed.iter().any(|(kind, _)| *kind == k))
        );
        assert_eq!(named.count(), 10);
        let warnings: Vec<_> = (NoteKind::ALL.into_iter())
            .filter(|k| k.is_a_warning())
            .collect();
        assert_eq!(warnings, [NoteKind::VariableLikeAConstructor]);
        // a note is its place, its kind and its words, and is spelled as the place and the words
        let at = Span { start: 3, end: 5 };
        let note = Note::new(at, NoteKind::Tactic, "words");
        assert_eq!(note.spelled(), (at, "words".to_string()));
        assert_ne!(note, Note::new(at, NoteKind::CasesNotChecked, "words"));
    }
}
