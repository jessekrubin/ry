#![doc = include_str!("../README.md")]

mod py_regex_options;
mod ry_regex;
mod ry_regex_iter;
mod ry_regex_match;

use pyo3::prelude::*;
pub use regex::Regex;

pub use crate::ry_regex::RyRegex;
pub use crate::ry_regex_iter::RyRegexMatches;
pub use crate::ry_regex_match::RyRegexMatch;

pub fn pymod_add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RyRegex>()?;
    m.add_class::<RyRegexMatch>()?;
    Ok(())
}
