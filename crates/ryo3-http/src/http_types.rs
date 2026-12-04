//! "new" types for the http crate
//!
//! Used for the py-conversions mod

use std::borrow::Cow;
use std::fmt;
use std::ops::Deref;
use std::str::FromStr;

use http::{HeaderMap, HeaderValue};
use ryo3_core::repr::PyStrRepr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyHttpHeaderMap(pub(crate) HeaderMap<HeaderValue>);
pub(crate) struct PyHttpHeaderMapRef<'a, const BYTES: bool = false>(
    pub(crate) &'a HeaderMap<HeaderValue>,
);

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PyHttpMethod(pub(crate) http::Method);

impl PyHttpMethod {
    pub const GET: Self = Self(http::Method::GET);
    pub const POST: Self = Self(http::Method::POST);
    pub const PUT: Self = Self(http::Method::PUT);
    pub const DELETE: Self = Self(http::Method::DELETE);
    pub const HEAD: Self = Self(http::Method::HEAD);
    pub const OPTIONS: Self = Self(http::Method::OPTIONS);
    pub const PATCH: Self = Self(http::Method::PATCH);
    pub const TRACE: Self = Self(http::Method::TRACE);
    pub const CONNECT: Self = Self(http::Method::CONNECT);
    pub const QUERY: Self = Self(http::Method::QUERY);
}

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
pub struct PyHttpHeaderName(pub(crate) http::HeaderName);

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct PyHttpHeaderNameRef<'a>(pub(crate) &'a http::HeaderName);

pub(crate) struct PyMaxSizeReached(pub(crate) http::header::MaxSizeReached);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyHttpHeaderValue(pub(crate) HeaderValue);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PyHttpHeaderValueRef<'a, const BYTES: bool = false>(pub(crate) &'a HeaderValue);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PyHttpVersion(pub(crate) http::Version);

impl PyHttpVersion {
    /// `HTTP/0.9`
    pub const HTTP_09: Self = Self(http::Version::HTTP_09);

    /// `HTTP/1.0`
    pub const HTTP_10: Self = Self(http::Version::HTTP_10);

    /// `HTTP/1.1`
    pub const HTTP_11: Self = Self(http::Version::HTTP_11);

    /// `HTTP/2.0`
    pub const HTTP_2: Self = Self(http::Version::HTTP_2);

    /// `HTTP/3.0`
    pub const HTTP_3: Self = Self(http::Version::HTTP_3);
}

// ============================================================================
//  FROM ~ FROM ~ FROM ~ FROM ~ FROM ~ FROM ~ FROM ~ FROM ~ FROM ~ FROM ~ FROM
// ============================================================================

impl From<http::header::MaxSizeReached> for PyMaxSizeReached {
    fn from(e: http::header::MaxSizeReached) -> Self {
        Self(e)
    }
}

impl From<HeaderMap> for PyHttpHeaderMap {
    fn from(h: HeaderMap) -> Self {
        Self(h)
    }
}

impl From<PyHttpHeaderMap> for HeaderMap {
    fn from(h: PyHttpHeaderMap) -> Self {
        h.0
    }
}

impl From<PyHttpHeaderName> for http::HeaderName {
    fn from(h: PyHttpHeaderName) -> Self {
        h.0
    }
}

impl From<PyHttpHeaderValue> for HeaderValue {
    fn from(h: PyHttpHeaderValue) -> Self {
        h.0
    }
}

impl From<PyHttpMethod> for http::Method {
    fn from(h: PyHttpMethod) -> Self {
        h.0
    }
}

impl From<http::HeaderName> for PyHttpHeaderName {
    fn from(h: http::HeaderName) -> Self {
        Self(h)
    }
}

impl From<HeaderValue> for PyHttpHeaderValue {
    fn from(h: HeaderValue) -> Self {
        Self(h)
    }
}

impl TryFrom<&[u8]> for PyHttpHeaderValue {
    type Error = http::header::InvalidHeaderValue;

    fn try_from(b: &[u8]) -> Result<Self, Self::Error> {
        HeaderValue::from_bytes(b).map(Self)
    }
}

impl FromStr for PyHttpHeaderValue {
    type Err = http::header::InvalidHeaderValue;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.as_bytes())
    }
}

pub(crate) struct PyHttpHeaderValues<'a, const BYTES: bool = false>(
    pub(crate) http::header::GetAll<'a, HeaderValue>,
);

