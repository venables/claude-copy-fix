//! `ccfix` — un-wrap and clean up text copied out of the Claude Code terminal.
//!
//!   ccfix                        # nothing piped: fix the clipboard in place
//!   pbpaste | ccfix | pbcopy     # piped: read stdin, write stdout
//!   ccfix < messy.txt > clean.md # files

use std::io::{IsTerminal, Read, Write};
use std::process::ExitCode;

use claude_copy_fix::{clipboard, fix, Options};

const HELP: &str = "\
ccfix — un-wrap text copied out of the Claude Code terminal UI

USAGE:
    ccfix                      with nothing piped in, fix the clipboard in place
    ccfix [OPTIONS] < in > out read stdin, write fixed text to stdout

OPTIONS:
    -c, --clipboard    force clipboard mode even when stdin is piped
    -p, --pipe         force stdin/stdout even when run interactively
        --no-collapse  keep internal runs of spaces instead of collapsing them
    -V, --version      show the version
    -h, --help         show this help
";

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let mut forced: Option<Mode> = None;
    let mut opts = Options::default();

    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-c" | "--clipboard" => forced = Some(Mode::Clipboard),
            "-p" | "--pipe" => forced = Some(Mode::Pipe),
            "--no-collapse" => opts.collapse_spaces = false,
            "-V" | "--version" => {
                println!("ccfix {VERSION}");
                return ExitCode::SUCCESS;
            }
            "-h" | "--help" => {
                print!("{HELP}");
                return ExitCode::SUCCESS;
            }
            other => {
                eprintln!("ccfix: unknown argument '{other}'\n\n{HELP}");
                return ExitCode::from(2);
            }
        }
    }

    // With no piped input there is nothing on stdin to read, so default to the
    // clipboard. This makes a bare `ccfix` fix whatever you just copied.
    let mode = resolve_mode(forced, std::io::stdin().is_terminal());

    match run(mode, &opts) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("ccfix: {err}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// Read from and write back to the clipboard.
    Clipboard,
    /// Read stdin, write stdout.
    Pipe,
}

/// Decide where input comes from and output goes, honoring an explicit flag
/// over the auto-detected default.
fn resolve_mode(forced: Option<Mode>, stdin_is_terminal: bool) -> Mode {
    forced.unwrap_or(if stdin_is_terminal {
        Mode::Clipboard
    } else {
        Mode::Pipe
    })
}

fn run(mode: Mode, opts: &Options) -> std::io::Result<()> {
    let input = match mode {
        Mode::Clipboard => clipboard::paste()?,
        Mode::Pipe => read_stdin()?,
    };

    let output = fix(&input, opts);

    match mode {
        Mode::Clipboard => {
            clipboard::copy(&output)?;
            eprintln!(
                "ccfix: cleaned {} line(s) on the clipboard",
                line_count(&output)
            );
            Ok(())
        }
        Mode::Pipe => std::io::stdout().write_all(output.as_bytes()),
    }
}

fn read_stdin() -> std::io::Result<String> {
    let mut buf = String::new();
    std::io::stdin().read_to_string(&mut buf)?;
    Ok(buf)
}

fn line_count(s: &str) -> usize {
    s.lines().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interactive_defaults_to_clipboard() {
        assert_eq!(resolve_mode(None, true), Mode::Clipboard);
    }

    #[test]
    fn piped_defaults_to_stdin_stdout() {
        assert_eq!(resolve_mode(None, false), Mode::Pipe);
    }

    #[test]
    fn explicit_flag_overrides_detection() {
        assert_eq!(resolve_mode(Some(Mode::Clipboard), false), Mode::Clipboard);
        assert_eq!(resolve_mode(Some(Mode::Pipe), true), Mode::Pipe);
    }
}
