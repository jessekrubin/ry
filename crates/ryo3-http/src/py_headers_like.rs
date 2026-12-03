use http::HeaderMap;
use pyo3::prelude::*;
use pyo3::types::PyMapping;
use ryo3_core::FromPyOperand;

use crate::{PyHttpHeaderMap, RyHeaders};
#[derive(Debug, Clone)]
pub enum PyHeadersLike {
    Headers(RyHeaders),
    Map(PyHttpHeaderMap),
}

impl PyHeadersLike {
    #[must_use]
    pub fn into_header_map(self) -> HeaderMap {
        match self {
            Self::Headers(headers) => headers.into_header_map(),
            Self::Map(map) => map.into(),
        }
    }
}

impl From<PyHeadersLike> for RyHeaders {
    fn from(h: PyHeadersLike) -> Self {
        match h {
            PyHeadersLike::Headers(h) => h,
            PyHeadersLike::Map(d) => Self::from(d),
        }
    }
}

pub(crate) struct PyHeadersOperand(pub(crate) PyResult<PyHeadersLike>);

impl FromPyOperand<'_, '_> for PyHeadersOperand {
    fn from_py_operand(obj: Borrowed<'_, '_, PyAny>) -> Option<Self> {
        use ryo3_core::PyCastExactOpt;
        if let Some(h) = obj.cast_exact_opt::<RyHeaders>() {
            Some(Self(Ok(PyHeadersLike::Headers(h.get().clone()))))
        } else if obj.is_instance_of::<PyMapping>() {
            Some(Self(
                obj.extract::<PyHttpHeaderMap>().map(PyHeadersLike::Map),
            ))
        } else {
            None
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for PyHeadersLike {
    type Error = PyErr;

    fn extract(obj: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::PyCastExactOpt;
        if let Some(h) = obj.cast_exact_opt::<RyHeaders>() {
            Ok(Self::Headers(h.get().clone()))
        } else {
            obj.extract::<PyHttpHeaderMap>().map(Self::Map)
        }
    }
}
