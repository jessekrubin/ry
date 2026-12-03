use std::borrow::Cow;

use pyo3::BoundObject;
use pyo3::prelude::*;
use ryo3_core::macros::{py_value_err, py_value_error, pytodo};
use ryo3_core::repr::PyStrRepr;
use ryo3_std::time::RyDuration;

use crate::PyCookieSameSite;
use crate::types::PyCookieExpiration;

#[pyclass(name = "Cookie", frozen, immutable_type, eq)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
pub struct RyCookie(pub(crate) ::cookie::Cookie<'static>);

impl RyCookie {
    pub fn parse_cookie<'c, S>(s: S) -> Result<Self, cookie::ParseError>
    where
        S: Into<Cow<'c, str>>,
    {
        ::cookie::Cookie::parse(s).map(|c| Self(c.into_owned()))
    }
}

impl PartialEq for RyCookie {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl From<::cookie::Cookie<'static>> for RyCookie {
    fn from(value: ::cookie::Cookie<'static>) -> Self {
        Self(value)
    }
}

#[pymethods]
impl RyCookie {
    #[new]
    #[pyo3(signature = (
        name,
        value,
        *,
        domain = None,
        expires = None,
        http_only = None,
        max_age = None,
        partitioned = None,
        path = None,
        permanent = false,
        removal = false,
        same_site = None,
        secure = None,
    ))]
    #[expect(clippy::too_many_arguments, reason = "python kwargs")]
    fn py_new(
        name: String,
        value: String,
        domain: Option<String>,
        expires: Option<i64>,
        http_only: Option<bool>,
        max_age: Option<&RyDuration>,
        partitioned: Option<bool>,
        path: Option<String>,
        permanent: bool,
        removal: bool,
        same_site: Option<PyCookieSameSite>,
        secure: Option<bool>,
    ) -> PyResult<Self> {
        let mut cb = cookie::Cookie::build((name, value));

        if let Some(domain) = domain {
            cb = cb.domain(domain);
        }
        if let Some(_expires) = expires {
            pytodo!("handle expires input");
        }

        if let Some(http_only) = http_only {
            cb = cb.http_only(http_only);
        }

        if let Some(max_age) = max_age {
            let ma = (*max_age.inner())
                .try_into()
                .map_err(|e| py_value_error!("invalid max_age duration: {e}"))?;

            cb = cb.max_age(ma);
        }

        if let Some(partitioned) = partitioned {
            cb = cb.partitioned(partitioned);
        }

        if let Some(path) = path {
            cb = cb.path(path);
        }

        if permanent {
            cb = cb.permanent();
        }

        if removal {
            cb = cb.removal();
        }

        if let Some(same_site) = same_site {
            cb = cb.same_site(same_site.into());
        }

        if let Some(secure) = secure {
            cb = cb.secure(secure);
        }

        Ok(Self(cb.into()))
    }

    // ------------------------------------------------------------------------
    // STATIC "CLASS" METHODS (aka "constructors")
    // ------------------------------------------------------------------------
    #[staticmethod]
    #[pyo3(signature = (s, /))]
    fn from_str(s: &str) -> PyResult<Self> {
        use ryo3_core::PyFromStr;
        Self::py_from_str(s)
    }

    #[staticmethod]
    #[pyo3(signature = (value, /))]
    fn parse(value: ryo3_core::PyParseArg<Self>) -> Self {
        value.into_inner()
    }

    #[staticmethod]
    #[pyo3(signature = (s, /))]
    fn parse_encoded(s: &str) -> PyResult<Self> {
        match cookie::Cookie::parse_encoded(s) {
            Ok(c) => Ok(Self(c.into_owned())),
            Err(e) => py_value_err!("failed to parse cookie: {e}"),
        }
    }

    #[staticmethod]
    fn from_any<'py>(value: &Bound<'py, PyAny>) -> PyResult<Bound<'py, Self>> {
        let py = value.py();
        if let Ok(cookie) = value.cast_exact::<Self>() {
            Ok(cookie.as_borrowed().into_bound())
        } else {
            value
                .extract::<ryo3_core::PyParseArg<Self>>()
                .map(|arg| arg.into_inner().into_pyobject(py))?
        }
    }

    // ------------------------------------------------------------------------
    // STR/REPR/FORMAT
    // ------------------------------------------------------------------------
    fn __str__(&self) -> String {
        self.py_to_string()
    }

    #[pyo3(name = "to_string")]
    fn py_to_string(&self) -> String {
        self.0.to_string()
    }

    fn __repr__(&self) -> String {
        format!("{self}")
    }

    fn encoded(&self) -> String {
        self.0.encoded().to_string()
    }

    fn stripped(&self) -> String {
        self.0.stripped().to_string()
    }

    fn encoded_stripped(&self) -> String {
        self.0.encoded().stripped().to_string()
    }

    fn stripped_encoded(&self) -> String {
        self.0.stripped().encoded().to_string()
    }

    fn __hash__(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::hash::DefaultHasher::new();
        self.0.to_string().hash(&mut hasher);
        hasher.finish()
    }

    // ------------------------------------------------------------------------
    // GETTERS
    // ------------------------------------------------------------------------

    /// Return the name of the cookie
    #[getter]
    fn name(&self) -> &str {
        self.0.name()
    }

    /// Return the value of the cookie
    #[getter]
    fn value(&self) -> &str {
        self.0.value()
    }

    /// Return the value with surrounding double-quotes trimmed.
    #[getter]
    fn value_trimmed(&self) -> &str {
        self.0.value_trimmed()
    }

    /// Return tuple of (name, value)
    #[getter]
    fn name_value(&self) -> (&str, &str) {
        self.0.name_value()
    }

    /// Return tuple of (name, value with surrounding double-quotes trimmed)
    #[getter]
    fn name_value_trimmed(&self) -> (&str, &str) {
        self.0.name_value_trimmed()
    }

    /// Return the domain of the cookie | None
    #[getter]
    fn domain(&self) -> Option<&str> {
        self.0.domain()
    }

    /// Return the expires of the cookie | None
    #[getter]
    fn expires(&self) -> Option<PyCookieExpiration> {
        self.0.expires().map(PyCookieExpiration::from)
    }

    // TODO pydatetime conversion?
    // ```rust
    // #[getter]
    // fn expires_pydatetime(&self, py: Python<'_>) -> PyResult<Option<PyCookieExpiration>> {
    //     let expires = self.0.expires();
    //     if let Some(expires) = expires {
    //         let py_dt = PyCookieExpiration::offsetdatetime2pydatetime(self, py, expires)?;
    //         Ok(Some(PyCookieExpiration::from(expires)))
    //     } else {
    //         Ok(None)
    //     }
    // }
    // ```

    /// Return the `http_only` of the cookie | None
    #[getter]
    fn http_only(&self) -> Option<bool> {
        self.0.http_only()
    }

    /// Return the `max_age` of the cookie as Duration | None
    #[getter]
    fn max_age(&self) -> Option<RyDuration> {
        self.0.max_age().map(|d| d.unsigned_abs().into())
    }

    /// Return the partitioned of the cookie | None
    #[getter]
    fn partitioned(&self) -> Option<bool> {
        self.0.partitioned()
    }

    /// Return the path of the cookie | None
    #[getter]
    fn path(&self) -> Option<&str> {
        self.0.path()
    }

    /// Return the `same_site` of the cookie 'Lax' | 'Strict' | 'None' | None
    #[getter]
    fn same_site(&self) -> Option<PyCookieSameSite> {
        self.0.same_site().map(PyCookieSameSite::from)
    }

    /// Return the secure of the cookie | None
    #[getter]
    fn secure(&self) -> Option<bool> {
        self.0.secure()
    }

    // ========================================================================
    // PYDANTIC
    // ========================================================================
    #[cfg(feature = "pydantic")]
    #[staticmethod]
    #[pyo3(name = "_pydantic_validate")]
    fn py_pydantic_validate<'py>(value: &Bound<'py, PyAny>) -> PyResult<Bound<'py, Self>> {
        Self::from_any(value).map_err(|e| py_value_error!("Cookie validation error: {e}"))
    }

    #[cfg(feature = "pydantic")]
    #[classmethod]
    fn __get_pydantic_core_schema__<'py>(
        cls: &Bound<'py, ::pyo3::types::PyType>,
        source: &Bound<'py, PyAny>,
        handler: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        use ryo3_pydantic::GetPydanticCoreSchemaCls;
        Self::get_pydantic_core_schema(cls, source, handler)
    }
}

