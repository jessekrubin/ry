use std::fmt;

use http::HeaderMap;
use serde::{Deserializer, de};

use crate::http_types::{
    PyHttpHeaderMap, PyHttpHeaderMapRef, PyHttpHeaderNameRef, PyHttpHeaderValue, PyHttpHeaderValues,
};
use crate::{RyHeaders, RyHttpStatus};

impl<'de> serde::Deserialize<'de> for RyHttpStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const EMSG: &str = "invalid status code; must be in range 100..=999";
        let code = u16::deserialize(deserializer)?;
        http::StatusCode::from_u16(code)
            .map(Self)
            .map_err(|_| serde::de::Error::custom(EMSG))
    }
}

impl serde::Serialize for RyHttpStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_u16(self.0.as_u16())
    }
}

// ============================================================================
// HEADERS-MAP serde impls
// ============================================================================

impl serde::Serialize for RyHeaders {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        PyHttpHeaderMapRef(&self.read()).serialize(serializer)
    }
}

impl serde::Serialize for PyHttpHeaderValues<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self.ready2mingle() {
            Some(v) => serializer.serialize_str(&v.decode()),
            None => serializer.collect_seq(self.iter().map(|v| v.decode())),
        }
    }
}

impl serde::Serialize for PyHttpHeaderNameRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(self.0.as_str())
    }
}

impl serde::Serialize for PyHttpHeaderMapRef<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut keys = self.keys().collect::<Vec<_>>();
        keys.sort_unstable_by_key(|k| k.as_str());
        serializer.collect_map(
            keys.into_iter()
                .map(|k| (PyHttpHeaderNameRef(k), PyHttpHeaderValues(self.get_all(k)))),
        )
    }
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum HeaderValuesDe<T> {
    One(T),
    Many(Vec<T>),
}

struct HeaderMapVisitor;

impl<'de> de::Visitor<'de> for HeaderMapVisitor {
    type Value = HeaderMap;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "a map of HTTP header names to string values")
    }

    fn visit_map<A>(self, mut map: A) -> Result<HeaderMap, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        let mut header_map = HeaderMap::with_capacity(map.size_hint().unwrap_or(0));

        while let Some((key, value)) = map.next_entry::<String, HeaderValuesDe<String>>()? {
            let name = http::HeaderName::from_bytes(key.as_bytes())
                .map_err(|e| de::Error::custom(format!("invalid header name '{key}': {e}")))?;

            match value {
                HeaderValuesDe::One(value) => {
                    let val = value.parse::<PyHttpHeaderValue>().map_err(|e| {
                        de::Error::custom(format!("invalid header value for '{key}': {e}"))
                    })?;
                    header_map.insert(name, val.into());
                }
                HeaderValuesDe::Many(values) => {
                    for value in values {
                        let val = value.parse::<PyHttpHeaderValue>().map_err(|e| {
                            de::Error::custom(format!("invalid header value for '{key}': {e}"))
                        })?;
                        header_map.append(name.clone(), val.into());
                    }
                }
            }
        }
        Ok(header_map)
    }
}

impl<'de> serde::Deserialize<'de> for PyHttpHeaderMap {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer
            .deserialize_map(HeaderMapVisitor)
            .map(std::convert::Into::into)
    }
}
