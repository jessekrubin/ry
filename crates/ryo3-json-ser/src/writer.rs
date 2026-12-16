//! JSON byte(s) writer
use super::cursor::JsonCursor;
use super::escape;
use super::format::JsonFormat;

const RESERVE_MIN: usize = 64;
// static checks for dep upgrades bc we need to know buf sizes dont change...
// rust version of good olde `static_assert(thing, msg)`
const _: () = assert!(size_of::<zmij::Buffer>() + 2 <= RESERVE_MIN);
const _: () = assert!(<i128 as itoap::Integer>::MAX_LEN + 2 <= RESERVE_MIN);
const _: () = assert!(<u128 as itoap::Integer>::MAX_LEN + 2 <= RESERVE_MIN);

const NEWLIKE_INDENT_64: [u8; 64] = {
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
            let len = self.buf.len();
            self.buf.as_mut_ptr().add(len).write(v);
            self.buf.set_len(len + 1);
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
        // SAFETY: just reserved
        #[expect(unsafe_code)]
        unsafe {
            JsonCursor::new(self.buf.as_mut_ptr().add(self.buf.len()))
        }
    }

    /// reserve `RESERVE_MIN` and get a cursor at the end of buf
    #[inline]
    fn reserve_cursor_64(&mut self) -> JsonCursor {
        self.buf.reserve(RESERVE_MIN);
        // SAFETY: just reserved
        #[expect(unsafe_code)]
        unsafe {
            JsonCursor::new(self.buf.as_mut_ptr().add(self.buf.len()))
        }
    }

    /// # Safety
    /// `end` must come from `reserve_cursor_64`/`reserve_cursor_n` and everything before it written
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
            self.set_len_to(c.push_n(bytes, n));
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
        if n < NEWLIKE_INDENT_64.len() {
            let c = self.reserve_cursor_n::<{ NEWLIKE_INDENT_64.len() }>();
            // SAFETY: 64 + slack reserved, `1 + n <= 64`
            #[expect(unsafe_code)]
            unsafe {
                self.set_len_to(c.push_n(NEWLIKE_INDENT_64, 1 + n));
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
    pub(crate) fn write_f32(&mut self, v: f32) {
        if v.is_finite() {
            self.raw_float(v);
        } else {
            self.write_null();
        }
    }

    #[inline]
    pub(crate) fn write_f64(&mut self, v: f64) {
        if v.is_finite() {
            self.raw_float(v);
        } else {
            self.write_null();
        }
    }

    /// write quote + escaped string + quote
    #[inline]
    #[expect(unsafe_code)]
    pub(crate) fn write_str(&mut self, v: &str) {
        // reserve worst case space for escaped string + quotes
        let reserve = (v.len().wrapping_mul(6)).wrapping_add(RESERVE_MIN);
        self.buf.reserve(reserve);
        // SAFETY: reserved len*6 + 64 (look up)
        unsafe { self.raw_byte_unchecked(b'"') };
        let b = v.as_bytes();
        if b.len() < 8
            && let Some(w) = escape::pack_unescaped_u64(b)
        {
            // small str (most keys): one 8 byte load/store/check
            // SAFETY: >= 64 bytes of space reserved above
            unsafe {
                let len = self.buf.len();
                self.buf
                    .as_mut_ptr()
                    .add(len)
                    .cast::<u64>()
                    .write_unaligned(w.to_le());
                self.buf.set_len(len + b.len());
                self.raw_byte_unchecked(b'"');
            }
            return;
        }
        escape::escape_into_swar_u64(v, &mut self.buf);
        self.raw_byte(b'"');
    }

    /// write escaped string w/o quotes
    #[inline]
    pub(crate) fn str_contents(&mut self, v: &str) {
        let reserve = (v.len().wrapping_mul(6)).wrapping_add(RESERVE_MIN);
        self.buf.reserve(reserve);
        escape::escape_into_swar_u64(v, &mut self.buf);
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
    pub(crate) fn write_f32_key(&mut self, v: f32) {
        debug_assert!(v.is_finite(), "f32 key must be finite");
        let c = self.reserve_cursor_64();
        // SAFETY: quotes + zmij buffer < `RESERVE_MIN`
        #[expect(unsafe_code)]
        unsafe {
            self.set_len_to(c.push(*b"\"").push_float(v).push(*b"\""));
        }
    }

    #[inline]
    pub(crate) fn write_f64_key(&mut self, v: f64) {
        debug_assert!(v.is_finite(), "f64 key must be finite");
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
