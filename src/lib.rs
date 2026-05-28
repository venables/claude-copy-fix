//! Un-wrap and clean up prose copied out of the Claude Code terminal UI.
//!
//! The terminal word-wraps each logical paragraph to the window width, pads
//! every visual row with trailing spaces, and draws blockquotes with a `▎`
//! bar. Copying that out leaves a logical paragraph split across several
//! physical lines, with runs of stray spaces where padding got merged and
//! scattered `▎` characters. [`fix`] reverses that back into clean markdown.

pub mod block;
pub mod classify;
pub mod clipboard;
pub mod fix;

pub use fix::{fix, Options};
