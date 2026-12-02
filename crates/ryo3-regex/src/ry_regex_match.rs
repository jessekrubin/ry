use pyo3::prelude::*;
use pyo3::types::PyString;

// byte offsets for slicing the rust str + char offsets for python
#[derive(Debug, Clone, Copy)]
pub(crate) struct MatchSpan {
    pub(crate) byte_start: usize,
    pub(crate) byte_end: usize,
    pub(crate) start: usize,
    pub(crate) end: usize,
}

#[pyclass(name = "RegexMatch", frozen, immutable_type)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
pub struct RyRegexMatch {
    pub(crate) haystack: Py<PyString>,
    pub(crate) span: MatchSpan,
}

#[pymethods]
impl RyRegexMatch {
    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "RegexMatch(start={}, end={}, text={})",
            self.span.start,
            self.span.end,
            self.as_str(py)?.repr()?
        ))
    }

    fn __str__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyString>> {
        self.as_str(py)
    }

    fn __len__(&self) -> usize {
        self.span.end - self.span.start
    }

    fn start(&self) -> usize {
        self.span.start
    }

    fn end(&self) -> usize {
        self.span.end
    }

    fn span(&self) -> (usize, usize) {
        (self.span.start, self.span.end)
    }

    fn is_empty(&self) -> bool {
        self.span.start == self.span.end
    }

    fn as_str<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyString>> {
        let s = self.haystack.bind(py).to_str()?;
        Ok(PyString::new(
            py,
            &s[self.span.byte_start..self.span.byte_end],
        ))
    }
}
