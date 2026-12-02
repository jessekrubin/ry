use std::borrow;
use std::hash::{Hash, Hasher};

use pyo3::IntoPyObjectExt;
use pyo3::prelude::*;
use pyo3::types::PyString;
use regex::Regex;

use crate::errors::map_regex_error;
use crate::py_regex_options::PyRegexOptions;

#[pyclass(name = "Regex", frozen, immutable_type, eq)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
#[derive(Clone, Debug)]
pub struct RyRegex {
    pub(crate) re: Regex,
    pub(crate) options: PyRegexOptions,
}

impl PartialEq for RyRegex {
    fn eq(&self, other: &Self) -> bool {
        self.re.as_str() == other.re.as_str() && self.options == other.options
    }
}

impl TryFrom<&str> for RyRegex {
    type Error = PyErr;

    fn try_from(s: &str) -> Result<Self, Self::Error> {
        Regex::new(s)
            .map(|re| Self {
                re,
                options: PyRegexOptions::default(),
            })
            .map_err(map_regex_error)
    }
}

// impl From<Regex> for RyRegex {
//     fn from(re: Regex) -> Self {
//         Self { re, options: None }
//     }
// }

#[pymethods]
impl RyRegex {
    #[new]
    #[pyo3(signature = (
        pattern,
        *,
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
        pattern: &str,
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
        // let line_terminator_u8: u8 = get_line_terminator_u8(line_terminator)?;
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

        let re = options.build_pattern(pattern)?;
        Ok(Self { re, options })
    }

    fn __getnewargs_ex__<'py>(
        &self,
        py: Python<'py>,
    ) -> PyResult<Bound<'py, pyo3::types::PyTuple>> {
        let kwargs = self.options.as_pydict(py)?.into_bound_py_any(py)?;

        let args = pyo3::types::PyTuple::new(py, [self.re.as_str().into_bound_py_any(py)?])?;
        pyo3::types::PyTuple::new(py, &[args.into_bound_py_any(py)?, kwargs])
    }

    fn __repr__(&self) -> String {
        format!("{self}")
    }

    // same fields as `eq`
    fn __hash__(&self) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        self.re.as_str().hash(&mut hasher);
        self.options.hash(&mut hasher);
        hasher.finish()
    }

    /// Returns true if and only if there is a match for the regex anywhere in the haystack given.
    ///
    /// It is recommended to use this method if all you need to do is test
    /// whether a match exists, since the underlying matching engine may be
    /// able to do less work.
    fn is_match(&self, haystack: &str) -> bool {
        self.re.is_match(haystack)
    }

    /// Returns true if and only if there is a match for the regex anywhere in the haystack given.
    ///
    /// It is recommended to use this method if all you need to do is test
    /// whether a match exists, since the underlying matching engine may be
    /// able to do less work.
    fn test(&self, haystack: &str) -> bool {
        self.re.is_match(haystack)
    }

    fn find(&self, haystack: &Bound<'_, PyString>) -> PyResult<Option<(usize, usize)>> {
        let s = haystack.to_str()?;
        let Some(m) = self.re.find(s) else {
            return Ok(None);
        };
        // python len is O(1); if it equals the utf8 len the str is ascii and
        // byte offsets are already str indices
        if haystack.len()? == s.len() {
            return Ok(Some((m.start(), m.end())));
        }
        let start = s[..m.start()].chars().count();
        Ok(Some((start, start + m.as_str().chars().count())))
    }

    fn find_all(&self, haystack: &Bound<'_, PyString>) -> PyResult<Vec<(usize, usize)>> {
        let s = haystack.to_str()?;
        if haystack.len()? == s.len() {
            return Ok(self.re.find_iter(s).map(|m| (m.start(), m.end())).collect());
        }
        // non-ascii: count chars between matches so it's one pass total
        let mut byte_pos = 0;
        let mut char_pos = 0;
        Ok(self
            .re
            .find_iter(s)
            .map(|m| {
                let start = char_pos + s[byte_pos..m.start()].chars().count();
                let end = start + m.as_str().chars().count();
                byte_pos = m.end();
                char_pos = end;
                (start, end)
            })
            .collect())
    }

    // DEPRECATED ~ remove in v0.0.114 (`re.findall` returns strs which is confusing af)
    #[pyo3(warn(
        message = "`Regex.findall` is deprecated; use `Regex.find_all` instead [removal: v0.0.114]",
        category = pyo3::exceptions::PyDeprecationWarning
    ))]
    fn findall(&self, haystack: &Bound<'_, PyString>) -> PyResult<Vec<(usize, usize)>> {
        self.find_all(haystack)
    }

    fn replace<'py>(&self, haystack: &'py str, replacement: &str) -> borrow::Cow<'py, str> {
        self.re.replace(haystack, replacement)
    }

    fn replace_all<'py>(&self, haystack: &'py str, replacement: &str) -> borrow::Cow<'py, str> {
        self.re.replace_all(haystack, replacement)
    }

    fn split<'py>(&self, haystack: &'py str) -> Vec<&'py str> {
        self.re.split(haystack).collect()
    }

    fn splitn<'py>(&self, haystack: &'py str, n: usize) -> Vec<&'py str> {
        self.re.splitn(haystack, n).collect()
    }
}

impl borrow::Borrow<Regex> for RyRegex {
    fn borrow(&self) -> &Regex {
        &self.re
    }
}

impl std::fmt::Display for RyRegex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Regex(r'{}'", self.re.as_str())?;
        self.options.write_regex_kwargs(f)?;
        write!(f, ")")
    }
}
