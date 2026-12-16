//! Formats for JSON serialization.
#![expect(clippy::inline_always, reason = "perf")]

/// Controls how JSON output is formatted.
pub trait JsonFormat: Sized {
    const COMPACT: bool = true;

    fn inc(&mut self);

    fn dec(&mut self);

    /// number of spaces to indent w/ at the current depth
    fn pad(&self) -> usize;
}

/// Compact format for JSON.
#[derive(Debug, Clone, Copy)]
pub struct JsonFormatCompact;

impl JsonFormat for JsonFormatCompact {
    const COMPACT: bool = true;

    #[inline(always)]
    fn inc(&mut self) {}

    #[inline(always)]
    fn dec(&mut self) {}

    #[inline(always)]
    fn pad(&self) -> usize {
        0
    }
}

pub struct JsonFormatPretty<const INDENT: usize = 2> {
    depth: u32,
}

impl<const INDENT: usize> JsonFormatPretty<INDENT> {
    #[inline]
    #[must_use]
    pub fn new() -> Self {
        Self { depth: 0 }
    }
}

impl<const INDENT: usize> Default for JsonFormatPretty<INDENT> {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl<const INDENT: usize> JsonFormat for JsonFormatPretty<INDENT> {
    const COMPACT: bool = false;

    #[inline(always)]
    fn inc(&mut self) {
        self.depth += 1;
    }

    #[inline(always)]
    fn dec(&mut self) {
        self.depth -= 1;
    }

    #[inline(always)]
    fn pad(&self) -> usize {
        self.depth as usize * INDENT
    }
}
