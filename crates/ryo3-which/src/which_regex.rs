use std::borrow::Borrow;
use std::path::PathBuf;

use pyo3::prelude::*;

#[expect(clippy::needless_pass_by_value, reason = "python extract")]
#[pyfunction]
#[pyo3(signature = (regex, path = None))]
pub fn which_re(
    py: Python<'_>,
    regex: ryo3_regex::PyRegexLike,
    path: Option<&str>,
) -> PyResult<Vec<PathBuf>> {
    let regex = regex.borrow();
    py.detach(move || match path {
        Some(p) => ::which::which_re_in(regex, Some(p)).map(Iterator::collect),
        None => ::which::which_re(regex).map(Iterator::collect),
    })
    .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("which-re-err: {e}")))
}

pub(crate) fn pymod_add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(self::which_re, m)?)?;
    Ok(())
}
