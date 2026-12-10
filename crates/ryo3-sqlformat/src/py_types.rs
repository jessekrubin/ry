use std::collections::HashMap;
use std::convert::Infallible;
use std::fmt::{Display, Formatter, Result as FmtResult};

use pyo3::prelude::*;
use pyo3::types::{PyInt, PyString};
use ryo3_core::macros::{py_type_err, py_value_err};
use sqlformat::QueryParams;

#[derive(Clone, Copy)]
pub struct PyIndent(sqlformat::Indent);

impl Default for PyIndent {
    fn default() -> Self {
        Self(sqlformat::Indent::Spaces(2))
    }
}

impl PartialEq for PyIndent {
    fn eq(&self, other: &Self) -> bool {
        match (self.0, other.0) {
            (sqlformat::Indent::Tabs, sqlformat::Indent::Tabs) => true,
            (sqlformat::Indent::Spaces(a), sqlformat::Indent::Spaces(b)) => a == b,
            _ => false,
        }
    }
}

impl std::fmt::Debug for PyIndent {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.0 {
            sqlformat::Indent::Tabs => f.write_str("-1"),
            sqlformat::Indent::Spaces(n) => write!(f, "{n}"),
        }
    }
}

impl<'py> IntoPyObject<'py> for &PyIndent {
    type Target = PyInt;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;

    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        match self.0 {
            sqlformat::Indent::Tabs => (-1i8).into_pyobject(py),
            sqlformat::Indent::Spaces(n) => n.into_pyobject(py),
        }
    }
}

impl<'py> IntoPyObject<'py> for PyIndent {
    type Target = PyInt;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;

    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (&self).into_pyobject(py)
    }
}

const PY_INDENT_ERR_MSG: &str = "Indent must be an integer (0 <= indent < 256 | -1 for tabs), 'tabs'/'\\t', or 'spaces' (default 2 spaces)";
impl<'py> FromPyObject<'_, 'py> for PyIndent {
    type Error = pyo3::PyErr;
    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        // none go to default (2 spaces)
        if ob.is_none() {
            Ok(Self(sqlformat::Indent::Spaces(2)))
        } else if let Ok(i) = ob.extract::<u8>() {
            Ok(Self(sqlformat::Indent::Spaces(i)))
        } else if let Ok(i) = ob.extract::<i8>() {
            if i == -1 {
                Ok(Self(sqlformat::Indent::Tabs))
            } else {
                py_value_err!(PY_INDENT_ERR_MSG)
            }
        } else if let Ok(s) = ob.extract::<&str>() {
            match s {
                "tabs" | "\t" => Ok(Self(sqlformat::Indent::Tabs)),
                "spaces" => Ok(Self(sqlformat::Indent::Spaces(2))),
                _ => py_value_err!(PY_INDENT_ERR_MSG),
            }
        } else {
            py_type_err!(PY_INDENT_ERR_MSG)
        }
    }
}

impl From<PyIndent> for sqlformat::Indent {
    fn from(i: PyIndent) -> Self {
        i.0
    }
}

pub enum PyQueryParamValue {
    Null,         // None -> NULL
    Bool(bool),   // -> TRUE / FALSE
    Text(String), // everything else: str(obj)
}

impl<'py> FromPyObject<'_, 'py> for PyQueryParamValue {
    type Error = pyo3::PyErr;
    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::PyCastOpt;
        if ob.is_none() {
            Ok(Self::Null)
        } else if let Some(pb) = ob.cast_opt::<pyo3::types::PyBool>() {
            Ok(Self::Bool(pb.extract::<bool>()?))
        } else if let Some(ps) = ob.cast_opt::<pyo3::types::PyString>() {
            Ok(Self::Text(ps.to_string()))
        } else if ob.is_instance_of::<pyo3::types::PyInt>()
            || ob.is_instance_of::<pyo3::types::PyFloat>()
        {
            Ok(Self::Text(ob.str()?.to_string()))
        } else {
            py_type_err!("Expected: str | int | float | bool | None")
        }
    }
}

impl From<PyQueryParamValue> for String {
    fn from(v: PyQueryParamValue) -> Self {
        match v {
            PyQueryParamValue::Null => "NULL".to_string(),
            PyQueryParamValue::Bool(b) => b.to_string(),
            PyQueryParamValue::Text(s) => s,
        }
    }
}

#[derive(FromPyObject)]
pub enum PyQueryParamsLike {
    NamedMap(HashMap<String, PyQueryParamValue>),
    NamedVec(Vec<(String, PyQueryParamValue)>),
    Indexed(Vec<PyQueryParamValue>),
}

impl From<PyQueryParamsLike> for QueryParams {
    fn from(p: PyQueryParamsLike) -> Self {
        match p {
            PyQueryParamsLike::NamedMap(p) if p.is_empty() => Self::None,
            PyQueryParamsLike::NamedVec(p) if p.is_empty() => Self::None,
            PyQueryParamsLike::Indexed(p) if p.is_empty() => Self::None,
            PyQueryParamsLike::NamedMap(p) => {
                Self::Named(p.into_iter().map(|(k, v)| (k, v.into())).collect())
            }
            PyQueryParamsLike::NamedVec(p) => {
                Self::Named(p.into_iter().map(|(k, v)| (k, v.into())).collect())
            }
            PyQueryParamsLike::Indexed(p) => Self::Indexed(p.into_iter().map(Into::into).collect()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PyDialect(pub(crate) sqlformat::Dialect);

impl Default for PyDialect {
    fn default() -> Self {
        Self(sqlformat::Dialect::Generic)
    }
}

impl From<PyDialect> for sqlformat::Dialect {
    fn from(d: PyDialect) -> Self {
        d.0
    }
}

impl Display for PyDialect {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self.0 {
            sqlformat::Dialect::Generic => f.write_str("generic"),
            sqlformat::Dialect::PostgreSql => f.write_str("postgresql"),
            sqlformat::Dialect::SQLServer => f.write_str("sqlserver"),
        }
    }
}

impl<'py> IntoPyObject<'py> for &PyDialect {
    type Target = PyString;
    type Output = Borrowed<'py, 'py, Self::Target>;
    type Error = std::convert::Infallible;

    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let s = match self.0 {
            sqlformat::Dialect::Generic => pyo3::intern!(py, "generic"),
            sqlformat::Dialect::PostgreSql => pyo3::intern!(py, "postgresql"),
            sqlformat::Dialect::SQLServer => pyo3::intern!(py, "sqlserver"),
        };
        Ok(s.as_borrowed())
    }
}

impl<'py> IntoPyObject<'py> for PyDialect {
    type Target = PyString;
    type Output = Borrowed<'py, 'py, Self::Target>;
    type Error = std::convert::Infallible;

    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (&self).into_pyobject(py)
    }
}

const SQLFORMAT_DIALECT_STRINGS: &str = "'generic', 'postgresql', 'sqlserver'";
impl<'py> FromPyObject<'_, 'py> for PyDialect {
    type Error = pyo3::PyErr;
    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        if let Ok(s) = ob.extract::<&str>() {
            match s {
                "generic" => Ok(Self(sqlformat::Dialect::Generic)),
                "postgresql" => Ok(Self(sqlformat::Dialect::PostgreSql)),
                "sqlserver" => Ok(Self(sqlformat::Dialect::SQLServer)),
                _ => py_value_err!("Invalid dialect; valid options: {SQLFORMAT_DIALECT_STRINGS}"),
            }
        } else {
            py_type_err!(
                "Invalid type for dialect expected string (options: {SQLFORMAT_DIALECT_STRINGS})"
            )
        }
    }
}
