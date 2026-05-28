//! Classify a single physical line by its leading structural marker.
//!
//! Classification only looks at how a line *starts*, which is enough to decide
//! whether it opens a new block or continues (and should be joined onto) the
//! current one.

/// Box-drawing / block characters Claude Code uses to draw a blockquote bar.
///
/// These show up both at the start of a quoted row and, thanks to padding
/// getting merged on copy, sometimes in the middle of one. `>` is handled
/// separately because it is legitimate mid-line text in ordinary prose.
pub const BOX_BARS: &[char] = &[
    '\u{258E}', // ▎ left one quarter block (what Claude Code uses)
    '\u{258F}', // ▏ left one eighth block
    '\u{258C}', // ▌ left half block
    '\u{2590}', // ▐ right half block
    '\u{2502}', // │ box drawings light vertical
    '\u{2503}', // ┃ box drawings heavy vertical
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineKind {
    /// Empty or whitespace-only: a paragraph separator.
    Blank,
    /// A ``` or ~~~ code fence delimiter.
    Fence,
    /// An ATX heading (`#`..`######` followed by a space).
    Heading,
    /// An unordered list item (`-`, `*`, `+` followed by whitespace).
    Bullet,
    /// An ordered list item (`1.`, `2)` ... followed by whitespace).
    Ordered,
    /// A blockquote row (leading `>` or a box-drawing bar).
    Quote,
    /// A table row (leading `|`).
    Table,
    /// A thematic break (`---`, `***`, `___`).
    Rule,
    /// Anything else: ordinary prose / a wrapped continuation line.
    Text,
}

/// Determine the [`LineKind`] of `line` from its leading content.
pub fn classify(line: &str) -> LineKind {
    let trimmed = line.trim_start();
    let Some(first) = trimmed.chars().next() else {
        return LineKind::Blank;
    };

    if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
        return LineKind::Fence;
    }
    if first == '>' || BOX_BARS.contains(&first) {
        return LineKind::Quote;
    }
    if is_heading(trimmed) {
        return LineKind::Heading;
    }
    if is_rule(trimmed) {
        return LineKind::Rule;
    }
    if first == '|' {
        return LineKind::Table;
    }
    if is_bullet(trimmed) {
        return LineKind::Bullet;
    }
    if is_ordered(trimmed) {
        return LineKind::Ordered;
    }
    LineKind::Text
}

fn is_heading(s: &str) -> bool {
    let hashes = s.chars().take_while(|&c| c == '#').count();
    (1..=6).contains(&hashes) && s[hashes..].starts_with(' ')
}

/// A thematic break: three or more of the same `-`, `*`, or `_`, plus optional
/// spaces, and nothing else.
fn is_rule(s: &str) -> bool {
    let marks: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    if marks.len() < 3 {
        return false;
    }
    let first = marks[0];
    matches!(first, '-' | '*' | '_') && marks.iter().all(|&c| c == first)
}

fn is_bullet(s: &str) -> bool {
    let mut chars = s.chars();
    let marker = matches!(chars.next(), Some('-') | Some('*') | Some('+'));
    marker && matches!(chars.next(), Some(c) if c.is_whitespace())
}

fn is_ordered(s: &str) -> bool {
    let digits = s.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 {
        return false;
    }
    let mut rest = s[digits..].chars();
    let sep = matches!(rest.next(), Some('.') | Some(')'));
    sep && matches!(rest.next(), Some(c) if c.is_whitespace())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blank_lines() {
        assert_eq!(classify(""), LineKind::Blank);
        assert_eq!(classify("   "), LineKind::Blank);
        assert_eq!(classify("\t"), LineKind::Blank);
    }

    #[test]
    fn fences() {
        assert_eq!(classify("```"), LineKind::Fence);
        assert_eq!(classify("```rust"), LineKind::Fence);
        assert_eq!(classify("~~~"), LineKind::Fence);
    }

    #[test]
    fn headings() {
        assert_eq!(classify("# Title"), LineKind::Heading);
        assert_eq!(classify("###### Deep"), LineKind::Heading);
        // No space, or too many hashes: not a heading.
        assert_eq!(classify("#nospace"), LineKind::Text);
        assert_eq!(classify("####### too many"), LineKind::Text);
    }

    #[test]
    fn quotes() {
        assert_eq!(classify("> quoted"), LineKind::Quote);
        assert_eq!(classify("\u{258E} bar quoted"), LineKind::Quote);
        assert_eq!(classify("  \u{258E} indented bar"), LineKind::Quote);
    }

    #[test]
    fn bullets_and_ordered() {
        assert_eq!(classify("- item"), LineKind::Bullet);
        assert_eq!(classify("* item"), LineKind::Bullet);
        assert_eq!(classify("+ item"), LineKind::Bullet);
        assert_eq!(classify("1. item"), LineKind::Ordered);
        assert_eq!(classify("42) item"), LineKind::Ordered);
        // A bare dash run is a rule, not a bullet.
        assert_eq!(classify("---"), LineKind::Rule);
        // Em dash prose is not a bullet.
        assert_eq!(classify("\u{2014} not a bullet"), LineKind::Text);
    }

    #[test]
    fn rules() {
        assert_eq!(classify("---"), LineKind::Rule);
        assert_eq!(classify("***"), LineKind::Rule);
        assert_eq!(classify("___"), LineKind::Rule);
        assert_eq!(classify("- - -"), LineKind::Rule);
        assert_eq!(classify("--"), LineKind::Text); // too short
    }

    #[test]
    fn tables_and_text() {
        assert_eq!(classify("| a | b |"), LineKind::Table);
        assert_eq!(classify("just some prose"), LineKind::Text);
        assert_eq!(classify("(parenthetical continuation)"), LineKind::Text);
    }
}
