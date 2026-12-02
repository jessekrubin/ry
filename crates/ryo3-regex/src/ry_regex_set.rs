use std::borrow::Borrow;
use std::hash::{Hash, Hasher};

use pyo3::IntoPyObjectExt;
use pyo3::prelude::*;
use pyo3::pybacked::PyBackedStr;
use pyo3::types::{PyString, PyTuple};
use regex::RegexSet;
use ryo3_core::macros::{py_type_err, py_value_err};
use ryo3_core::repr::PyStrRepr;

use crate::py_regex_options::PyRegexOptions;

#[pyclass(name = "RegexSet", frozen, immutable_type, eq)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
#[derive(Clone, Debug)]
pub struct RyRegexSet {
    pub(crate) re: RegexSet,
    pub(crate) options: PyRegexOptions,
}

impl PartialEq for RyRegexSet {
    fn eq(&self, other: &Self) -> bool {
        self.re.patterns() == other.re.patterns() && self.options == other.options
    }
}

#[pymethods]
impl RyRegexSet {
    #[new]
    #[pyo3(signature = (
        *patterns,
        case_insensitive = false,
        crlf = false,
        dot_matches_new_line = false,
        ignore_whitespace = false,
        line_terminator = None,
        multi_line = false,
        octal = false,
        size_limit = None,
        swap_greed = false,
        unicode = true
    ))]
    #[expect(clippy::too_many_arguments, reason = "python kwargs")]
    #[expect(clippy::fn_params_excessive_bools)]
    fn py_new(
        patterns: &Bound<'_, PyTuple>,
        // kwargs
        case_insensitive: bool,
        crlf: bool,
        dot_matches_new_line: bool,
        ignore_whitespace: bool,
        line_terminator: Option<ryo3_core::types::Byte>,
        multi_line: bool,
        octal: bool,
        size_limit: Option<usize>,
        swap_greed: bool,
        unicode: bool,
    ) -> PyResult<Self> {
        let options = PyRegexOptions {
            case_insensitive,
            crlf,
            dot_matches_new_line,
            ignore_whitespace,
            line_terminator: line_terminator.map_or(b'\n', |lt| *lt),
            multi_line,
            octal,
            size_limit,
            swap_greed,
            unicode,
        };
        let mut pats: Vec<PyBackedStr> = Vec::with_capacity(patterns.len());
        for arg in patterns.iter_borrowed() {
            if arg.is_instance_of::<PyString>() {
                pats.push(arg.extract()?);
            } else if let Ok(seq) = arg.extract::<Vec<PyBackedStr>>() {
                pats.extend(seq);
            } else {
                return py_type_err!(
                    "expected str or sequence of str, got {}",
                    arg.get_type().name()?
                );
            }
        }
        let re = options.build_patterns(pats)?;
        Ok(Self { re, options })
    }

    fn __getnewargs_ex__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let kwargs = self.options.as_pydict(py)?.into_bound_py_any(py)?;
        let args = PyTuple::new(py, self.re.patterns())?;
        PyTuple::new(py, &[args.into_bound_py_any(py)?, kwargs])
    }

    fn __repr__(&self) -> String {
        format!("{self}")
    }

    // same fields as `eq`
    fn __hash__(&self) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        self.re.patterns().hash(&mut hasher);
        self.options.hash(&mut hasher);
        hasher.finish()
    }

    fn __len__(&self) -> usize {
        self.re.len()
    }

    #[getter]
    fn patterns<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        PyTuple::new(py, self.re.patterns())
    }

    fn is_empty(&self) -> bool {
        self.re.is_empty()
    }

    /// Returns true if any pattern in the set matches the haystack
    fn is_match(&self, haystack: &str) -> bool {
        self.re.is_match(haystack)
    }

    fn is_match_at(&self, haystack: &str, start: usize) -> PyResult<bool> {
        // panics when `start >= haystack.len() + 1`
        if start > haystack.len() {
            py_value_err!("start >= haystack.len() + 1")
        } else {
            Ok(self.re.is_match_at(haystack, start))
        }
    }

    /// Returns the indices of the patterns that match the haystack (ascending)
    fn matches(&self, haystack: &str) -> Vec<usize> {
        self.re.matches(haystack).into_iter().collect()
    }
}

impl Borrow<RegexSet> for RyRegexSet {
    fn borrow(&self) -> &RegexSet {
        &self.re
    }
}

impl std::fmt::Display for RyRegexSet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RegexSet(")?;
        for (i, p) in self.re.patterns().iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}", PyStrRepr::new(p).single_quote().prefer_raw(true))?;
        }
        self.options.write_regex_kwargs(f)?;
        write!(f, ")")
    }
}
