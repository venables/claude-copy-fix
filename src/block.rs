//! A logical block: one or more consecutive physical lines that belong
//! together and get joined into a single output line.

use crate::classify::BOX_BARS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// An ordinary prose paragraph.
    Text,
    /// A list item (bullet or ordered); the marker is kept in `marker`.
    List,
    /// An ATX heading; the `#` marker is kept in `marker`.
    Heading,
    /// A blockquote, rendered back out with a leading `> `.
    Quote,
}

/// An accumulating block. Continuation lines are pushed onto `parts`, which are
/// joined with a single space at [`Block::render`] time.
#[derive(Debug, Clone)]
pub struct Block {
    pub kind: BlockKind,
    /// Leading marker reproduced verbatim on the rendered line, e.g. `"- "`,
    /// `"3. "`, or `"> "`. Empty for plain text.
    marker: String,
    parts: Vec<String>,
}

impl Block {
    /// Open a text paragraph from its first line.
    pub fn text(line: &str) -> Self {
        Self {
            kind: BlockKind::Text,
            marker: String::new(),
            parts: vec![line.trim_start().to_string()],
        }
    }

    /// Open a bullet list item (`-`, `*`, `+`).
    pub fn bullet(line: &str) -> Self {
        let trimmed = line.trim_start();
        let marker = trimmed.chars().next().unwrap();
        let rest = trimmed[marker.len_utf8()..].trim_start();
        Self {
            kind: BlockKind::List,
            marker: format!("{marker} "),
            parts: vec![rest.to_string()],
        }
    }

    /// Open an ordered list item (`1.`, `2)` ...).
    pub fn ordered(line: &str) -> Self {
        let trimmed = line.trim_start();
        let digits = trimmed.chars().take_while(|c| c.is_ascii_digit()).count();
        let sep = &trimmed[digits..digits + 1]; // '.' or ')'
        let rest = trimmed[digits + 1..].trim_start();
        Self {
            kind: BlockKind::List,
            marker: format!("{}{} ", &trimmed[..digits], sep),
            parts: vec![rest.to_string()],
        }
    }

    /// Open an ATX heading (`#`..`######`). Continuation lines join, so a
    /// heading wrapped by the terminal is stitched back together.
    pub fn heading(line: &str) -> Self {
        let trimmed = line.trim_start();
        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        let rest = trimmed[hashes..].trim_start();
        Self {
            kind: BlockKind::Heading,
            marker: format!("{} ", "#".repeat(hashes)),
            parts: vec![rest.to_string()],
        }
    }

    /// Open a blockquote from its first row.
    pub fn quote(line: &str) -> Self {
        Self {
            kind: BlockKind::Quote,
            marker: "> ".to_string(),
            parts: vec![strip_quote(line)],
        }
    }

    /// Append a wrapped continuation line that carried no marker of its own.
    pub fn push_text(&mut self, line: &str) {
        self.parts.push(line.trim_start().to_string());
    }

    /// Append a further quoted row, stripping its bar / `>` marker.
    pub fn push_quote(&mut self, line: &str) {
        self.parts.push(strip_quote(line));
    }

    /// Join the accumulated parts into the final single output line.
    pub fn render(&self, collapse_spaces: bool) -> String {
        let joined = self.parts.join(" ");
        let body = if collapse_spaces {
            collapse_whitespace(&joined)
        } else {
            joined.trim().to_string()
        };
        format!("{}{}", self.marker, body)
    }
}

/// Strip leading quote markers (`>` or box bars and the spaces around them) and
/// turn any *mid-line* box bars — an artifact of merged row padding — into
/// spaces. Mid-line `>` is left alone, since it is valid prose.
fn strip_quote(line: &str) -> String {
    let body = line
        .trim_start()
        .trim_start_matches(|c: char| c == '>' || c == ' ' || BOX_BARS.contains(&c));
    body.chars()
        .map(|c| if BOX_BARS.contains(&c) { ' ' } else { c })
        .collect()
}

/// Collapse every run of whitespace down to a single space and trim the ends.
fn collapse_whitespace(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_block_joins_and_collapses() {
        let mut b = Block::text("a wrapped");
        b.push_text("   line   here");
        assert_eq!(b.render(true), "a wrapped line here");
    }

    #[test]
    fn bullet_keeps_marker() {
        let mut b = Block::bullet("- first part");
        b.push_text("  second part");
        assert_eq!(b.render(true), "- first part second part");
    }

    #[test]
    fn ordered_keeps_number() {
        let b = Block::ordered("12) do the thing");
        assert_eq!(b.render(true), "12) do the thing");
    }

    #[test]
    fn quote_strips_bars_everywhere() {
        let mut b = Block::quote("\u{258E} start of quote");
        b.push_quote("\u{258E}  and it continues");
        assert_eq!(b.render(true), "> start of quote and it continues");
    }

    #[test]
    fn quote_strips_midline_merged_bar() {
        // Padding merge can drop a bar into the middle of a row.
        let b = Block::quote("\u{258E} it \u{258E} requires a precondition");
        assert_eq!(b.render(true), "> it requires a precondition");
    }

    #[test]
    fn no_collapse_preserves_internal_runs() {
        let b = Block::text("a    b");
        assert_eq!(b.render(false), "a    b");
    }
}
