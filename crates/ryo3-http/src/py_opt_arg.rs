//! `PyOptArg` ~ optional py arg that can tell "not passed" from `None`
use pyo3::prelude::*;

/// Optional py arg that can tell `f(x)` from `f(x, None)`.
// TODO: move to `ryo3-core` if/when a 2nd crate needs it
#[derive(Debug, Clone, Copy)]
pub(crate) enum PyOptArg<'a, 'py> {
    Missing,
    Given(Borrowed<'a, 'py, PyAny>),
}

impl<'a, 'py> FromPyObject<'a, 'py> for PyOptArg<'a, 'py> {
    type Error = std::convert::Infallible;
    fn extract(ob: Borrowed<'a, 'py, PyAny>) -> Result<Self, Self::Error> {
        Ok(Self::Given(ob))
    }
}