impl<'a, const BYTES: bool> PyHttpHeaderValues<'a, BYTES> {
    pub(crate) fn ready2mingle(&self) -> Option<PyHttpHeaderValueRef<'a, BYTES>> {
        let mut iter = self.iter();
        match (iter.next(), iter.next()) {
            (Some(v), None) => Some(v),
            _ => None,
        }
    }

    pub(crate) fn iter(
        &self,
    ) -> impl Iterator<Item = PyHttpHeaderValueRef<'a, BYTES>> + use<'a, BYTES> {
        self.0.iter().map(PyHttpHeaderValueRef)
    }
}

// TODO: all this stuff would be good for somet sort of PyRepr trait thingy
/// python reprs; `Debug` so they plug into `debug_map`/`debug_list`
struct HttpHeaderValueRepr<'a>(&'a HeaderValue);
struct HttpHeaderValuesRepr<'a>(http::header::GetAll<'a, HeaderValue>);

impl fmt::Debug for HttpHeaderValueRepr<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&PyStrRepr::new(&PyHttpHeaderValueRef(self.0).decode()), f)
    }
}

impl fmt::Debug for HttpHeaderValuesRepr<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // one value -> "v"
        // more -> ["a", "b"]
        let mut it = self.0.iter();
        match (it.next(), it.next()) {
            (Some(v), None) => HttpHeaderValueRepr(v).fmt(f),
            _ => f
                .debug_list()
                .entries(self.0.iter().map(HttpHeaderValueRepr))
                .finish(),
        }
    }
}

/// eval-able python dict literal
impl fmt::Display for PyHttpHeaderMapRef<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // `&str`'s Debug is already a valid python literal ~ RFC 9110
        let map = self.0;
        if map.len() == map.keys_len() {
            f.debug_map()
                .entries(
                    map.iter()
                        .map(|(k, v)| (k.as_str(), HttpHeaderValueRepr(v))),
                )
                .finish()
        } else {
            f.debug_map()
                .entries(
                    map.keys()
                        .map(|k| (k.as_str(), HttpHeaderValuesRepr(map.get_all(k)))),
                )
                .finish()
        }
    }
}

impl<'a> PyHttpHeaderValueRef<'a> {
    /// header value as a str ~ fallback to good old latin1
    #[must_use]
    pub(crate) fn decode(&self) -> Cow<'a, str> {
        let bytes = self.0.as_bytes();
        match std::str::from_utf8(bytes) {
            Ok(s) => Cow::Borrowed(s),
            Err(_) => Cow::Owned(bytes.iter().map(|&b| char::from(b)).collect()),
        }
    }
}

impl From<http::Method> for PyHttpMethod {
    fn from(h: http::Method) -> Self {
        Self(h)
    }
}

impl From<http::Version> for PyHttpVersion {
    fn from(h: http::Version) -> Self {
        Self(h)
    }
}

impl From<PyHttpVersion> for http::Version {
    fn from(h: PyHttpVersion) -> Self {
        h.0
    }
}

// impl from ref
impl From<&HeaderValue> for PyHttpHeaderValue {
    // clone should be totally fine bc the http lib uses the `Bytes` crate
    fn from(h: &HeaderValue) -> Self {
        Self(h.clone())
    }
}

impl<'a> From<&'a HeaderValue> for PyHttpHeaderValueRef<'a> {
    fn from(h: &'a HeaderValue) -> Self {
        Self(h)
    }
}

impl<'a> From<http::header::GetAll<'a, HeaderValue>> for PyHttpHeaderValues<'a> {
    fn from(h: http::header::GetAll<'a, HeaderValue>) -> Self {
        Self(h)
    }
}

impl<'a> From<&'a HeaderMap> for PyHttpHeaderMapRef<'a> {
    fn from(h: &'a HeaderMap) -> Self {
        Self(h)
    }
}

// ============================================================================
// DEREF
// ============================================================================
impl Deref for PyHttpHeaderName {
    type Target = http::HeaderName;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Deref for PyHttpHeaderValue {
    type Target = HeaderValue;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Deref for PyHttpMethod {
    type Target = http::Method;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<const BYTES: bool> Deref for PyHttpHeaderMapRef<'_, BYTES> {
    type Target = HeaderMap<HeaderValue>;
    fn deref(&self) -> &Self::Target {
        self.0
    }
}
