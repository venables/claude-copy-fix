# ccfix

Un-wrap and clean up text copied out of the **Claude Code** terminal UI.

The terminal word-wraps each logical paragraph to your window width, pads every
visual row with trailing spaces, and draws blockquotes with a `▎` bar. When you
copy that out you get a paragraph chopped across several lines, stray runs of
spaces where the padding got merged, and scattered `▎` characters. `ccfix`
reverses all of that back into clean markdown.

## Example

Copied (messy):

```
- [MEDIUM] api/pagination.ts:142 — the cursor advances before the page is
   written, so a write failure drops a page of results silently and the next
  poll resumes past the gap.                          Fix: advance the cursor
  only after the page is durably persisted.

  ▎ Severity note: low frequency, but the data loss is silent and
  ▎ unrecoverable, which is why this lands at medium rather than low.
```

After `ccfix`:

```
- [MEDIUM] api/pagination.ts:142 — the cursor advances before the page is written, so a write failure drops a page of results silently and the next poll resumes past the gap. Fix: advance the cursor only after the page is durably persisted.

> Severity note: low frequency, but the data loss is silent and unrecoverable, which is why this lands at medium rather than low.
```

## Install

```sh
brew install venables/tap/ccfix
```

Or from source:

```sh
cargo install --path .
```

## Usage

```sh
ccfix                         # nothing piped: fix the clipboard in place
pbpaste | ccfix | pbcopy      # piped: read stdin, write stdout
ccfix < messy.txt > clean.md  # files
```

`ccfix` picks its mode automatically: with nothing piped in it reads and rewrites
the clipboard, so a bare `ccfix` fixes whatever you just copied. When you pipe or
redirect input it switches to stdin/stdout instead — no alias needed.

### Options

| Flag                | Effect                                                          |
| ------------------- | --------------------------------------------------------------- |
| `-c`, `--clipboard` | Force clipboard mode even when stdin is piped.                  |
| `-p`, `--pipe`      | Force stdin/stdout even when run interactively.                 |
| `--no-collapse`     | Keep internal runs of spaces instead of collapsing them to one. |
| `-h`, `--help`      | Show help.                                                      |

## What it does

- Strips the trailing padding the terminal adds to every row.
- Rejoins wrapped lines back into one logical line per block.
- Collapses merged-padding space runs down to single spaces (off with `--no-collapse`).
- Rebuilds `▎`-bar blockquotes as `> ...`.
- Preserves structure: blank lines between blocks, list markers (`-`, `*`, `+`,
  `1.`), ATX headings, tables, and thematic breaks.
- Leaves fenced code blocks (` ``` `) verbatim — it never tries to rejoin
  code, since the original line breaks are unrecoverable.

## Limitations

These come from the terminal throwing information away before you ever copy:

- **Code blocks without fences.** Claude Code renders code in a colored box
  _without_ backticks, so a pasted code block usually has no ` ``` ` markers for
  `ccfix` to detect. Wrapped code lines in that case cannot be reliably rejoined.
- **Tables.** A table wide enough to wrap is mangled past recovery; rows are
  passed through untouched.
- **Deep list nesting.** Nesting indentation is normalized to the top level.

## Adding test cases

Every edge case lives as a folder under `tests/cases/`:

```
tests/cases/<name>/
  input.txt      # messy, exactly as copied from the terminal
  expected.txt   # what ccfix should produce
```

The fixtures are `.txt` on purpose — a markdown formatter would strip the very
padding and wrapping we are testing against. Drop in a new folder and run:

```sh
cargo test
```

No code change is needed; `tests/golden.rs` discovers every case automatically.
