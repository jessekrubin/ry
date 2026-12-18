//! JSON byte(s) writer
use super::cursor::JsonCursor;
use super::escape;
use super::float::JsonFloat;
use super::format::JsonFormat;

const RESERVE_MIN: usize = 64;
const LARGE_STRING: usize = 64 * 1024;
const MAX_ESCAPE_LEN: usize = 6;
// static checks for dep upgrades bc we need to know buf sizes dont change...
// rust version of good olde `static_assert(thing, msg)`
const _: () = assert!(size_of::<zmij::Buffer>() + 2 <= RESERVE_MIN);
const _: () = assert!(<i128 as itoap::Integer>::MAX_LEN + 2 <= RESERVE_MIN);
const _: () = assert!(<u128 as itoap::Integer>::MAX_LEN + 2 <= RESERVE_MIN);

const NEWLINE_INDENT_64: [u8; 64] = {
    let mut a = [b' '; 64];
    a[0] = b'\n';
    a
};

pub(crate) struct JsonWriter<F: JsonFormat> {
    buf: Vec<u8>,
    fmt: F,
}

macro_rules! impl_write_int {
    ($name:ident, $int_type:ty) => {
        #[inline]
        pub(crate) fn $name(&mut self, v: $int_type) {
            self.raw_int(v);
        }
    };
}

macro_rules! impl_write_int_key {
    ($name:ident, $int_type:ty) => {
        #[inline]
        pub(crate) fn $name(&mut self, v: $int_type) {
            let c = self.reserve_cursor_64();
            // SAFETY: quotes + `MAX_LEN` <= `RESERVE_MIN`
            #[expect(unsafe_code)]
            unsafe {
                self.set_len_to(c.push(*b"\"").push_int(v).push(*b"\""));
            }
        }
    };
}

impl<F: JsonFormat> JsonWriter<F> {
    #[inline]
    pub(crate) fn with_capacity(capacity: usize, fmt: F) -> Self {
        Self {
            buf: Vec::with_capacity(capacity.max(RESERVE_MIN)),
            fmt,
        }
    }

    #[inline]
    pub(crate) fn into_inner(self) -> Vec<u8> {
        self.buf
    }

    #[inline]
    pub(crate) fn reserve(&mut self, additional: usize) {
        self.buf.reserve(additional.saturating_add(RESERVE_MIN));
    }

    // ------------------------------------------------------------------------
    // RAW
    // ------------------------------------------------------------------------

    /// write uno byte w/o capacity check
    ///
    /// # Safety
    /// Caller must be sure there is enough reserved capacity in the buffer
    #[inline]
    #[expect(unsafe_code)]
    unsafe fn raw_byte_unchecked(&mut self, v: u8) {
        debug_assert!(self.buf.len() < self.buf.capacity(), "buf length invariant");
        unsafe {
            let end = self.cursor().push([v]);
            self.set_len_to(end);
        }
    }

    /// write uno byte
    #[inline]
    pub(crate) fn raw_byte(&mut self, v: u8) {
        self.buf.reserve(1 + RESERVE_MIN);
        // SAFETY: just reserved
        #[expect(unsafe_code)]
        unsafe {
            self.raw_byte_unchecked(v);
        }
    }

    /// reserve `N` + `RESERVE_MIN` (keeps the slack after writing `N`) and get a cursor
    #[inline]
    fn reserve_cursor_n<const N: usize>(&mut self) -> JsonCursor {
        self.buf.reserve(N + RESERVE_MIN);
        self.cursor()
    }

    #[inline]
    fn reserve_cursor_64(&mut self) -> JsonCursor {
        self.buf.reserve(RESERVE_MIN);
        self.cursor()
    }

    #[inline]
    fn cursor(&mut self) -> JsonCursor {
        // SAFETY: `len <= capacity`; callers reserve before storing
        #[expect(unsafe_code)]
        unsafe {
            JsonCursor::new(self.buf.as_mut_ptr().add(self.buf.len()))
        }
    }

    /// # Safety
    /// `end` must be in the allocation with everything before it written
    #[inline]
    #[expect(unsafe_code)]
    unsafe fn set_len_to(&mut self, end: JsonCursor) {
        unsafe {
            let len = end.as_ptr().offset_from_unsigned(self.buf.as_ptr());
            self.buf.set_len(len);
        }
    }

    /// one `N` byte memstore
    #[inline]
    fn raw<const N: usize>(&mut self, bytes: [u8; N]) {
        self.raw_n(bytes, N);
    }

    /// store all `N` bytes keeping only `n` of the ones written/stored
    #[inline]
    fn raw_n<const N: usize>(&mut self, bytes: [u8; N], n: usize) {
        // `static_assert` that `N <= RESERVE_MIN`
        const { assert!(N <= RESERVE_MIN) };
        debug_assert!(n <= N);
        let c = self.reserve_cursor_64();
        // SAFETY: `N` < `RESERVE_MIN`, `n` <= `N`
        #[expect(unsafe_code)]
        unsafe {
            self.set_len_to(c.push_len(bytes, n));
        }
    }

