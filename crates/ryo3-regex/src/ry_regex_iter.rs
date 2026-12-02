use pyo3::prelude::*;
use pyo3::types::PyString;
use regex::Regex;
use ryo3_core::sync::RyMutex;

use crate::RyRegex;
use crate::ry_regex_match::{MatchSpan, RyRegexMatch};

// `regex::Matches` borrows the haystack, which sucks bc it means that
// it cannot be directly wrapped... SOOOOOOOOO
// this is a cursor impl that does roughly the same thing but without borrowing the haystack. it does this via `find_at` and skipping empty matches at the same position.
#[derive(Debug)]
struct Cursor {
    at: usize,
    last_end: Option<usize>,
    // char count up to `last_end`
    chars: usize,
    // ascii => byte offsets are char offsets
    ascii: bool,
}

impl Cursor {
    fn next(&mut self, re: &Regex, s: &str) -> Option<MatchSpan> {
        loop {
            if self.at > s.len() {
                return None;
            }
            let Some(m) = re.find_at(s, self.at) else {
                self.at = s.len() + 1;
                return None;
            };
            if m.is_empty() && self.last_end == Some(m.end()) {
                self.at += 1;
                continue;
            }
            let (start, end) = if self.ascii {
                (m.start(), m.end())
            } else {
                let prev = self.last_end.unwrap_or(0);
                let start = self.chars + s[prev..m.start()].chars().count();
                (start, start + m.as_str().chars().count())
            };
            self.at = m.end();
            self.last_end = Some(m.end());
            self.chars = end;
            return Some(MatchSpan {
                byte_start: m.start(),
                byte_end: m.end(),
                start,
                end,
            });
        }
    }
}

// `regex::Matches` as a pyclass ~ yields `RegexMatch`
#[pyclass(name = "RegexMatches", frozen, immutable_type)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
pub struct RyRegexMatches {
    // py regex obj not `Regex::clone()` ~ a clone gets its own cache pool and
    // its first search allocs a new cache (~6us)
    re: Py<RyRegex>,
    haystack: Py<PyString>,
    cursor: RyMutex<Cursor, false>,
}

impl RyRegexMatches {
    pub(crate) fn new(re: &Bound<'_, RyRegex>, haystack: &Bound<'_, PyString>) -> PyResult<Self> {
        let s = haystack.to_str()?;
        Ok(Self {
            re: re.clone().unbind(),
            haystack: haystack.clone().unbind(),
            cursor: RyMutex::new(Cursor {
                at: 0,
                last_end: None,
                chars: 0,
                // py len is O(1) so this is a free ascii check
                ascii: haystack.len()? == s.len(),
            }),
        })
    }

    fn to_match(&self, py: Python<'_>, span: MatchSpan) -> RyRegexMatch {
        RyRegexMatch {
            haystack: self.haystack.clone_ref(py),
            span,
        }
    }
}

#[pymethods]
impl RyRegexMatches {
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    fn __next__(&self, py: Python<'_>) -> PyResult<Option<RyRegexMatch>> {
        let s = self.haystack.bind(py).to_str()?;
        let span = self.cursor.py_lock().next(&self.re.get().re, s);
        Ok(span.map(|sp| self.to_match(py, sp)))
    }

    fn next(&self, py: Python<'_>) -> PyResult<Option<RyRegexMatch>> {
        self.__next__(py)
    }

    #[pyo3(signature = (n = 1, /))]
    fn take(&self, py: Python<'_>, n: usize) -> PyResult<Vec<RyRegexMatch>> {
        let s = self.haystack.bind(py).to_str()?;
        let re = &self.re.get().re;
        let mut cursor = self.cursor.py_lock();
        let mut matches = vec![];
        while matches.len() < n {
            let Some(span) = cursor.next(re, s) else {
                break;
            };
            matches.push(self.to_match(py, span));
        }
        Ok(matches)
    }

    fn collect(&self, py: Python<'_>) -> PyResult<Vec<RyRegexMatch>> {
        self.take(py, usize::MAX)
    }
}
