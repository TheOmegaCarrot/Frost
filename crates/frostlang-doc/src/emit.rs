//! Writing the IR as Markdown: canonically, in one spelling per construct, with headings spelled as a backend chooses (see `Headings`).

use frostlang::is_identifier_like_and_not_keyword;

use crate::expect;
use crate::ingest::{FROST_SCHEME, ILLUSTRATIVE, NAMESPACE_CLASS, SIGNATURE, TESTED, TYPE_CLASS};
use crate::ir::written_section_link;
use crate::{Alignment, Block, CallForm, Disambiguator, Document, Inline, ItemKind, LinkTarget};

impl Document {
    /// This document as Markdown.
    ///
    /// Markdown written from a document read by [`Document::read_module`] reads back through `read_module` as an equal document,
    /// and likewise for [`Document::read_page`]; writing that again gives the same text.
    /// A document built otherwise may break the format's rules, such as an entry inside an entry,
    /// and then its Markdown does not read back.
    pub fn to_markdown(&self) -> String {
        document(&self.title, &self.summary, &self.body, &CanonicalHeadings)
    }
}

/// How the heading of an entry, a type, or a section is spelled: everything else in a document has one spelling.
pub(crate) trait Headings {
    /// The heading text of the entry at `path`, documenting an item of `item_kind`.
    fn entry_heading(&self, path: &str, item_kind: ItemKind) -> String;
    /// The heading text of the type named `name`.
    fn type_heading(&self, name: &str) -> String;
    /// The heading text of a section whose title is written `title`, and whose name is `name`, if it has one.
    fn section_heading(&self, title: String, name: Option<&str>) -> String;
}

/// Headings as the source spells them, so that the Markdown reads back as the document.
pub(crate) struct CanonicalHeadings;

impl Headings for CanonicalHeadings {
    fn entry_heading(&self, path: &str, item_kind: ItemKind) -> String {
        match item_kind {
            ItemKind::Namespace => format!("{} {{.{NAMESPACE_CLASS}}}", heading_code_span(path)),
            // No mark: a Function's entry is known by its signature, a constant's by having neither signature nor mark.
            ItemKind::Function | ItemKind::Constant => heading_code_span(path),
        }
    }

    fn type_heading(&self, name: &str) -> String {
        format!("{} {{.{TYPE_CLASS}}}", heading_code_span(name))
    }

    fn section_heading(&self, title: String, _: Option<&str>) -> String {
        title
    }
}

/// `code` as a code span outside a table, as a heading holds one.
pub(crate) fn heading_code_span(code: &str) -> String {
    code_span(code, Cell::No)
}

/// `text` as a heading's text, escaped where Markdown would read it as syntax.
pub(crate) fn heading_text(text: &str) -> String {
    let text = [Inline::Text {
        text: text.to_string(),
    }];
    inlines(&text, InlineContext::LINE)
}

/// `text` as the text of a link, escaped where Markdown would read it as syntax.
pub(crate) fn link_text(text: &str) -> String {
    let text = [Inline::Text {
        text: text.to_string(),
    }];
    inlines(&text, InlineContext::LINE.in_link())
}

/// The document of this title, summary, and body, its entries' and types' headings spelled by `headings`.
pub(crate) fn document(
    title: &str,
    summary: &[Inline],
    body: &[Block],
    headings: &dyn Headings,
) -> String {
    let title = vec![Inline::Text {
        text: title.to_string(),
    }];
    let mut chunks = vec![
        format!("# {}", inlines(&title, InlineContext::LINE)),
        inlines(summary, InlineContext::LINE),
    ];
    blocks(&mut chunks, body, 1, headings);
    let mut markdown = chunks.join("\n\n");
    markdown.push('\n');
    markdown
}