    #[inline]
    fn raw_int<I: itoap::Integer>(&mut self, v: I) {
        let c = self.reserve_cursor_64();
        // SAFETY: `MAX_LEN` < `RESERVE_MIN`
        #[expect(unsafe_code)]
        unsafe {
            self.set_len_to(c.push_int(v));
        }
    }

    #[inline]
    fn raw_float<T: zmij::Float>(&mut self, v: T) {
        let c = self.reserve_cursor_64();
        // SAFETY: zmij buffer < `RESERVE_MIN`
        #[expect(unsafe_code)]
        unsafe {
            self.set_len_to(c.push_float(v));
        }
    }

    /// format indent
    #[inline]
    fn indent(&mut self) {
        if F::COMPACT {
            return;
        }
        let n = self.fmt.pad();
        if n < 8 {
            self.raw_n(*b"\n       ", n + 1);
        } else if n < NEWLINE_INDENT_64.len() {
            let c = self.reserve_cursor_n::<{ NEWLINE_INDENT_64.len() }>();
            // SAFETY: 64 + slack reserved, `1 + n <= 64`
            #[expect(unsafe_code)]
            unsafe {
                self.set_len_to(c.push_len(NEWLINE_INDENT_64, 1 + n));
            }
        } else {
            self.indent_cold(n);
        }
    }

    /// really deep nesting, just memset the spaces
    #[cold]
    #[inline(never)]
    fn indent_cold(&mut self, n: usize) {
        self.buf.reserve(1 + n + RESERVE_MIN);
        self.buf.push(b'\n');
        self.buf.resize(self.buf.len() + n, b' ');
    }

    // ------------------------------------------------------------------------
    // PRIMITIVES
    // ------------------------------------------------------------------------

    #[inline]
    pub(crate) fn write_null(&mut self) {
        self.raw(*b"null");
    }

    #[inline]
    pub(crate) fn write_bool(&mut self, v: bool) {
        let (bytes, n) = if v {
            (*b"true\0\0\0\0", 4)
        } else {
            (*b"false\0\0\0", 5)
        };
        self.raw_n(bytes, n);
    }

    impl_write_int!(write_i8, i8);
    impl_write_int!(write_i16, i16);
    impl_write_int!(write_i32, i32);
    impl_write_int!(write_i64, i64);
    impl_write_int!(write_i128, i128);
    impl_write_int!(write_u8, u8);
    impl_write_int!(write_u16, u16);
    impl_write_int!(write_u32, u32);
    impl_write_int!(write_u64, u64);
    impl_write_int!(write_u128, u128);

    // FUTURE: support optionally writing `-Infinity`/`Infinity`/`NaN`?

    #[inline]
    pub(crate) fn write_float<T: JsonFloat>(&mut self, v: T) {
        if let Some(i) = v.integral() {
            self.write_integral(i);
        } else if v.is_finite() {
            self.raw_float(v);
        } else {
            self.write_null();
        }
    }

    /// `<int>.0` (what zmij writes for integral floats)
    ///
    /// out of line: inlined it slows every other float ~10%
    #[inline(never)]
    fn write_integral(&mut self, i: i64) {
        let c = self.reserve_cursor_64();
        // SAFETY: <= 20 digits + `.0` < `RESERVE_MIN`
        #[expect(unsafe_code)]
        unsafe {
            self.set_len_to(c.push_int(i).push(*b".0"));
        }
    }

    /// `"key":` in one store for a const (derived) key
    #[expect(clippy::inline_always, reason = "constant field names")]
    #[inline(always)]
    pub(crate) fn write_field_key(&mut self, key: &'static str) {
        let len = key.len() + if F::COMPACT { 3 } else { 4 };
        if len <= 16 && key.bytes().all(|b| escape::ESCAPE[usize::from(b)] == 0) {
            let mut field = [b' '; 16];
            field[0] = b'"';
            field[1..=key.len()].copy_from_slice(key.as_bytes());
            field[key.len() + 1] = b'"';
            field[key.len() + 2] = b':';
            self.raw_n(field, len);
        } else {
            self.write_str(key);
            self.colon();
        }
    }

    /// Escape in parts that fit the spare capacity
    #[inline(never)]
    fn write_large_string(&mut self, mut bytes: &[u8]) {
        while !bytes.is_empty() {
            self.reserve(bytes.len() + RESERVE_MIN);
            let spare = self.buf.capacity() - self.buf.len() - RESERVE_MIN;
            // >= 1 byte per pass
            let n = (spare / MAX_ESCAPE_LEN).clamp(1, bytes.len());
            let (part, rest) = bytes.split_at(n);
            // SAFETY: `part.len() * 6 <= spare`, padding in the slack; done w/ the
            // cursor before the next reserve can move the buf
            #[expect(unsafe_code)]
            unsafe {
                let end = escape::escape_to(part, self.cursor());
                self.set_len_to(end);
            }
            bytes = rest;
        }
    }

