//! python-repr helpers
//!
//! Inspired by ruff's `ruff_python_literal` crate implementation
//!
//! REF: <https://github.com/astral-sh/ruff/blob/main/crates/ruff_python_literal/src/escape.rs>

use std::fmt::Write;

/// quote character used to wrap a repr
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Quote {
    #[default]
    Double,
    Single,
}

impl Quote {
    #[inline]
    #[must_use]
    pub const fn as_char(self) -> char {
        match self {
            Self::Single => '\'',
            Self::Double => '"',
        }
    }
}

/// Quoted python-str-literal repr of a `&str`
///
/// What it do?
/// - always escapes `\`
/// - always escapes the chosen quote char
/// - always escapes `\n`, `\r`, `\t`, and other ASCII control chars
/// - if `ascii` is set, non-ascii chars are escaped (`\xHH`/`\uHHHH`/`\UHHHHHHHH`)
/// - if `prefer_raw` is set, writes a raw str (`r'...'`) when that round-trips
///   (no quote char, no control chars, not ending in an odd number of `\`)
///
/// ```
/// use ryo3_core::repr::{PyStrRepr, Quote};
///
/// assert_eq!(PyStrRepr::new("it's").to_string(), r#""it's""#);
/// assert_eq!(PyStrRepr::new("it's").quote(Quote::Single).to_string(), r"'it\'s'");
/// assert_eq!(PyStrRepr::new("café").ascii(true).to_string(), r#""caf\xe9""#);
/// assert_eq!(PyStrRepr::new("a\u{a0}b\u{85}").to_string(), r#""a\xa0b\x85""#);
/// assert_eq!(PyStrRepr::new(r"\d+").prefer_raw(true).to_string(), r#"r"\d+""#);
/// assert_eq!(PyStrRepr::new("a\nb").prefer_raw(true).to_string(), r#""a\nb""#);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct PyStrRepr<'a> {
    s: &'a str,
    quote: Quote,
    ascii: bool,
    prefer_raw: bool,
}

impl<'a> PyStrRepr<'a> {
    #[inline]
    #[must_use]
    pub const fn new(s: &'a str) -> Self {
        Self {
            s,
            quote: Quote::Double,
            ascii: false,
            prefer_raw: false,
        }
    }

    /// Set the wrapping quote (default: [`Quote::Double`])
    #[inline]
    #[must_use]
    pub const fn quote(mut self, quote: Quote) -> Self {
        self.quote = quote;
        self
    }

    #[inline]
    #[must_use]
    pub const fn double_quote(mut self) -> Self {
        self.quote = Quote::Double;
        self
    }

    #[inline]
    #[must_use]
    pub const fn single_quote(mut self) -> Self {
        self.quote = Quote::Single;
        self
    }

    /// escape all non-ASCII chars as `\xHH`/`\uHHHH`/`\UHHHHHHHH` (default: `false`)
    #[inline]
    #[must_use]
    pub const fn ascii(mut self, ascii: bool) -> Self {
        self.ascii = ascii;
        self
    }

    /// write `r'...'` if raw string is round-trip-able
    ///
    /// REF: <https://docs.python.org/3/reference/lexical_analysis.html#string-and-bytes-literals>
    #[inline]
    #[must_use]
    pub const fn prefer_raw(mut self, prefer_raw: bool) -> Self {
        self.prefer_raw = prefer_raw;
        self
    }

    /// Is raw-str round-trip-able?
    ///
    /// The cpython docs lay out the rules pretty clearly (imo) for what
    /// a round-trippable raw string is:
    ///
    /// - no escapes ~ `\n`/`\t`/etc are NOT processed in a raw str, so any
    ///   control char (incl `\n`, `\t`, DEL) can't be written raw
    /// - no quote char ~ `\'` keeps the backslash (`r'\''` is `\'` not `'`),
    ///   so the chosen quote char can't appear at all
    /// - no odd number of trailing `\` ~ the last one would escape the
    ///   closing quote (`r'\'` is invalid, `r'\\'` is fine)
    /// - if `ascii` is set, no non-ascii chars (a raw str can't `\xHH` them)
    ///
    /// REF: <https://docs.python.org/3/reference/lexical_analysis.html#string-and-bytes-literals>
    #[inline]
    fn raw_ok(&self) -> bool {
        let q = self.quote.as_char();
        let trailing = self.s.len() - self.s.trim_end_matches('\\').len();
        trailing.is_multiple_of(2)
            && self.s.chars().all(|c| match c {
                ' '..='~' => c != q,
                c if c.is_ascii() => false,
                _ => !self.ascii,
            })
    }

    #[inline]
    fn needs_escape(&self, c: char) -> bool {
        match c {
            '\\' => true,
            ' '..='~' => c == self.quote.as_char(),
            c if c.is_ascii() => true, // control chars + DEL
            c if c.is_control() || c.is_whitespace() => true,
            _ => self.ascii,
        }
    }
}

impl std::fmt::Display for PyStrRepr<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let q = self.quote.as_char();
        if self.prefer_raw && self.raw_ok() {
            f.write_char('r')?;
            f.write_char(q)?;
            f.write_str(self.s)?;
            return f.write_char(q);
        }
        f.write_char(q)?;
        // write runs of chars that need no escaping in one go
        let mut run_start = 0;
        for (i, c) in self.s.char_indices() {
            if !self.needs_escape(c) {
                continue;
            }
            f.write_str(&self.s[run_start..i])?;
            run_start = i + c.len_utf8();
            match c {
                '\\' => f.write_str("\\\\")?,
                '\n' => f.write_str("\\n")?,
                '\r' => f.write_str("\\r")?,
                '\t' => f.write_str("\\t")?,
                c if c == q => {
                    f.write_char('\\')?;
                    f.write_char(c)?;
                }
                c => match c as u32 {
                    n @ 0..=0xff => write!(f, "\\x{n:02x}")?,
                    n @ 0x100..=0xffff => write!(f, "\\u{n:04x}")?,
                    n => write!(f, "\\U{n:08x}")?,
                },
            }
        }
        f.write_str(&self.s[run_start..])?;
        f.write_char(q)
    }
}

