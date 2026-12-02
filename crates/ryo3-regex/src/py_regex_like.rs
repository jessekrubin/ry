use pyo3::prelude::*;

use crate::RyRegex;

/// `str | RyRegex` arg/kwarg
pub enum PyRegexLike<'a, 'py> {
    Regex(::regex::Regex),
    RyRegex(Borrowed<'a, 'py, RyRegex>),
}

impl std::borrow::Borrow<::regex::Regex> for PyRegexLike<'_, '_> {
    fn borrow(&self) -> &::regex::Regex {
        match self {
            Self::Regex(re) => re,
            Self::RyRegex(ry_regex) => &ry_regex.get().re,
        }
    }
}

impl<'a, 'py> FromPyObject<'a, 'py> for PyRegexLike<'a, 'py> {
    type Error = PyErr;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::PyCastExactOpt;
        if let Ok(regex_str) = obj.cast::<pyo3::types::PyString>() {
            let s = regex_str.to_str()?;
            ::regex::Regex::new(s)
                .map(Self::Regex)
                .map_err(crate::errors::map_regex_error)
        } else if let Some(ry_regex) = obj.cast_exact_opt::<RyRegex>() {
            Ok(Self::RyRegex(ry_regex))
        } else {
            const EMSG: &str = "regex-like must be a string or a Regex";
            Err(pyo3::exceptions::PyTypeError::new_err(EMSG))
        }
    }
}