/// Appends `body`'s blocks, under a heading of `level`, to `chunks`: one chunk per block or heading, to be separated by blank lines.
fn blocks(chunks: &mut Vec<String>, body: &[Block], level: usize, headings: &dyn Headings) {
    let mut previous_marker: Option<ListMarker> = None;
    for block in body {
        let mut marker_written = None;
        match block {
            Block::Section {
                title,
                name,
                content,
            } => {
                let title =
                    headings.section_heading(inlines(title, InlineContext::LINE), name.as_deref());
                chunks.push(heading(level + 1, &title));
                blocks(chunks, content, level + 1, headings);
            }
            Block::Entry {
                path,
                item_kind,
                summary,
                body,
            } => {
                let title = headings.entry_heading(path, *item_kind);
                documented_item(chunks, level + 1, &title, summary, body, headings);
            }
            Block::Type {
                name,
                summary,
                body,
            } => {
                let title = headings.type_heading(name);
                documented_item(chunks, level + 1, &title, summary, body, headings);
            }
            Block::List { ordered, items } => {
                let marker = ListMarker::after(*ordered, previous_marker);
                chunks.push(list(marker, items));
                marker_written = Some(marker);
            }
            Block::Paragraph { text } => chunks.push(inlines(text, InlineContext::LINE)),
            Block::Example { code, expect } => chunks.push(match expect {
                Some(expectation) => fence(
                    TESTED,
                    &format!("{code}\n{} {}", expect::PREFIX, expect::source(expectation)),
                ),
                None => fence(ILLUSTRATIVE, code),
            }),
            Block::Code { language, code } => {
                chunks.push(fence(language.as_deref().unwrap_or(""), code));
            }
            Block::Signature { path, forms } => {
                chunks.push(fence(SIGNATURE, &signature_lines(path, forms)));
            }
            Block::Table {
                alignments,
                header,
                rows,
            } => chunks.push(table(alignments, header, rows)),
        }
        previous_marker = marker_written;
    }
}

/// Appends an entry's or a type's heading at `level`, titled `title`, its summary, and its body.
fn documented_item(
    chunks: &mut Vec<String>,
    level: usize,
    title: &str,
    summary: &[Inline],
    body: &[Block],
    headings: &dyn Headings,
) {
    chunks.push(heading(level, title));
    chunks.push(inlines(summary, InlineContext::LINE));
    blocks(chunks, body, level, headings);
}

/// The lines of a signature calling `path` in each of `forms`.
pub(crate) fn signature_lines(path: &str, forms: &[CallForm]) -> String {
    forms
        .iter()
        .map(|form| form.written(path))
        .collect::<Vec<_>>()
        .join("\n")
}

fn heading(level: usize, title: &str) -> String {
    format!("{} {title}", "#".repeat(level))
}

fn fence(info: &str, code: &str) -> String {
    let longest_run = code
        .lines()
        .map(|line| line.trim_start().chars().take_while(|&c| c == '`').count())
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(longest_run.max(2) + 1);
    format!("{fence}{info}\n{code}\n{fence}")
}

/// How a list's items are marked.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ListMarker {
    /// `-`, for a bullet list.
    Dash,
    /// `*`, for a bullet list following another.
    Star,
    /// `1.`, for a numbered list.
    Period,
    /// `1)`, for a numbered list following another.
    Paren,
}

impl ListMarker {
    /// The marker for a list, ordered or not, following a list marked `previous`, if any.
    /// Adjacent lists of one kind read back as one list unless their markers differ,
    /// so each list in a run of them alternates marker with the one before.
    fn after(ordered: bool, previous: Option<Self>) -> Self {
        match (ordered, previous) {
            (false, Some(Self::Dash)) => Self::Star,
            (false, _) => Self::Dash,
            (true, Some(Self::Period)) => Self::Paren,
            (true, _) => Self::Period,
        }
    }

    /// The marker of the item at `index`.
    fn of_item(self, index: usize) -> String {
        match self {
            Self::Dash => "-".to_string(),
            Self::Star => "*".to_string(),
            Self::Period => format!("{}.", index + 1),
            Self::Paren => format!("{})", index + 1),
        }
    }
}

fn list(marker: ListMarker, items: &[Vec<Block>]) -> String {
    items
        .iter()
        .enumerate()
        .map(|(index, item)| list_item(&marker.of_item(index), item))
        .collect::<Vec<_>>()
        .join("\n")
}

