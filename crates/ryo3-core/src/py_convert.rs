//! python/pyo3 version of `std::convert`

/// Fallible conversion that fails with a `PyErr`.
pub trait PyTryFrom<T>: Sized {
    fn py_try_from(value: T) -> pyo3::PyResult<Self>;
}

/// `PyTryFrom` mirro (like `TryInto`); blanket-impl'd for every `PyTryFrom`.
pub trait PyTryInto<T>: Sized {
    fn py_try_into(self) -> pyo3::PyResult<T>;
}

impl<T, U> PyTryInto<U> for T
where
    U: PyTryFrom<T>,
{
    fn py_try_into(self) -> pyo3::PyResult<U> {
        U::py_try_from(self)
    }
}