impl std::fmt::Display for RyCookie {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = PyStrRepr::new(self.0.name());
        let value = PyStrRepr::new(self.0.value());
        write!(f, "Cookie({name}, {value}")?;
        // this is the kw ordering...
        // expires = None,
        // http_only = None,
        // max_age = None,
        // partitioned = None,
        // path = None,
        // permanent = false,
        // removal = false,
        // same_site = None,
        // secure = None,
        if let Some(domain) = self.0.domain() {
            write!(f, ", domain={}", PyStrRepr::new(domain))?;
        }

        if let Some(expires) = self.0.expires() {
            write!(f, ", expires={expires:?}")?;
        }

        if let Some(http_only) = self.0.http_only() {
            if http_only {
                write!(f, ", http_only=True")?;
            } else {
                write!(f, ", http_only=False")?;
            }
        }

        if let Some(max_age) = self.max_age() {
            write!(f, ", max_age={max_age}")?;
        }

        if let Some(partitioned) = self.0.partitioned() {
            if partitioned {
                write!(f, ", partitioned=True")?;
            } else {
                write!(f, ", partitioned=False")?;
            }
        }

        if let Some(path) = self.0.path() {
            write!(f, ", path={}", PyStrRepr::new(path))?;
        }

        if let Some(same_site) = self.0.same_site() {
            let s = match same_site {
                cookie::SameSite::Lax => "Lax",
                cookie::SameSite::Strict => "Strict",
                cookie::SameSite::None => "None",
            };
            write!(f, ", same_site=\"{s}\"")?;
        }
        if let Some(secure) = self.0.secure() {
            if secure {
                write!(f, ", secure=True")?;
            } else {
                write!(f, ", secure=False")?;
            }
        }
        write!(f, ")")
    }
}