/// One list item, marked `marker`, its blocks after the first indented under it.
fn list_item(marker: &str, item: &[Block]) -> String {
    let mut chunks = Vec::new();
    // A list item holds no heading, so neither the heading level nor the heading spelling given is ever used.
    blocks(&mut chunks, item, 0, &CanonicalHeadings);
    let content = chunks.join("\n\n");
    if content.is_empty() {
        return marker.to_string();
    }
    let indent = " ".repeat(marker.len() + 1);
    let content = content
        .lines()
        .enumerate()
        .map(|(number, line)| {
            if number == 0 || line.is_empty() {
                line.to_string()
            } else {
                format!("{indent}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!("{marker} {content}")
}

fn table(alignments: &[Alignment], header: &[Vec<Inline>], rows: &[Vec<Vec<Inline>>]) -> String {
    let row = |cells: &[Vec<Inline>]| {
        let cells: Vec<String> = cells
            .iter()
            .map(|cell| inlines(cell, InlineContext::CELL))
            .collect();
        format!("| {} |", cells.join(" | "))
    };
    let delimiters: Vec<&str> = alignments
        .iter()
        .map(|alignment| match alignment {
            Alignment::None => "---",
            Alignment::Left => ":--",
            Alignment::Center => ":-:",
            Alignment::Right => "--:",
        })
        .collect();
    let mut lines = vec![row(header), format!("| {} |", delimiters.join(" | "))];
    lines.extend(rows.iter().map(|cells| row(cells)));
    lines.join("\n")
}

/// Whether inline content is in a table cell, where `|` must be escaped even in code and link destinations.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cell {
    No,
    Yes,
}

/// Where a sequence of inline content sits, which decides how it is written.
#[derive(Clone, Copy)]
struct InlineContext {
    cell: Cell,
    /// The character just before the content, as Markdown's emphasis rules see it: whitespace at the start of a line.
    before: char,
    /// The character just after the content, likewise.
    after: char,
    /// Whether the content begins a line, where a list marker, say, would be syntax.
    starts_line: bool,
    /// Whether whitespace at the content's edges would not read back as itself:
    /// a line strips it, and emphasis cannot open or close beside it.
    guards_edges: bool,
}

impl InlineContext {
    /// A paragraph, heading, or other line of its own.
    const LINE: Self = Self {
        cell: Cell::No,
        before: ' ',
        after: ' ',
        starts_line: true,
        guards_edges: true,
    };
    /// A table cell, whose surrounding whitespace is stripped like a line's.
    const CELL: Self = Self {
        cell: Cell::Yes,
        ..Self::LINE
    };

    /// The context inside emphasis delimited by `delimiter`, within this one.
    fn in_emphasis(self, delimiter: char) -> Self {
        Self {
            before: delimiter,
            after: delimiter,
            starts_line: false,
            guards_edges: true,
            ..self
        }
    }

    /// The context inside a link's brackets, within this one.
    fn in_link(self) -> Self {
        Self {
            before: '[',
            after: ']',
            starts_line: false,
            guards_edges: false,
            ..self
        }
    }
}

/// One inline element, written, with what its neighbours need to know of it.
enum Piece<'a> {
    /// Text, kept unwritten until its edges are known.
    Text(&'a str),
    /// Emphasis or strong emphasis: `content` between runs of `count` `delimiter`s.
    Delimited {
        delimiter: char,
        count: usize,
        content: String,
    },
    /// Anything else, written.
    Written(String),
}

fn inlines(content: &[Inline], context: InlineContext) -> String {
    let delimiters = choose_delimiters(content, context);
    let pieces: Vec<Piece> = content
        .iter()
        .zip(&delimiters)
        .enumerate()
        .map(|(index, (inline, delimiter))| {
            let delimited = |text: &[Inline], count| {
                let delimiter = delimiter.expect("emphasis is given a delimiter");
                Piece::Delimited {
                    delimiter,
                    count,
                    content: inlines(text, context.in_emphasis(delimiter)),
                }
            };
            match inline {
                Inline::Text { text } => Piece::Text(text),
                Inline::Code { code } => Piece::Written(code_span(code, context.cell)),
                Inline::Emphasis { text } => delimited(text, 1),
                Inline::Strong { text } => delimited(text, 2),
                Inline::Link { target, text } => {
                    Piece::Written(link(target, text, content.get(index + 1), context))
                }
            }
        })
        .collect();
    write_pieces(&pieces, context)
}

/// The delimiter character for each emphasis in `content`, `None` for anything else.
///
/// Emphasis is written with `*`, unless that would touch a `*` delimiting emphasis around or next to it:
/// strong emphasis around emphasis is written `**_a_**`, and adjacent emphasis `*a*_b_`,
/// since touching delimiters of one character would merge into one run and read back as something else.
/// Alternating with the emphasis before takes precedence over avoiding the enclosing delimiter:
/// strong emphasis around `_a_` then `*b*` is written `**_a_*b***`, which reads back as intended,
/// while `**_a__b_**` would not, since `__` between two letters can neither open nor close.
fn choose_delimiters(content: &[Inline], context: InlineContext) -> Vec<Option<char>> {
    let mut delimiters: Vec<Option<char>> = Vec::with_capacity(content.len());
    for (index, inline) in content.iter().enumerate() {
        if !matches!(inline, Inline::Emphasis { .. } | Inline::Strong { .. }) {
            delimiters.push(None);
            continue;
        }
        let delimiter = match delimiters.last().copied().flatten() {
            Some('*') => '_',
            Some(_) => '*',
            None => {
                let at_start = index == 0;
                let at_end = index + 1 == content.len();
                if (at_start && context.before == '*') || (at_end && context.after == '*') {
                    '_'
                } else {
                    '*'
                }
            }
        };
        delimiters.push(Some(delimiter));
    }
    delimiters
}

/// Joins `pieces`, escaping text, and writing a character beside a delimiter run as a character reference
/// wherever Markdown would otherwise not read the run as opening or closing emphasis.
fn write_pieces(pieces: &[Piece], context: InlineContext) -> String {
    let (reference_first, reference_last) = references_beside_delimiters(pieces, context);
    let last = pieces.len().saturating_sub(1);
    pieces
        .iter()
        .enumerate()
        .map(|(index, piece)| match piece {
            Piece::Text(text) => escape(
                text,
                Edges {
                    starts_line: context.starts_line && index == 0,
                    guard_first: context.guards_edges && index == 0,
                    guard_last: context.guards_edges && index == last,
                    reference_first: reference_first[index],
                    reference_last: reference_last[index],
                },
            ),
            Piece::Delimited {
                delimiter,
                count,
                content,
            } => {
                let delimiters = delimiter.to_string().repeat(*count);
                format!("{delimiters}{content}{delimiters}")
            }
            Piece::Written(written) => written.clone(),
        })
        .collect()
}

/// For each piece: whether its first, and whether its last, character must be written as a character reference,
/// so that the delimiter run beside it opens or closes emphasis. Only a text piece is ever marked.
fn references_beside_delimiters(
    pieces: &[Piece],
    context: InlineContext,
) -> (Vec<bool>, Vec<bool>) {
    let mut reference_first = vec![false; pieces.len()];
    let mut reference_last = vec![false; pieces.len()];
    for (index, piece) in pieces.iter().enumerate() {
        let Piece::Delimited {
            delimiter, content, ..
        } = piece
        else {
            continue;
        };
        let previous = index.checked_sub(1).map(|previous| &pieces[previous]);
        let next = pieces.get(index + 1);
        let before = previous.map_or(context.before, last_char);
        let after = next.map_or(context.after, first_char);
        let content_first = content.chars().next().unwrap_or(' ');
        let content_last = content.chars().next_back().unwrap_or(' ');
        if !can_open(*delimiter, before, content_first) && matches!(previous, Some(Piece::Text(_)))
        {
            reference_last[index - 1] = true;
        }
        if !can_close(*delimiter, content_last, after) && matches!(next, Some(Piece::Text(_))) {
            reference_first[index + 1] = true;
        }
    }
    (reference_first, reference_last)
}

/// The first character `piece` is written with, as emphasis rules see it.
fn first_char(piece: &Piece) -> char {
    match piece {
        // Escaped or referenced, a text's first character is written as punctuation (`\` or `&`) or as itself.
        Piece::Text(text) => text.chars().next().unwrap_or(' '),
        Piece::Delimited { delimiter, .. } => *delimiter,
        Piece::Written(written) => written.chars().next().unwrap_or(' '),
    }
}

/// The last character `piece` is written with, as emphasis rules see it.
fn last_char(piece: &Piece) -> char {
    match piece {
        Piece::Text(text) => text.chars().next_back().unwrap_or(' '),
        Piece::Delimited { delimiter, .. } => *delimiter,
        Piece::Written(written) => written.chars().next_back().unwrap_or(' '),
    }
}

/// Whether Markdown counts `c` as punctuation in its emphasis rules.
fn is_punctuation(c: char) -> bool {
    c.is_ascii_punctuation() || (!c.is_alphanumeric() && !c.is_whitespace())
}

fn is_left_flanking(before: char, after: char) -> bool {
    !after.is_whitespace()
        && (!is_punctuation(after) || before.is_whitespace() || is_punctuation(before))
}

fn is_right_flanking(before: char, after: char) -> bool {
    !before.is_whitespace()
        && (!is_punctuation(before) || after.is_whitespace() || is_punctuation(after))
}

/// Whether a run of `delimiter` between `before` and `after` can open emphasis.
fn can_open(delimiter: char, before: char, after: char) -> bool {
    let left = is_left_flanking(before, after);
    if delimiter == '*' {
        left
    } else {
        left && (!is_right_flanking(before, after) || is_punctuation(before))
    }
}

/// Whether a run of `delimiter` between `before` and `after` can close emphasis.
fn can_close(delimiter: char, before: char, after: char) -> bool {
    let right = is_right_flanking(before, after);
    if delimiter == '*' {
        right
    } else {
        right && (!is_left_flanking(before, after) || is_punctuation(after))
    }
}

/// A link, followed in its content by `next`.
fn link(
    target: &LinkTarget,
    text: &[Inline],
    next: Option<&Inline>,
    context: InlineContext,
) -> String {
    let link_text = inlines(text, context.in_link());
    match target {
        LinkTarget::Frost {
            path,
            disambiguator,
        } => {
            let written = Disambiguator::written(*disambiguator, path);
            // The shortcut reads back as itself only for a path its label carries intact (an entry's path does),
            // and only when what follows cannot extend it:
            // `(` would make a destination, `[` a reference, `:` a definition, and a link another reference.
            // Its label is the path as written, though it shows the bare path.
            let path_fits = path.split('.').all(is_identifier_like_and_not_keyword);
            let next_is_safe = match next {
                Some(Inline::Text { text }) => !text.starts_with(['(', '[', ':']),
                Some(Inline::Link { .. }) => false,
                _ => true,
            };
            match text {
                [Inline::Code { code }] if code == path && path_fits && next_is_safe => {
                    format!("[{}]", code_span(&written, context.cell))
                }
                _ => format!(
                    "[{link_text}]({})",
                    destination(&format!("{FROST_SCHEME}{written}"), context.cell)
                ),
            }
        }
        // Always inline: no shortcut names a section.
        LinkTarget::Section { path, section } => format!(
            "[{link_text}]({})",
            destination(
                &format!("{FROST_SCHEME}{}", written_section_link(path, section)),
                context.cell
            )
        ),
        LinkTarget::Url { url } => {
            format!("[{link_text}]({})", destination(url, context.cell))
        }
    }
}

/// A link destination, escaped, and in angle brackets where it holds whitespace or is empty.
/// A control character, which no destination may hold as itself, is written as a character reference.
fn destination(url: &str, cell: Cell) -> String {
    let mut escaped = String::with_capacity(url.len());
    for c in url.chars() {
        if c.is_control() {
            escaped.push_str(&format!("&#{};", u32::from(c)));
            continue;
        }
        if "\\&<>()".contains(c) || (c == '|' && cell == Cell::Yes) {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    if url.is_empty() || url.contains(char::is_whitespace) {
        format!("<{escaped}>")
    } else {
        escaped
    }
}

fn code_span(code: &str, cell: Cell) -> String {
    let longest_run = code.split(|c| c != '`').map(str::len).max().unwrap_or(0);
    let ticks = "`".repeat(longest_run + 1);
    let needs_padding = code.starts_with('`')
        || code.ends_with('`')
        || (code.starts_with(' ') && code.ends_with(' ') && code.trim() != "");
    let padding = if needs_padding { " " } else { "" };
    let code = match cell {
        Cell::Yes => code.replace('|', "\\|"),
        Cell::No => code.to_string(),
    };
    format!("{ticks}{padding}{code}{padding}{ticks}")
}

/// Where a text sits, which decides what in it is written specially.
#[derive(Clone, Copy)]
struct Edges {
    /// It begins a line, where a list marker, say, would be syntax.
    starts_line: bool,
    /// Whitespace as its first character would not read back as itself (see [`InlineContext::guards_edges`]).
    guard_first: bool,
    /// Whitespace as its last character would not read back as itself.
    guard_last: bool,
    /// Its first character is written as a character reference, for a delimiter run before it.
    reference_first: bool,
    /// Its last character is written as a character reference, for a delimiter run after it.
    reference_last: bool,
}

/// `text` with every character Markdown could read as syntax escaped,
/// and every character it would alter or strip written as a character reference.
fn escape(text: &str, edges: Edges) -> String {
    const ALWAYS_ESCAPED: &str = "\\`*_{}[]<>!|~&#";
    let mut escaped = String::with_capacity(text.len());
    let leading_digits = text.chars().take_while(char::is_ascii_digit).count();
    let last = text.chars().count().saturating_sub(1);
    for (index, c) in text.chars().enumerate() {
        let is_first = index == 0;
        let is_last = index == last;
        let as_reference = matches!(c, '\n' | '\r' | '\t')
            || (c.is_whitespace()
                && ((is_first && edges.guard_first) || (is_last && edges.guard_last)))
            || (is_first && edges.reference_first)
            || (is_last && edges.reference_last);
        if as_reference {
            escaped.push_str(&format!("&#{};", u32::from(c)));
            continue;
        }
        // A line beginning `:` is a definition in Markdown with definition lists, as mdbook reads it.
        let starts_block = edges.starts_line
            && ((is_first && "-+=:".contains(c))
                || (index == leading_digits && leading_digits > 0 && ".)".contains(c)));
        if ALWAYS_ESCAPED.contains(c) || starts_block {
            escaped.push('\\');
        }
        escaped.push(c);
    }
    escaped
}
