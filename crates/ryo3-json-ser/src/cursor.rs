//! raw write cursor into a writer's reserved capacity
#![expect(unsafe_code)]
#![expect(clippy::inline_always, reason = "perf")]

#[derive(Clone, Copy)]
pub(crate) struct JsonCursor(*mut u8);

impl JsonCursor {
    #[inline(always)]
    const unsafe fn add(self, count: usize) -> Self {
        unsafe { Self(self.0.add(count)) }
    }

    /// # Safety
    /// `ptr` must point into reserved capacity
    #[inline(always)]
    pub(crate) const unsafe fn new(ptr: *mut u8) -> Self {
        Self(ptr)
    }

    #[inline(always)]
    pub(crate) const fn as_ptr(self) -> *mut u8 {
        self.0
    }

    /// # Safety
    /// `N` bytes reserved
    #[inline(always)]
    pub(crate) const unsafe fn push<const N: usize>(self, bytes: [u8; N]) -> Self {
        unsafe {
            self.0.cast::<[u8; N]>().write_unaligned(bytes);
            self.add(N)
        }
    }

    /// store all `N` bytes, keep `n`
    ///
    /// # Safety
    /// `N` bytes reserved, `n <= N`
    #[inline(always)]
    pub(crate) const unsafe fn push_n<const N: usize>(self, bytes: [u8; N], n: usize) -> Self {
        unsafe {
            self.0.cast::<[u8; N]>().write_unaligned(bytes);
            self.add(n)
        }
    }

    /// # Safety
    /// `I::MAX_LEN` bytes reserved
    #[inline(always)]
    pub(crate) unsafe fn push_int<I: itoap::Integer>(self, v: I) -> Self {
        unsafe { self.add(itoap::write_to_ptr(self.0, v)) }
    }

    /// Copies the whole zmij buffer avoiding memcpy
    ///
    /// # Safety
    /// `size_of::<zmij::Buffer>()` bytes reserved
    #[inline(always)]
    pub(crate) unsafe fn push_float<T: zmij::Float>(self, v: T) -> Self {
        // this is the `orjson` zmij trick
        // `zmij::Buffer` is a newt w/ `[MaybeUninit<u8>; 24]`
        const { assert!(align_of::<zmij::Buffer>() == 1) };
        unsafe {
            let n = (*self.0.cast::<zmij::Buffer>()).format_finite(v).len();
            self.add(n)
        }
    }
}