    /// write quote + escaped string + quote
    #[inline]
    #[expect(unsafe_code)]
    pub(crate) fn write_str(&mut self, v: &str) {
        let bytes = v.as_bytes();
        if bytes.len() < 8
            && let Some(word) = escape::pack_unescaped_u64(bytes)
        {
            // small str (most keys): one 8 byte load/check/store
            let c = self.reserve_cursor_64();
            // SAFETY: quote + 8 byte word + quote < `RESERVE_MIN`
            unsafe {
                let end = c.push(*b"\"").push_len(word.to_le_bytes(), bytes.len());
                self.set_len_to(end.push(*b"\""));
            }
            return;
        }
        if bytes.len() >= LARGE_STRING {
            self.raw_byte(b'"');
            self.write_large_string(bytes);
            self.raw_byte(b'"');
            return;
        }
        self.buf.reserve(bytes.len() * MAX_ESCAPE_LEN + RESERVE_MIN);
        // SAFETY: reserved quotes + `len * 6` + padding
        unsafe {
            let start = self.cursor().push(*b"\"");
            self.set_len_to(escape::escape_to(bytes, start).push(*b"\""));
        }
    }

    /// write escaped string sans quotes
    #[inline]
    pub(crate) fn str_contents(&mut self, v: &str) {
        let bytes = v.as_bytes();
        if bytes.len() >= LARGE_STRING {
            return self.write_large_string(bytes);
        }
        self.buf.reserve(bytes.len() * MAX_ESCAPE_LEN + RESERVE_MIN);
        // SAFETY: reserved `len * 6` + padding
        #[expect(unsafe_code)]
        unsafe {
            let end = escape::escape_to(bytes, self.cursor());
            self.set_len_to(end);
        }
    }

    // ------------------------------------------------------------------------
    // MAP KEY PRIMITIVES
    // ------------------------------------------------------------------------
    #[inline]
    pub(crate) fn write_bool_key(&mut self, v: bool) {
        let (bytes, n) = if v {
            (*b"\"true\"\0", 6)
        } else {
            (*b"\"false\"", 7)
        };
        self.raw_n(bytes, n);
    }

    impl_write_int_key!(write_i8_key, i8);
    impl_write_int_key!(write_i16_key, i16);
    impl_write_int_key!(write_i32_key, i32);
    impl_write_int_key!(write_i64_key, i64);
    impl_write_int_key!(write_i128_key, i128);
    impl_write_int_key!(write_u8_key, u8);
    impl_write_int_key!(write_u16_key, u16);
    impl_write_int_key!(write_u32_key, u32);
    impl_write_int_key!(write_u64_key, u64);
    impl_write_int_key!(write_u128_key, u128);

    #[inline]
    pub(crate) fn write_float_key<T: JsonFloat>(&mut self, v: T) {
        debug_assert!(v.is_finite(), "float key must be finite");
        let c = self.reserve_cursor_64();
        // SAFETY: quotes + zmij buffer < `RESERVE_MIN`
        #[expect(unsafe_code)]
        unsafe {
            self.set_len_to(c.push(*b"\"").push_float(v).push(*b"\""));
        }
    }

    // ------------------------------------------------------------------------
    // structure
    // ------------------------------------------------------------------------

    #[inline]
    pub(crate) fn begin_array(&mut self) {
        self.raw_byte(b'[');
        self.fmt.inc();
    }

    #[inline]
    pub(crate) fn end_array(&mut self) {
        self.fmt.dec();
        if self.buf.last() == Some(&b',') {
            self.buf.pop();
            self.indent();
        }
        self.raw_byte(b']');
    }

    #[inline]
    pub(crate) fn begin_object(&mut self) {
        self.raw_byte(b'{');
        self.fmt.inc();
    }

    #[inline]
    pub(crate) fn end_object(&mut self) {
        self.fmt.dec();
        if self.buf.last() == Some(&b',') {
            self.buf.pop();
            self.indent();
        }
        self.raw_byte(b'}');
    }

    #[inline]
    pub(crate) fn elem_begin(&mut self) {
        self.indent();
    }

    #[inline]
    #[expect(unsafe_code)]
    pub(crate) fn comma(&mut self) {
        // SAFETY: slack invariant
        unsafe { self.raw_byte_unchecked(b',') }
    }

    #[inline]
    pub(crate) fn colon(&mut self) {
        if F::COMPACT {
            self.raw_byte(b':');
        } else {
            self.raw(*b": ");
        }
    }
}
