//! `PyHttpHeaderKey` ~ header name as passed in from python (str | bytes)
use pyo3::exceptions::PyKeyError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString};
use ryo3_core::macros::{py_type_err, py_value_error};

use crate::PyHttpHeaderName;

#[derive(Debug, Clone, Copy)]
pub(crate) enum PyHttpHeaderKey<'a, 'py> {
    /// exact `str` ~ read w/ `pystr_read_fast`
    ExactStr(Borrowed<'a, 'py, PyString>),
    /// `str` subclass
    Str(Borrowed<'a, 'py, PyString>),
    Bytes(Borrowed<'a, 'py, PyBytes>),
}

impl PyHttpHeaderKey<'_, '_> {
    #[inline]
    pub(crate) fn as_str(&self) -> PyResult<&str> {
        match self {
            Self::ExactStr(s) => ryo3_core::pystr_read_fast(*s),
            Self::Str(s) => s.to_str(),
            Self::Bytes(b) => Ok(std::str::from_utf8(b.as_bytes()).unwrap_or("")),
        }
    }

    #[inline]
    pub(crate) fn as_bytes(&self) -> PyResult<&[u8]> {
        match self {
            Self::ExactStr(s) => ryo3_core::pystr_read_fast(*s).map(str::as_bytes),
            Self::Str(s) => s.to_str().map(str::as_bytes),
            Self::Bytes(b) => Ok(b.as_bytes()),
        }
    }

    /// `KeyError` holding the original key object (like `dict`)
    pub(crate) fn key_error(&self) -> PyErr {
        let ob = match self {
            Self::ExactStr(s) | Self::Str(s) => s.as_any(),
            Self::Bytes(b) => b.as_any(),
        };
        PyKeyError::new_err(ob.clone().unbind())
    }
}

impl<'a, 'py> FromPyObject<'a, 'py> for PyHttpHeaderKey<'a, 'py> {
    type Error = pyo3::PyErr;
    fn extract(ob: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::{PyCastExactOpt, PyCastOpt};
        if let Some(s) = ob.cast_exact_opt::<PyString>() {
            Ok(Self::ExactStr(s))
        } else if let Some(s) = ob.cast_opt::<PyString>() {
            Ok(Self::Str(s))
        } else if let Some(b) = ob.cast_opt::<PyBytes>() {
            Ok(Self::Bytes(b))
        } else {
            py_type_err!("header-name must be str or bytes")
        }
    }
}

impl ryo3_core::PyTryFrom<PyHttpHeaderKey<'_, '_>> for PyHttpHeaderName {
    fn py_try_from(key: PyHttpHeaderKey<'_, '_>) -> PyResult<Self> {
        http::HeaderName::from_bytes(key.as_bytes()?)
            .map(Self)
            .map_err(|e| py_value_error!("invalid-header-name: {e}"))
    }
}
