//! http python conversions
use std::convert::Infallible;

use http::HeaderMap;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyInt, PyList, PyMapping, PyString};
use pyo3::{BoundObject, IntoPyObjectExt};
use ryo3_core::macros::{py_type_err, py_value_err, py_value_error};

use crate::http_types::{
    PyHttpHeaderMapRef, PyHttpHeaderName, PyHttpHeaderValue, PyHttpHeaderValueRef,
    PyHttpHeaderValues, PyHttpMethod, PyHttpVersion,
};
use crate::{PyHttpHeaderMap, PyHttpHeaderNameRef};

impl<'py> IntoPyObject<'py> for &PyHttpMethod {
    type Target = PyString;
    type Output = Borrowed<'py, 'py, Self::Target>;
    type Error = PyErr;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let s = match self.0 {
            http::Method::GET => Ok(pyo3::intern!(py, "GET")),
            http::Method::POST => Ok(pyo3::intern!(py, "POST")),
            http::Method::PUT => Ok(pyo3::intern!(py, "PUT")),
            http::Method::DELETE => Ok(pyo3::intern!(py, "DELETE")),
            http::Method::HEAD => Ok(pyo3::intern!(py, "HEAD")),
            http::Method::OPTIONS => Ok(pyo3::intern!(py, "OPTIONS")),
            http::Method::CONNECT => Ok(pyo3::intern!(py, "CONNECT")),
            http::Method::PATCH => Ok(pyo3::intern!(py, "PATCH")),
            http::Method::TRACE => Ok(pyo3::intern!(py, "TRACE")),
            http::Method::QUERY => Ok(pyo3::intern!(py, "QUERY")),
            _ => py_value_err!("UNSUPPORTED HTTP METHOD"),
        }?;
        let b = s.as_borrowed();
        Ok(b)
    }
}

impl<'py> IntoPyObject<'py> for PyHttpMethod {
    type Target = PyString;
    type Output = Borrowed<'py, 'py, Self::Target>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (&self).into_pyobject(py)
    }
}

const HTTP_METHOD_STRINGS: &str = "'GET'/'get', 'POST'/'post', 'PUT'/'put', 'DELETE'/'delete', 'HEAD'/'head', 'OPTIONS'/'options', 'CONNECT'/'connect', 'PATCH'/'patch', 'TRACE'/'trace', 'QUERY'/'query'";

impl<'py> FromPyObject<'_, 'py> for PyHttpMethod {
    type Error = pyo3::PyErr;

    fn extract(obj: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
        if let Ok(s) = obj.extract::<&str>() {
            match s {
                "GET" | "get" => Ok(Self::GET),
                "POST" | "post" => Ok(Self::POST),
                "PUT" | "put" => Ok(Self::PUT),
                "DELETE" | "delete" => Ok(Self::DELETE),
                "HEAD" | "head" => Ok(Self::HEAD),
                "OPTIONS" | "options" => Ok(Self::OPTIONS),
                "CONNECT" | "connect" => Ok(Self::CONNECT),
                "PATCH" | "patch" => Ok(Self::PATCH),
                "TRACE" | "trace" => Ok(Self::TRACE),
                "QUERY" | "query" => Ok(Self::QUERY),
                _ => py_value_err!("Invalid HTTP method: {s} (options: {HTTP_METHOD_STRINGS})"),
            }
        } else {
            py_type_err!("Invalid method: (options: {HTTP_METHOD_STRINGS})")
        }
    }
}

// ============================================================================
// HTTP VERSION
// ============================================================================
impl<'py> IntoPyObject<'py> for &PyHttpVersion {
    type Target = PyString;
    type Output = Borrowed<'py, 'py, Self::Target>;
    type Error = Infallible;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let s = match self.0 {
            http::Version::HTTP_09 => pyo3::intern!(py, "HTTP/0.9"),
            http::Version::HTTP_10 => pyo3::intern!(py, "HTTP/1.0"),
            http::Version::HTTP_11 => pyo3::intern!(py, "HTTP/1.1"),
            http::Version::HTTP_2 => pyo3::intern!(py, "HTTP/2"),
            http::Version::HTTP_3 => pyo3::intern!(py, "HTTP/3"),
            _ => unreachable!(),
        };
        Ok(s.as_borrowed())
    }
}

impl<'py> IntoPyObject<'py> for PyHttpVersion {
    type Target = PyString;
    type Output = Borrowed<'py, 'py, Self::Target>;
    type Error = Infallible;

    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (&self).into_pyobject(py)
    }
}

const HTTP_VERSION_STRING: &str = "Invalid HTTP version (options: 'HTTP/0.9'|'0.9', 'HTTP/1.0'|'HTTP/1'|'1.0'|'1', 'HTTP/1.1'|'1.1', 'HTTP/2.0'|'HTTP/2'|'2.0'|'2'|'2.2', 'HTTP/3.0'|'HTTP/3'|'3.0'|'3')";