impl std::str::FromStr for RyCookie {
    type Err = cookie::ParseError;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let c = cookie::Cookie::parse(s)?;
        Ok(Self(c.into_owned()))
    }
}

#[cfg(feature = "pydantic")]
impl ryo3_pydantic::GetPydanticCoreSchemaCls for RyCookie {
    fn get_pydantic_core_schema<'py>(
        cls: &Bound<'py, pyo3::types::PyType>,
        source: &Bound<'py, PyAny>,
        _handler: &Bound<'py, PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        use pyo3::types::PyDict;
        use ryo3_pydantic::interns;

        let py = source.py();
        let core_schema = ryo3_pydantic::core_schema(py)?;
        let schema = core_schema.call_method(interns::str_schema(py), (), None)?;
        let validation_fn = cls.getattr(interns::_pydantic_validate(py))?;
        let string_serialization_schema =
            core_schema.call_method(interns::to_string_ser_schema(py), (), None)?;
        let plain_validator_kwargs = PyDict::new(py);
        plain_validator_kwargs.set_item("json_schema_input_schema", &schema)?;
        plain_validator_kwargs
            .set_item(interns::serialization(py), &string_serialization_schema)?;
        core_schema.call_method(
            interns::no_info_plain_validator_function(py),
            (&validation_fn,),
            Some(&plain_validator_kwargs),
        )
    }
}
