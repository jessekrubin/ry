use std::hash::{Hash, Hasher};

use ::globset::{Glob, GlobSetBuilder};
use pyo3::IntoPyObjectExt;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyString, PyTuple};
use ryo3_core::macros::{py_value_err, py_value_error};
use ryo3_core::repr::PyStrRepr;
use ryo3_core::types::PathLike;

use crate::globster::Globster;
use crate::options::{DEFAULT_BACKSLASH_ESCAPE, GlobOptions};
use crate::ry_globster::GlobSource;
use crate::{RyGlobSet, RyGlobster};

#[pyclass(name = "Glob", frozen, immutable_type, eq)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
#[derive(Clone, Debug)]
pub struct RyGlob {
    pub(crate) pattern: String,
    pub(crate) glob: Glob,
    pub(crate) matcher: globset::GlobMatcher,
    pub(crate) options: GlobOptions,
}

impl PartialEq for RyGlob {
    fn eq(&self, other: &Self) -> bool {
        self.glob.regex() == other.glob.regex() && self.options == other.options
    }
}

// same fields as `eq`
impl Hash for RyGlob {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.glob.regex().hash(state);
        self.options.hash(state);
    }
}

#[pymethods]
impl RyGlob {
    #[new]
    #[pyo3(
        signature = (
            pattern,
            /, *,
            case_insensitive = false,
            literal_separator = false,
            backslash_escape = DEFAULT_BACKSLASH_ESCAPE
        )
    )]
    fn py_new(
        pattern: String,
        case_insensitive: bool,
        literal_separator: bool,
        backslash_escape: bool,
    ) -> PyResult<Self> {
        let options = GlobOptions::new()
            .case_insensitive(case_insensitive)
            .literal_separator(literal_separator)
            .backslash_escape(backslash_escape);
        Self::from_pattern(pattern, options)
    }

    #[must_use]
    fn is_match_str(&self, path: &str) -> bool {
        self.matcher.is_match(path)
    }

    #[must_use]
    fn is_match(&self, path: PathLike) -> bool {
        self.matcher.is_match(path)
    }

    fn __call__(&self, path: PathLike) -> bool {
        self.is_match(path)
    }

    fn __repr__(&self) -> String {
        format!("{self}")
    }

    fn __hash__(&self) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }

    fn __getnewargs_ex__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyTuple>> {
        let pattern_str = PyString::new(py, &self.pattern);
        let args = PyTuple::new(py, [pattern_str])?.into_bound_py_any(py)?;
        let kwargs = PyDict::new(py);
        kwargs.set_item(
            pyo3::intern!(py, "case_insensitive"),
            self.options.is_case_insensitive(),
        )?;
        kwargs.set_item(
            pyo3::intern!(py, "literal_separator"),
            self.options.is_literal_separator(),
        )?;
        kwargs.set_item(
            pyo3::intern!(py, "backslash_escape"),
            self.options.is_backslash_escape(),
        )?;
        PyTuple::new(py, [args, kwargs.into_bound_py_any(py)?])
    }

    #[getter]
    fn regex(&self) -> String {
        self.glob.regex().to_string()
    }

    pub(crate) fn globset(&self) -> PyResult<RyGlobSet> {
        let gs = GlobSetBuilder::new()
            .add(self.glob.clone())
            .build()
            .map_err(|e| py_value_error!("Error building globset: {e}"))?;
        Ok(RyGlobSet {
            globset: gs,
            globs: vec![self.clone()],
        })
    }

    pub(crate) fn globster(&self) -> RyGlobster {
        RyGlobster(
            Globster::from_positive_glob(self.pattern.clone(), &self.glob),
            vec![GlobSource::Glob(self.clone())],
        )
    }
}

impl RyGlob {
    pub(crate) fn from_pattern(pattern: String, options: GlobOptions) -> PyResult<Self> {
        if pattern.starts_with('!') {
            return py_value_err!(
                "negation is not allowed; use `Globster` for negative pattern(s)"
            );
        }
        if pattern.is_empty() {
            return py_value_err!("empty pattern");
        }
        let glob = options.build(&pattern);
        match glob {
            Ok(glob) => {
                let matcher = glob.compile_matcher();
                Ok(Self {
                    pattern,
                    glob,
                    matcher,
                    options,
                })
            }
            Err(e) => Err(PyValueError::new_err(e.to_string())),
        }
    }
}

impl std::fmt::Display for RyGlob {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Glob({}", PyStrRepr::new(&self.pattern))?;
        if self.options.is_case_insensitive() {
            write!(f, ", case_insensitive=True")?;
        }
        if self.options.is_literal_separator() {
            write!(f, ", literal_separator=True")?;
        }
        if self.options.is_backslash_escape() != DEFAULT_BACKSLASH_ESCAPE {
            write!(
                f,
                ", backslash_escape={}",
                if self.options.is_backslash_escape() {
                    "True"
                } else {
                    "False"
                }
            )?;
        }
        write!(f, ")")
    }
}