impl<'py> FromPyObject<'_, 'py> for PyHttpVersion {
    type Error = pyo3::PyErr;
    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
        use ryo3_core::PyCastExactOpt;
        if let Some(s) = ob.cast_exact_opt::<PyString>() {
            let s = s.to_str()?;
            match s {
                "HTTP/0.9" | "0.9" => Ok(Self::HTTP_09),
                "HTTP/1.0" | "HTTP/1" | "1.0" | "1" => Ok(Self::HTTP_10),
                "HTTP/1.1" | "1.1" => Ok(Self::HTTP_11),
                "HTTP/2.0" | "HTTP/2" | "2.0" | "2" => Ok(Self::HTTP_2),
                "HTTP/3" | "HTTP/3.0" | "3.0" | "3" => Ok(Self::HTTP_3),
                _ => py_value_err!(HTTP_VERSION_STRING),
            }
        } else if let Some(i) = ob.cast_exact_opt::<PyInt>() {
            use ryo3_core::PyIntRead;
            match i.read_u8() {
                Some(0) => Ok(Self::HTTP_09),
                Some(10) => Ok(Self::HTTP_10),
                Some(1 | 11) => Ok(Self::HTTP_11),
                Some(2 | 20) => Ok(Self::HTTP_2),
                Some(3 | 30) => Ok(Self::HTTP_3),
                _ => py_value_err!(
                    "Invalid HTTP version int (options: 0 => HTTP/0.0, 1 | 10 => HTTP/1.0, 11 => HTTP/1.1, 2 | 20 => HTTP/2.0, 3 | 30 => HTTP/3.0)"
                ),
            }
        } else {
            py_type_err!(HTTP_VERSION_STRING)
        }
    }
}
// ============================================================================
// HttpHeaderName
// ============================================================================
macro_rules! impl_header_name_to_pystring_interned {
    ($(($hdr:ident, $val:expr)),* $(,)?) => {
        pub(crate) fn header_name_to_pystring_maybe<'py>(
            py: Python<'py>,
            name: &http::HeaderName,
        ) -> Option<&'py Bound<'py, PyString>> {
            match name {
                $( &http::header::$hdr => Some(pyo3::intern!(py, $val)), )*
                _ => None
            }
        }
    };
}

// now invoke it with *only* CONTENT_TYPE, etc.
impl_header_name_to_pystring_interned! {
    (ACCEPT, "accept"),
    (ACCEPT_CHARSET, "accept-charset"),
    (ACCEPT_ENCODING, "accept-encoding"),
    (ACCEPT_LANGUAGE, "accept-language"),
    (ACCEPT_RANGES, "accept-ranges"),
    (ACCESS_CONTROL_ALLOW_CREDENTIALS, "access-control-allow-credentials"),
    (ACCESS_CONTROL_ALLOW_HEADERS, "access-control-allow-headers"),
    (ACCESS_CONTROL_ALLOW_METHODS, "access-control-allow-methods"),
    (ACCESS_CONTROL_ALLOW_ORIGIN, "access-control-allow-origin"),
    (ACCESS_CONTROL_EXPOSE_HEADERS, "access-control-expose-headers"),
    (ACCESS_CONTROL_MAX_AGE, "access-control-max-age"),
    (ACCESS_CONTROL_REQUEST_HEADERS, "access-control-request-headers"),
    (ACCESS_CONTROL_REQUEST_METHOD, "access-control-request-method"),
    (AGE, "age"),
    (ALLOW, "allow"),
    (ALT_SVC, "alt-svc"),
    (AUTHORIZATION, "authorization"),
    (CACHE_CONTROL, "cache-control"),
    (CACHE_STATUS, "cache-status"),
    (CDN_CACHE_CONTROL, "cdn-cache-control"),
    (CONNECTION, "connection"),
    (CONTENT_DISPOSITION, "content-disposition"),
    (CONTENT_ENCODING, "content-encoding"),
    (CONTENT_LANGUAGE, "content-language"),
    (CONTENT_LENGTH, "content-length"),
    (CONTENT_LOCATION, "content-location"),
    (CONTENT_RANGE, "content-range"),
    (CONTENT_SECURITY_POLICY, "content-security-policy"),
    (CONTENT_SECURITY_POLICY_REPORT_ONLY, "content-security-policy-report-only"),
    (CONTENT_TYPE, "content-type"),
    (COOKIE, "cookie"),
    (DNT, "dnt"),
    (DATE, "date"),
    (ETAG, "etag"),
    (EXPECT, "expect"),
    (EXPIRES, "expires"),
    (FORWARDED, "forwarded"),
    (FROM, "from"),
    (HOST, "host"),
    (IF_MATCH, "if-match"),
    (IF_MODIFIED_SINCE, "if-modified-since"),
    (IF_NONE_MATCH, "if-none-match"),
    (IF_RANGE, "if-range"),
    (IF_UNMODIFIED_SINCE, "if-unmodified-since"),
    (LAST_MODIFIED, "last-modified"),
    (LINK, "link"),
    (LOCATION, "location"),
    (MAX_FORWARDS, "max-forwards"),
    (ORIGIN, "origin"),
    (PRAGMA, "pragma"),
    (PROXY_AUTHENTICATE, "proxy-authenticate"),
    (PROXY_AUTHORIZATION, "proxy-authorization"),
    (PUBLIC_KEY_PINS, "public-key-pins"),
    (PUBLIC_KEY_PINS_REPORT_ONLY, "public-key-pins-report-only"),
    (RANGE, "range"),
    (REFERER, "referer"),
    (REFERRER_POLICY, "referrer-policy"),
    (REFRESH, "refresh"),
    (RETRY_AFTER, "retry-after"),
    (SEC_WEBSOCKET_ACCEPT, "sec-websocket-accept"),
    (SEC_WEBSOCKET_EXTENSIONS, "sec-websocket-extensions"),
    (SEC_WEBSOCKET_KEY, "sec-websocket-key"),
    (SEC_WEBSOCKET_PROTOCOL, "sec-websocket-protocol"),
    (SEC_WEBSOCKET_VERSION, "sec-websocket-version"),
    (SERVER, "server"),
    (SET_COOKIE, "set-cookie"),
    (STRICT_TRANSPORT_SECURITY, "strict-transport-security"),
    (TE, "te"),
    (TRAILER, "trailer"),
    (TRANSFER_ENCODING, "transfer-encoding"),
    (USER_AGENT, "user-agent"),
    (UPGRADE, "upgrade"),
    (UPGRADE_INSECURE_REQUESTS, "upgrade-insecure-requests"),
    (VARY, "vary"),
    (VIA, "via"),
    (WARNING, "warning"),
    (WWW_AUTHENTICATE, "www-authenticate"),
    (X_CONTENT_TYPE_OPTIONS, "x-content-type-options"),
    (X_DNS_PREFETCH_CONTROL, "x-dns-prefetch-control"),
    (X_FRAME_OPTIONS, "x-frame-options"),
    (X_XSS_PROTECTION, "x-xss-protection"),
}

