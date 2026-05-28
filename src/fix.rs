//! The orchestration: walk the copied text line by line, group lines into
//! logical blocks, and render each block as one clean unwrapped line.

use crate::block::{Block, BlockKind};
use crate::classify::{classify, LineKind};

/// Knobs for [`fix`].
#[derive(Debug, Clone)]
pub struct Options {
    /// Collapse every run of two-or-more spaces into one. On by default,
    /// because those runs are almost always merged terminal padding. Turn off
    /// to preserve internal spacing verbatim.
    pub collapse_spaces: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            collapse_spaces: true,
        }
    }
}

/// Reverse the Claude Code terminal's word-wrapping and blockquote rendering,
/// returning clean markdown.
pub fn fix(input: &str, opts: &Options) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut current: Option<Block> = None;
    let mut in_code = false;

    for raw in input.lines() {
        // Strip the trailing padding the terminal adds to every visual row.
        let line = raw.trim_end();

        // Fenced code is reproduced verbatim: we cannot know where its real
        // line breaks were, so we never try to rejoin it.
        if in_code {
            out.push(line.to_string());
            if classify(line) == LineKind::Fence {
                in_code = false;
            }
            continue;
        }

        match classify(line) {
            LineKind::Fence => {
                flush(&mut out, &mut current, opts);
                out.push(line.to_string());
                in_code = true;
            }
            LineKind::Blank => {
                flush(&mut out, &mut current, opts);
                out.push(String::new());
            }
            LineKind::Text => match current.as_mut() {
                Some(block) if block.kind == BlockKind::Quote => block.push_quote(line),
                Some(block) => block.push_text(line),
                None => current = Some(Block::text(line)),
            },
            LineKind::Bullet => {
                flush(&mut out, &mut current, opts);
                current = Some(Block::bullet(line));
            }
            LineKind::Ordered => {
                flush(&mut out, &mut current, opts);
                current = Some(Block::ordered(line));
            }
            LineKind::Quote => match current.as_mut() {
                Some(block) if block.kind == BlockKind::Quote => block.push_quote(line),
                _ => {
                    flush(&mut out, &mut current, opts);
                    current = Some(Block::quote(line));
                }
            },
            LineKind::Heading => {
                flush(&mut out, &mut current, opts);
                current = Some(Block::heading(line));
            }
            LineKind::Table | LineKind::Rule => {
                flush(&mut out, &mut current, opts);
                out.push(line.trim_start().to_string());
            }
        }
    }
    flush(&mut out, &mut current, opts);

    assemble(out)
}

fn flush(out: &mut Vec<String>, current: &mut Option<Block>, opts: &Options) {
    if let Some(block) = current.take() {
        out.push(block.render(opts.collapse_spaces));
    }
}

/// Collapse runs of blank lines to a single one, drop leading/trailing blanks,
/// and finish with exactly one trailing newline.
fn assemble(lines: Vec<String>) -> String {
    let mut result: Vec<String> = Vec::with_capacity(lines.len());
    for line in lines {
        let is_blank = line.is_empty();
        let prev_blank = result.last().map(|l| l.is_empty()).unwrap_or(true);
        if is_blank && prev_blank {
            continue; // skip leading blanks and collapse consecutive blanks
        }
        result.push(line);
    }
    while result.last().map(|l| l.is_empty()).unwrap_or(false) {
        result.pop();
    }
    if result.is_empty() {
        return String::new();
    }
    let mut joined = result.join("\n");
    joined.push('\n');
    joined
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input: &str) -> String {
        fix(input, &Options::default())
    }

    #[test]
    fn joins_a_wrapped_paragraph() {
        let input = "This is a paragraph that the\nterminal wrapped onto three\nphysical lines.\n";
        assert_eq!(
            run(input),
            "This is a paragraph that the terminal wrapped onto three physical lines.\n"
        );
    }

    #[test]
    fn keeps_paragraphs_separated_by_blank_lines() {
        let input = "First para line one\nline two\n\nSecond para\n";
        assert_eq!(run(input), "First para line one line two\n\nSecond para\n");
    }

    #[test]
    fn collapses_merged_padding() {
        let input = "all survive.                 Fix: in delete()\n";
        assert_eq!(run(input), "all survive. Fix: in delete()\n");
    }

    #[test]
    fn unwraps_bullets_independently() {
        let input = "- first item that\n  wrapped\n- second item\n";
        assert_eq!(run(input), "- first item that wrapped\n- second item\n");
    }

    #[test]
    fn code_fence_is_verbatim() {
        let input = "```\nfn main() {}\n  indented   spaces\n```\n";
        assert_eq!(run(input), "```\nfn main() {}\n  indented   spaces\n```\n");
    }

    #[test]
    fn collapses_runs_of_blank_lines() {
        let input = "a\n\n\n\nb\n";
        assert_eq!(run(input), "a\n\nb\n");
    }

    #[test]
    fn empty_input_yields_empty() {
        assert_eq!(run(""), "");
        assert_eq!(run("\n\n  \n"), "");
    }

    #[test]
    fn heading_then_paragraph() {
        let input = "##   Spaced  Heading\n\nbody text that\nwrapped\n";
        assert_eq!(run(input), "## Spaced Heading\n\nbody text that wrapped\n");
    }
}
