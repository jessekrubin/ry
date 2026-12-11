//! `PyString` fast read ~ orjson-style direct `PyASCIIObject` access
//!
//! Using this yields a 10% ish speedup....
//!
//! `PyASCIIObject.state` bitfield layout (AFAICT):
//! - with-gil: `interned:2` SOOOOO `kind` starts at the 2nd-bit
//! - sans-gil (`Py_GIL_DISABLED`): `interned` is a whole `unsigned char` (atomic)
//!   so `kind` starts at the 8th-bit
//!
//! `compact`/`ascii` follow `kind:3` (`+3`/`+4`)
//!
//! REF:
//!   - orjson: <https://github.com/ijl/orjson/blob/master/src/ffi/pystrref/object.rs>
//!   - cpython 3.14: <https://github.com/python/cpython/blob/b703b2c5e704341d61e367b9b940b77ed11dded0/Include/cpython/unicodeobject.h#L117-L162>
//!   - cpython 3.15: <https://github.com/python/cpython/blob/5e58eaad7c58df58dfa8ea549c87996e01dd1077/Include/cpython/unicodeobject.h#L50-L105>
use pyo3::ffi::PyObject;

#[inline(always)]
#[expect(clippy::inline_always)]
#[expect(unsafe_code)]
unsafe fn str_from_raw<'a>(ptr: *const u8, len: isize) -> &'a str {
    unsafe { core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len.cast_unsigned())) }
}

/// `PyUnicode_AsUTF8AndSize` fallback
///
/// NOTE: `None` means cpython set an err/exception so you (das caller) should
/// call `PyErr::fetch` to it (the err).:wq
#[inline]
#[expect(unsafe_code)]
pub(crate) unsafe fn pyunicode_to_str_via_ffi<'a>(op: *mut PyObject) -> Option<&'a str> {
    unsafe {
        let mut size: pyo3::ffi::Py_ssize_t = 0;
        let ptr = pyo3::ffi::PyUnicode_AsUTF8AndSize(op, &raw mut size).cast::<u8>();
        (!ptr.is_null()).then(|| str_from_raw(ptr, size))
    }
}

#[cfg(not(any(PyPy, GraalPy, Py_LIMITED_API)))]
#[inline(always)]
#[expect(unsafe_code)]
pub(crate) unsafe fn fast_pystr_read<'a>(op: *mut PyObject) -> Option<&'a str> {
    cfg_select! {
        target_endian = "little" => {
            use pyo3::ffi::{PyASCIIObject, PyCompactUnicodeObject};

            const STATE_KIND_SHIFT: usize = cfg_select! {
                all(Py_3_14, Py_GIL_DISABLED) => 8,
                _ => 2,
            };
            const STATE_COMPACT: u32 = 1 << (STATE_KIND_SHIFT + 3);
            const STATE_COMPACT_ASCII: u32 =
                1 << STATE_KIND_SHIFT | STATE_COMPACT | 1 << (STATE_KIND_SHIFT + 4);

            unsafe {
                let ascii = op.cast::<PyASCIIObject>();
                if (*ascii).state & STATE_COMPACT_ASCII == STATE_COMPACT_ASCII {
                    // compact ascii ~ the data right after the struct is already utf8
                    return Some(str_from_raw(ascii.add(1).cast::<u8>(), (*ascii).length));
                }

                // compact and non-compact (subclass) strs have same`utf8` offset.
                // ascii subclasses point `utf8` at their data.
                //
                // GIL: read the `utf8` ptr
                // FREE-THREADED: read via atomic ptr
                //
                // REF(s):
                // - ascii-subcls: <https://github.com/python/cpython/blob/b703b2c5e704341d61e367b9b940b77ed11dded0/Objects/unicodeobject.c#L15799-L15802>
                // - store: <https://github.com/python/cpython/blob/b703b2c5e704341d61e367b9b940b77ed11dded0/Objects/unicodeobject.c#L5948-L5949>
                // - cpython acquire-load: <https://github.com/python/cpython/blob/b703b2c5e704341d61e367b9b940b77ed11dded0/Objects/unicodeobject.c#L123-L126>
                // - FT_ATOMIC_* are plain w/ the gil: <https://github.com/python/cpython/blob/b703b2c5e704341d61e367b9b940b77ed11dded0/Include/internal/pycore_pyatomic_ft_wrappers.h#L138-L157>
                let compact = op.cast::<PyCompactUnicodeObject>();
                let utf8 = cfg_select! {
                    Py_GIL_DISABLED => {
                        core::sync::atomic::AtomicPtr::from_ptr(&raw mut (*compact).utf8)
                            .load(core::sync::atomic::Ordering::Acquire)
                    }
                    _ => (*compact).utf8,
                };
                if utf8.is_null() {
                    pyunicode_to_str_via_ffi(op)
                } else {
                    Some(str_from_raw(utf8.cast::<u8>(), (*compact).utf8_length))
                }
            }
        }
        _ => {
            // no big-endian fast path (orjson & ormsgpack dont support it)
            unsafe { pyunicode_to_str_via_ffi(op) }
        }
    }
}