pub(crate) fn header_name_to_pystring<'py>(
    py: Python<'py>,
    name: &http::HeaderName,
) -> Bound<'py, PyString> {
    header_name_to_pystring_maybe(py, name).map_or_else(
        || PyString::new(py, name.as_str()).as_borrowed().into_bound(),
        |s| s.as_borrowed().into_bound(),
    )
}

impl<'py> IntoPyObject<'py> for &PyHttpHeaderName {
    type Target = PyString;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        Ok(header_name_to_pystring(py, &self.0))
    }
}

impl<'py> IntoPyObject<'py> for PyHttpHeaderName {
    type Target = PyString;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (&self).into_pyobject(py)
    }
}

impl<'py> FromPyObject<'_, 'py> for PyHttpHeaderName {
    type Error = pyo3::PyErr;
    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::{PyCastExactOpt, PyCastOpt};
        if let Some(s) = ob.cast_exact_opt::<PyString>() {
            let s = s.extract::<&str>()?;
            http::HeaderName::from_bytes(s.as_bytes())
                .map(PyHttpHeaderName)
                .map_err(|e| py_value_error!("invalid-header-name: {e}"))
        } else if let Some(pyb) = ob.cast_opt::<PyBytes>() {
            let s = pyb.as_bytes();
            http::HeaderName::from_bytes(s)
                .map(PyHttpHeaderName)
                .map_err(|e| py_value_error!("invalid-header-name: {e}"))
        } else {
            py_type_err!("invalid-header-name")
        }
    }
}

impl<'py> IntoPyObject<'py> for &PyHttpHeaderNameRef<'_> {
    type Target = PyString;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        Ok(header_name_to_pystring(py, self.0))
    }
}

impl<'py> IntoPyObject<'py> for PyHttpHeaderNameRef<'_> {
    type Target = PyString;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        Ok(header_name_to_pystring(py, self.0))
    }
}

// ============================================================================
// HttpHeaderValue
// ============================================================================

impl<'py> IntoPyObject<'py> for &PyHttpHeaderValueRef<'_> {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        if let Ok(s) = self.0.to_str() {
            // WENODIS: the header value ref IS "visible-ascii" so we
            // can safely ascii-string-ify it (according to their docs)
            #[expect(unsafe_code)]
            unsafe {
                Ok(ryo3_core::pystring_fast_new_ascii(py, s).into_any())
            }
        } else {
            // non-ascii ~ always a str (utf-8 or else latin-1)
            Ok(PyString::new(py, &self.decode()).into_any())
        }
    }
}