/// Python `b"..."` repr of a byte slice (copy-pasta from `ryo3-bytes`)
///
/// `ryo3-bytes` doesn't depend on `ryo3-core` (this crate) thus the copy-pasta
///
/// ```
/// use ryo3_core::repr::PyBytesRepr;
///
/// assert_eq!(PyBytesRepr::new(b"a\"b").to_string(), r#"b"a\"b""#);
/// assert_eq!(PyBytesRepr::new(b"\x001").to_string(), r#"b"\x001""#);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct PyBytesRepr<'a>(&'a [u8]);

impl<'a> PyBytesRepr<'a> {
    #[inline]
    #[must_use]
    pub const fn new(b: &'a [u8]) -> Self {
        Self(b)
    }
}

impl std::fmt::Display for PyBytesRepr<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("b\"")?;
        for &byte in self.0 {
            match byte {
                b'\\' => f.write_str(r"\\")?,
                b'"' => f.write_str("\\\"")?,
                b'\n' => f.write_str(r"\n")?,
                b'\r' => f.write_str(r"\r")?,
                b'\t' => f.write_str(r"\t")?,
                0x20..=0x7E => f.write_char(byte as char)?,
                _ => write!(f, "\\x{byte:02x}")?,
            }
        }
        f.write_char('"')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repr(s: &str) -> String {
        PyStrRepr::new(s).to_string()
    }

    #[test]
    fn test_plain() {
        assert_eq!(repr(""), "\"\"");
        assert_eq!(repr("/usr/share/zoneinfo"), "\"/usr/share/zoneinfo\"");
    }

    #[test]
    fn test_quotes() {
        assert_eq!(repr(r#"it's "x""#), r#""it's \"x\"""#);
        let sq = PyStrRepr::new(r#"it's "x""#).quote(Quote::Single);
        assert_eq!(sq.to_string(), r#"'it\'s "x"'"#);
        let sq = PyStrRepr::new(r#"it's "x""#).single_quote();
        assert_eq!(sq.to_string(), r#"'it\'s "x"'"#);
        let dq = sq.double_quote();
        assert_eq!(dq.to_string(), r#""it's \"x\"""#);
    }

    #[test]
    fn test_bslash_and_whitespace() {
        assert_eq!(repr(r"C:\tz"), r#""C:\\tz""#);
        assert_eq!(repr("a\tb\nc\rd"), r#""a\tb\nc\rd""#);
    }

    #[test]
    fn test_ctrl_chars() {
        assert_eq!(repr("x\0y\x1b\x7f"), r#""x\x00y\x1b\x7f""#);
    }

    #[test]
    fn test_non_ascii_nonescaped() {
        assert_eq!(repr("café \u{1f600}"), "\"café \u{1f600}\"");
    }

    #[test]
    fn test_ascii_escapes() {
        let r = PyStrRepr::new("é\u{a0}\u{200b}\u{1f600}").ascii(true);
        assert_eq!(r.to_string(), r#""\xe9\xa0\u200b\U0001f600""#);
    }

    fn raw(s: &str) -> String {
        PyStrRepr::new(s)
            .single_quote()
            .prefer_raw(true)
            .to_string()
    }

    #[test]
    fn test_prefer_raw() {
        assert_eq!(raw(""), "r''");
        assert_eq!(raw(r"\d+\.\w"), r"r'\d+\.\w'");
        assert_eq!(raw(r"C:\tz"), r"r'C:\tz'");
        assert_eq!(raw("café"), "r'café'");
        // even trailing `\` is fine, odd is not
        assert_eq!(raw(r"a\\"), r"r'a\\'");
        assert_eq!(raw(r"a\"), r"'a\\'");
        assert_eq!(raw(r"a\\\"), r"'a\\\\\\'");
    }

    #[test]
    fn test_bytes() {
        let r = |b: &[u8]| PyBytesRepr::new(b).to_string();
        assert_eq!(r(b""), r#"b"""#);
        assert_eq!(r(b"it's \"x\""), r#"b"it's \"x\"""#);
        assert_eq!(r(b"\\\n\r\t"), r#"b"\\\n\r\t""#);
        assert_eq!(r(b"\x001\x7f\xff"), r#"b"\x001\x7f\xff""#);
    }

    #[test]
    fn test_prefer_raw_falls_back() {
        // the chosen quote char
        assert_eq!(raw("it's"), r"'it\'s'");
        let dq = PyStrRepr::new("it's").prefer_raw(true);
        assert_eq!(dq.to_string(), r#"r"it's""#);
        // control chars
        assert_eq!(raw("a\nb"), r"'a\nb'");
        assert_eq!(raw("a\tb"), r"'a\tb'");
        assert_eq!(raw("x\x7f"), r"'x\x7f'");
        // non-ascii w/ `ascii`
        let r = PyStrRepr::new(r"caf\é").prefer_raw(true).ascii(true);
        assert_eq!(r.to_string(), r#""caf\\\xe9""#);
    }
}
