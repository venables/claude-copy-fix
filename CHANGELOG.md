# Changelog

All notable changes to this project are documented here.

## [0.1.0] - 2026-05-27

- Initial release.
- Un-wrap text copied out of the Claude Code terminal: rejoin wrapped lines,
  strip trailing padding, collapse merged-padding space runs, and rebuild
  `▎`-bar blockquotes as `>`.
- Preserves blank-line block separation, list markers, ATX headings, tables,
  and thematic breaks; leaves fenced code blocks verbatim.
- Auto-detects mode: clipboard in place when run bare, stdin/stdout when piped.
- Flags: `-c/--clipboard`, `-p/--pipe`, `--no-collapse`, `-V/--version`, `-h/--help`.
