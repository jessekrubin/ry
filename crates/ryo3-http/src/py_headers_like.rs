use http::HeaderMap;
use pyo3::prelude::*;
use pyo3::types::PyMapping;
use ryo3_core::FromPyOperand;

use crate::{PyHttpHeaderMap, RyHeaders};
#[derive(Debug)]
pub enum PyHeadersLike<'a, 'py> {
    /// borrowed `Headers` ~ no copy/refcount until taken
    Headers(Borrowed<'a, 'py, RyHeaders>),
    Map(PyHttpHeaderMap),
}

impl PyHeadersLike<'_, '_> {
    #[must_use]
    pub fn into_header_map(self) -> HeaderMap {
        match self {
            Self::Headers(headers) => headers.get().to_header_map(),
            Self::Map(map) => map.into(),
        }
    }
}

impl From<PyHeadersLike<'_, '_>> for RyHeaders {
    fn from(h: PyHeadersLike<'_, '_>) -> Self {
        match h {
            PyHeadersLike::Headers(h) => h.get().clone(),
            PyHeadersLike::Map(d) => Self::from(d),
        }
    }
}

pub(crate) struct PyHeadersOperand<'a, 'py>(pub(crate) PyResult<PyHeadersLike<'a, 'py>>);

impl<'a, 'py> FromPyOperand<'a, 'py> for PyHeadersOperand<'a, 'py> {
    fn from_py_operand(obj: Borrowed<'a, 'py, PyAny>) -> Option<Self> {
        use ryo3_core::PyCastExactOpt;
        if let Some(h) = obj.cast_exact_opt::<RyHeaders>() {
            Some(Self(Ok(PyHeadersLike::Headers(h))))
        } else if obj.is_instance_of::<PyMapping>() {
            Some(Self(
                obj.extract::<PyHttpHeaderMap>().map(PyHeadersLike::Map),
            ))
        } else {
            None
        }
    }
}

impl<'a, 'py> FromPyObject<'a, 'py> for PyHeadersLike<'a, 'py> {
    type Error = PyErr;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::PyCastExactOpt;
        if let Some(h) = obj.cast_exact_opt::<RyHeaders>() {
            Ok(Self::Headers(h))
        } else {
            obj.extract::<PyHttpHeaderMap>().map(Self::Map)
        }
    }
}
