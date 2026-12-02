#![doc = include_str!("../README.md")]

mod py_regex_like;
mod py_regex_options;
mod ry_regex;
mod ry_regex_set;

use pyo3::prelude::*;
pub use regex::Regex;

pub use crate::py_regex_like::PyRegexLike;
pub use crate::ry_regex::RyRegex;
pub use crate::ry_regex_set::RyRegexSet;

pub(crate) mod errors {
    pub(crate) fn map_regex_error(err: impl std::borrow::Borrow<regex::Error>) -> pyo3::PyErr {
        pyo3::exceptions::PyValueError::new_err(err.borrow().to_string())
    }
}

pub fn pymod_add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RyRegex>()?;
    m.add_class::<RyRegexSet>()?;
    Ok(())
}