impl<'py> IntoPyObject<'py> for PyHttpHeaderValueRef<'_> {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (&self).into_pyobject(py)
    }
}

impl<'py> IntoPyObject<'py> for &PyHttpHeaderValue {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        PyHttpHeaderValueRef::from(&self.0).into_pyobject(py)
    }
}

impl<'py> IntoPyObject<'py> for PyHttpHeaderValue {
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        (&self).into_pyobject(py)
    }
}

impl<'py> FromPyObject<'_, 'py> for PyHttpHeaderValue {
    type Error = pyo3::PyErr;
    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::PyCastOpt;
        if let Some(pyb) = ob.cast_opt::<PyBytes>() {
            Self::try_from(pyb.as_bytes()).map_err(|e| py_value_error!("invalid-header-value: {e}"))
        } else if let Some(s) = ob.cast_opt::<PyString>() {
            s.to_str()?
                .parse::<Self>()
                .map_err(|e| py_value_error!("invalid-header-value: {e}"))
        } else {
            py_type_err!("invalid-header-value")
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for PyHttpHeaderMap {
    type Error = PyErr;
    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> PyResult<Self> {
        use ryo3_core::PyCastOpt;
        if let Some(d) = ob.cast_opt::<PyDict>() {
            Self::try_from_py_items(d.len(), d.iter().map(Ok))
        } else if let Some(m) = ob.cast_opt::<PyMapping>() {
            let items = m.items()?;
            Self::try_from_py_items(items.len(), items.iter().map(|kv| kv.extract()))
        } else {
            py_type_err!("expected Headers or Mapping[str, str | bytes | list[str | bytes]]")
        }
    }
}

impl PyHttpHeaderMap {
    fn try_from_py_items<'py>(
        len: usize,
        items: impl Iterator<Item = PyResult<(Bound<'py, PyAny>, Bound<'py, PyAny>)>>,
    ) -> PyResult<Self> {
        let mut hm: HeaderMap = HeaderMap::with_capacity(len);
        for kv in items {
            let (k, v) = kv?;
            let name = k.extract::<PyHttpHeaderName>()?.0;
            if v.is_instance_of::<PyString>() || v.is_instance_of::<PyBytes>() {
                let hv = v.extract::<PyHttpHeaderValue>()?.0;
                hm.try_insert(name, hv)
                    .map_err(|_e| py_value_error!("max-size-reached"))?;
            } else {
                let values = v.extract::<Vec<PyHttpHeaderValue>>()?;
                let mut values = values.into_iter();
                match values.next() {
                    Some(first) => {
                        hm.try_insert(&name, first.0)
                            .map_err(|_e| py_value_error!("max-size-reached"))?;
                        for hv in values {
                            hm.try_append(&name, hv.0)
                                .map_err(|_e| py_value_error!("max-size-reached"))?;
                        }
                    }
                    None => {
                        hm.remove(&name);
                    }
                }
            }
        }
        Ok(Self::from(hm))
    }
}

impl<'py> IntoPyObject<'py> for PyHttpHeaderValueRef<'_, true> {
    type Target = PyBytes;
    type Output = Bound<'py, Self::Target>;
    type Error = Infallible;
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        Ok(PyBytes::new(py, self.0.as_bytes()))
    }
}

impl<'a, 'py, const BYTES: bool> IntoPyObject<'py> for PyHttpHeaderValues<'a, BYTES>
where
    PyHttpHeaderValueRef<'a, BYTES>: IntoPyObject<'py>,
{
    type Target = PyAny;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        match self.ready2mingle() {
            Some(v) => v.into_bound_py_any(py),
            None => Ok(PyList::new(py, self.iter())?.into_any()),
        }
    }
}

impl<'a, 'py, const BYTES: bool> IntoPyObject<'py> for PyHttpHeaderMapRef<'a, BYTES>
where
    PyHttpHeaderValueRef<'a, BYTES>: IntoPyObject<'py>,
{
    type Target = PyDict;
    type Output = Bound<'py, Self::Target>;
    type Error = PyErr;
    #[inline]
    fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
        let map = self.0;
        let d = PyDict::new(py);

        if map.is_empty() {
            return Ok(d.into_bound());
        }

        if map.len() == map.keys_len() {
            // don't have to worry about duplicates bc of keys_len == len
            for (k, v) in map {
                d.set_item(PyHttpHeaderNameRef(k), PyHttpHeaderValueRef::<BYTES>(v))?;
            }
        } else {
            for key in map.keys() {
                d.set_item(
                    PyHttpHeaderNameRef(key),
                    PyHttpHeaderValues::<BYTES>(map.get_all(key)),
                )?;
            }
        }
        Ok(d)
    }
}
