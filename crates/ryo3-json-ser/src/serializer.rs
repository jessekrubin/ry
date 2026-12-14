//! json serializer
use serde_core::ser;

use super::{JsonFormat, JsonFormatCompact, JsonFormatPretty, JsonSerError, JsonWriter, Result};

// TODO: BENCH AND POSSIBLY MAKE SMALLER?
const DEFAULT_CAPACITY: usize = 4096;

/// JSON serialize compact
///
/// # Errors
///
/// Returns an error if `T`'s `Serialize` implementation fails or `T` contains
/// an unsupported map key.
#[inline]
pub fn to_vec<T: ?Sized + ser::Serialize>(v: &T) -> Result<Vec<u8>> {
    let mut serializer = Serializer::compact_with_capacity(DEFAULT_CAPACITY);
    v.serialize(&mut serializer)?;
    Ok(serializer.w.into_inner())
}

#[inline]
pub fn to_string<T: ?Sized + ser::Serialize>(v: &T) -> Result<String> {
    let vec = to_vec(v)?;
    // SAFETY: `to_vec` is valid utf8-string (wenodis)
    #[expect(unsafe_code)]
    let s = unsafe { String::from_utf8_unchecked(vec) };
    Ok(s)
}

/// JSON serialize formatted (indent=2)
///
/// # Errors
///
/// Returns an error if `T`'s `Serialize` implementation fails or `T` contains
/// an unsupported map key.
#[inline]
pub fn to_vec_pretty<T: ?Sized + ser::Serialize>(v: &T) -> Result<Vec<u8>> {
    let mut serializer = Serializer::pretty_with_capacity(DEFAULT_CAPACITY);
    v.serialize(&mut serializer)?;
    Ok(serializer.w.into_inner())
}

#[inline]
pub fn to_string_pretty<T: ?Sized + ser::Serialize>(v: &T) -> Result<String> {
    let vec = to_vec_pretty(v)?;
    // SAFETY: `to_vec_pretty` is valid utf8-string (wenodis)
    #[expect(unsafe_code)]
    let s = unsafe { String::from_utf8_unchecked(vec) };
    Ok(s)
}

/// JSON serializer with vec writer
pub struct Serializer<F: JsonFormat> {
    w: JsonWriter<F>,
    /// write `NaN`/`Infinity`/`-Infinity` (ala cpython) instead of `null`
    allow_inf_nan: bool,
}

impl<F: JsonFormat> Serializer<F> {
    #[inline]
    pub fn with_capacity_and_format(capacity: usize, fmt: F) -> Self {
        Self {
            w: JsonWriter::with_capacity(capacity, fmt),
            allow_inf_nan: false,
        }
    }

    /// write `NaN`/`Infinity`/`-Infinity` instead of `null` for non-finite floats
    #[inline]
    #[must_use]
    pub fn with_allow_inf_nan(mut self, allow_inf_nan: bool) -> Self {
        self.allow_inf_nan = allow_inf_nan;
        self
    }

    #[inline]
    pub fn into_inner(self) -> Vec<u8> {
        self.w.into_inner()
    }
}

impl Serializer<JsonFormatCompact> {
    #[inline]
    #[must_use]
    pub fn compact() -> Self {
        Self::compact_with_capacity(DEFAULT_CAPACITY)
    }

    #[inline]
    #[must_use]
    pub fn compact_with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_format(capacity, JsonFormatCompact)
    }
}

impl Serializer<JsonFormatPretty<2>> {
    #[inline]
    #[must_use]
    pub fn pretty() -> Self {
        Self::pretty_with_capacity(DEFAULT_CAPACITY)
    }

    #[inline]
    #[must_use]
    pub fn pretty_with_capacity(capacity: usize) -> Self {
        Self::with_capacity_and_format(capacity, JsonFormatPretty::<2>::new())
    }
}

impl<'a, F: JsonFormat> ser::Serializer for &'a mut Serializer<F> {
    type Ok = ();
    type Error = JsonSerError;
    type SerializeSeq = Container<'a, F>;
    type SerializeTuple = Container<'a, F>;
    type SerializeTupleStruct = Container<'a, F>;
    type SerializeTupleVariant = Container<'a, F>;
    type SerializeMap = Container<'a, F>;
    type SerializeStruct = Container<'a, F>;
    type SerializeStructVariant = Container<'a, F>;

    #[inline]
    fn serialize_bool(self, v: bool) -> Result<()> {
        self.w.write_bool(v);
        Ok(())
    }

    #[inline]
    fn serialize_i8(self, v: i8) -> Result<()> {
        self.w.write_i8(v);
        Ok(())
    }

    #[inline]
    fn serialize_i16(self, v: i16) -> Result<()> {
        self.w.write_i16(v);
        Ok(())
    }

    #[inline]
    fn serialize_i32(self, v: i32) -> Result<()> {
        self.w.write_i32(v);
        Ok(())
    }

    #[inline]
    fn serialize_i64(self, v: i64) -> Result<()> {
        self.w.write_i64(v);
        Ok(())
    }

    #[inline]
    fn serialize_i128(self, v: i128) -> Result<()> {
        self.w.write_i128(v);
        Ok(())
    }

    #[inline]
    fn serialize_u8(self, v: u8) -> Result<()> {
        self.w.write_u8(v);
        Ok(())
    }

    #[inline]
    fn serialize_u16(self, v: u16) -> Result<()> {
        self.w.write_u16(v);
        Ok(())
    }

    #[inline]
    fn serialize_u32(self, v: u32) -> Result<()> {
        self.w.write_u32(v);
        Ok(())
    }

    #[inline]
    fn serialize_u64(self, v: u64) -> Result<()> {
        self.w.write_u64(v);
        Ok(())
    }

    #[inline]
    fn serialize_u128(self, v: u128) -> Result<()> {
        self.w.write_u128(v);
        Ok(())
    }

    #[inline]
    fn serialize_f32(self, v: f32) -> Result<()> {
        if v.is_finite() {
            self.w.write_f32(v);
        } else if self.allow_inf_nan {
            self.w.write_non_finite(f64::from(v));
        } else {
            self.w.write_null();
        }
        Ok(())
    }

    #[inline]
    fn serialize_f64(self, v: f64) -> Result<()> {
        if v.is_finite() {
            self.w.write_f64(v);
        } else if self.allow_inf_nan {
            self.w.write_non_finite(v);
        } else {
            self.w.write_null();
        }
        Ok(())
    }

    #[inline]
    fn serialize_char(self, v: char) -> Result<()> {
        self.serialize_str(v.encode_utf8(&mut [0; 4]))
    }

    #[inline]
    fn serialize_str(self, v: &str) -> Result<()> {
        self.w.write_str(v);
        Ok(())
    }

    #[inline]
    fn serialize_bytes(self, v: &[u8]) -> Result<()> {
        self.w.raw_byte(b'[');
        for (i, &byte) in v.iter().enumerate() {
            if i != 0 {
                self.w.raw_byte(b',');
            }
            self.w.write_u8(byte);
        }
        self.w.raw_byte(b']');
        Ok(())
    }

    #[inline]
    fn serialize_none(self) -> Result<()> {
        self.serialize_unit()
    }

    #[inline]
    fn serialize_some<T: ?Sized + ser::Serialize>(self, value: &T) -> Result<()> {
        value.serialize(self)
    }

    #[inline]
    fn serialize_unit(self) -> Result<()> {
        self.w.write_null();
        Ok(())
    }

    #[inline]
    fn serialize_unit_struct(self, _: &'static str) -> Result<()> {
        self.serialize_unit()
    }

    #[inline]
    fn serialize_unit_variant(self, _: &'static str, _: u32, variant: &'static str) -> Result<()> {
        self.serialize_str(variant)
    }

    #[inline]
    fn serialize_newtype_struct<T: ?Sized + ser::Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<()> {
        value.serialize(self)
    }

    #[inline]
    fn serialize_newtype_variant<T: ?Sized + ser::Serialize>(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        value: &T,
    ) -> Result<()> {
        self.w.begin_object();
        self.w.elem_begin();
        self.w.write_str(variant);
        self.w.colon();
        value.serialize(&mut *self)?;
        self.w.comma();
        self.w.end_object();
        Ok(())
    }

    #[inline]
    fn serialize_seq(self, _len: Option<usize>) -> Result<Container<'a, F>> {
        self.w.begin_array();
        Ok(Container { ser: self })
    }

    #[inline]
    fn serialize_tuple(self, len: usize) -> Result<Container<'a, F>> {
        self.serialize_seq(Some(len))
    }

    #[inline]
    fn serialize_tuple_struct(self, _: &'static str, len: usize) -> Result<Container<'a, F>> {
        self.serialize_seq(Some(len))
    }

    #[inline]
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Container<'a, F>> {
        self.w.begin_object();
        self.w.elem_begin();
        self.w.write_str(variant);
        self.w.colon();
        self.serialize_seq(Some(len))
    }

    #[inline]
    fn serialize_map(self, len: Option<usize>) -> Result<Container<'a, F>> {
        if let Some(len) = len {
            self.w.reserve(len.saturating_mul(16).saturating_add(1));
        }
        self.w.begin_object();
        Ok(Container { ser: self })
    }

    #[inline]
    fn serialize_struct(self, _: &'static str, len: usize) -> Result<Container<'a, F>> {
        self.serialize_map(Some(len))
    }

    #[inline]
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        variant: &'static str,
        len: usize,
    ) -> Result<Container<'a, F>> {
        self.w.begin_object();
        self.w.elem_begin();
        self.w.write_str(variant);
        self.w.colon();
        self.serialize_map(Some(len))
    }

    fn collect_str<T>(self, value: &T) -> Result<()>
    where
        T: ?Sized + std::fmt::Display,
    {
        use core::fmt::Write as _;

        struct Adapter<'a, F: JsonFormat>(&'a mut JsonWriter<F>);

        impl<F: JsonFormat> std::fmt::Write for Adapter<'_, F> {
            fn write_str(&mut self, s: &str) -> std::fmt::Result {
                self.0.str_contents(s);
                Ok(())
            }
        }

        self.w.raw_byte(b'"');
        write!(Adapter(&mut self.w), "{value}").map_err(|_| {
            <JsonSerError as ser::Error>::custom("Display implementation returned an error")
        })?;
        self.w.raw_byte(b'"');
        Ok(())
    }
}

#[doc(hidden)]
pub struct Container<'a, F: JsonFormat> {
    ser: &'a mut Serializer<F>,
}

impl<F: JsonFormat> ser::SerializeSeq for Container<'_, F> {
    type Ok = ();
    type Error = JsonSerError;

    #[expect(clippy::inline_always, reason = "i did profile it")]
    #[inline(always)]
    fn serialize_element<T: ?Sized + ser::Serialize>(&mut self, value: &T) -> Result<()> {
        self.ser.w.elem_begin();
        value.serialize(&mut *self.ser)?;
        self.ser.w.comma();
        Ok(())
    }

    #[inline]
    fn end(self) -> Result<()> {
        self.ser.w.end_array();
        Ok(())
    }
}

impl<F: JsonFormat> ser::SerializeTuple for Container<'_, F> {
    type Ok = ();
    type Error = JsonSerError;

    #[inline]
    fn serialize_element<T: ?Sized + ser::Serialize>(&mut self, value: &T) -> Result<()> {
        ser::SerializeSeq::serialize_element(self, value)
    }

    #[inline]
    fn end(self) -> Result<()> {
        ser::SerializeSeq::end(self)
    }
}

impl<F: JsonFormat> ser::SerializeTupleStruct for Container<'_, F> {
    type Ok = ();
    type Error = JsonSerError;

    #[inline]
    fn serialize_field<T: ?Sized + ser::Serialize>(&mut self, value: &T) -> Result<()> {
        ser::SerializeSeq::serialize_element(self, value)
    }

    #[inline]
    fn end(self) -> Result<()> {
        ser::SerializeSeq::end(self)
    }
}

impl<F: JsonFormat> ser::SerializeTupleVariant for Container<'_, F> {
    type Ok = ();
    type Error = JsonSerError;

    #[inline]
    fn serialize_field<T: ?Sized + ser::Serialize>(&mut self, value: &T) -> Result<()> {
        ser::SerializeSeq::serialize_element(self, value)
    }

    #[inline]
    fn end(self) -> Result<()> {
        self.ser.w.end_array();
        self.ser.w.comma();
        self.ser.w.end_object();
        Ok(())
    }
}

impl<F: JsonFormat> ser::SerializeMap for Container<'_, F> {
    type Ok = ();
    type Error = JsonSerError;

    #[expect(clippy::inline_always, reason = "profiled it")]
    #[inline(always)]
    fn serialize_key<T: ?Sized + ser::Serialize>(&mut self, key: &T) -> Result<()> {
        self.ser.w.elem_begin();
        key.serialize(MapKey(self.ser))
    }

    #[expect(clippy::inline_always, reason = "profiled it")]
    #[inline(always)]
    fn serialize_value<T: ?Sized + ser::Serialize>(&mut self, value: &T) -> Result<()> {
        self.ser.w.colon();
        value.serialize(&mut *self.ser)?;
        self.ser.w.comma();
        Ok(())
    }

    #[expect(clippy::inline_always, reason = "profiled it")]
    #[inline(always)]
    fn serialize_entry<K, V>(&mut self, key: &K, value: &V) -> Result<()>
    where
        K: ?Sized + ser::Serialize,
        V: ?Sized + ser::Serialize,
    {
        self.serialize_key(key)?;
        self.serialize_value(value)
    }

    #[inline]
    fn end(self) -> Result<()> {
        self.ser.w.end_object();
        Ok(())
    }
}

impl<F: JsonFormat> ser::SerializeStruct for Container<'_, F> {
    type Ok = ();
    type Error = JsonSerError;

    #[inline]
    fn serialize_field<T: ?Sized + ser::Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<()> {
        ser::SerializeMap::serialize_entry(self, key, value)
    }

    #[inline]
    fn end(self) -> Result<()> {
        ser::SerializeMap::end(self)
    }
}

impl<F: JsonFormat> ser::SerializeStructVariant for Container<'_, F> {
    type Ok = ();
    type Error = JsonSerError;

    fn serialize_field<T: ?Sized + ser::Serialize>(
        &mut self,
        key: &'static str,
        value: &T,
    ) -> Result<()> {
        ser::SerializeStruct::serialize_field(self, key, value)
    }

    fn end(self) -> Result<()> {
        self.ser.w.end_object();
        self.ser.w.comma();
        self.ser.w.end_object();
        Ok(())
    }
}

struct MapKey<'a, F: JsonFormat>(&'a mut Serializer<F>);

impl<F: JsonFormat> ser::Serializer for MapKey<'_, F> {
    type Ok = ();
    type Error = JsonSerError;
    type SerializeSeq = ser::Impossible<(), JsonSerError>;
    type SerializeTuple = ser::Impossible<(), JsonSerError>;
    type SerializeTupleStruct = ser::Impossible<(), JsonSerError>;
    type SerializeTupleVariant = ser::Impossible<(), JsonSerError>;
    type SerializeMap = ser::Impossible<(), JsonSerError>;
    type SerializeStruct = ser::Impossible<(), JsonSerError>;
    type SerializeStructVariant = ser::Impossible<(), JsonSerError>;

    #[inline]
    fn serialize_bool(self, v: bool) -> Result<()> {
        self.0.w.write_bool_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_i8(self, v: i8) -> Result<()> {
        self.0.w.write_i8_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_i16(self, v: i16) -> Result<()> {
        self.0.w.write_i16_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_i32(self, v: i32) -> Result<()> {
        self.0.w.write_i32_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_i64(self, v: i64) -> Result<()> {
        self.0.w.write_i64_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_i128(self, v: i128) -> Result<()> {
        self.0.w.write_i128_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_u8(self, v: u8) -> Result<()> {
        self.0.w.write_u8_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_u16(self, v: u16) -> Result<()> {
        self.0.w.write_u16_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_u32(self, v: u32) -> Result<()> {
        self.0.w.write_u32_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_u64(self, v: u64) -> Result<()> {
        self.0.w.write_u64_key(v);
        Ok(())
    }

    #[inline]
    fn serialize_u128(self, v: u128) -> Result<()> {
        self.0.w.write_u128_key(v);
        Ok(())
    }

    fn serialize_f32(self, v: f32) -> Result<()> {
        if v.is_finite() {
            self.0.w.write_f32_key(v);
            Ok(())
        } else if self.0.allow_inf_nan {
            self.0.w.write_non_finite_key(f64::from(v));
            Ok(())
        } else {
            Err(JsonSerError::float_key_must_be_finite())
        }
    }

    fn serialize_f64(self, v: f64) -> Result<()> {
        if v.is_finite() {
            self.0.w.write_f64_key(v);
            Ok(())
        } else if self.0.allow_inf_nan {
            self.0.w.write_non_finite_key(v);
            Ok(())
        } else {
            Err(JsonSerError::float_key_must_be_finite())
        }
    }

    #[inline]
    fn serialize_char(self, v: char) -> Result<()> {
        self.0.serialize_char(v)
    }

    #[inline]
    fn serialize_str(self, v: &str) -> Result<()> {
        self.0.serialize_str(v)
    }

    #[inline]
    fn serialize_bytes(self, _: &[u8]) -> Result<()> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_none(self) -> Result<()> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_some<T: ?Sized + ser::Serialize>(self, value: &T) -> Result<()> {
        value.serialize(self)
    }

    #[inline]
    fn serialize_unit(self) -> Result<()> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_unit_struct(self, _: &'static str) -> Result<()> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_unit_variant(self, _: &'static str, _: u32, variant: &'static str) -> Result<()> {
        self.0.serialize_str(variant)
    }

    #[inline]
    fn serialize_newtype_struct<T: ?Sized + ser::Serialize>(
        self,
        _: &'static str,
        value: &T,
    ) -> Result<()> {
        value.serialize(self)
    }

    #[inline]
    fn serialize_newtype_variant<T: ?Sized + ser::Serialize>(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: &T,
    ) -> Result<()> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_seq(self, _: Option<usize>) -> Result<ser::Impossible<(), JsonSerError>> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_tuple(self, _: usize) -> Result<ser::Impossible<(), JsonSerError>> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_tuple_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<ser::Impossible<(), JsonSerError>> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_tuple_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<ser::Impossible<(), JsonSerError>> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_map(self, _: Option<usize>) -> Result<ser::Impossible<(), JsonSerError>> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_struct(
        self,
        _: &'static str,
        _: usize,
    ) -> Result<ser::Impossible<(), JsonSerError>> {
        Err(JsonSerError::key_must_be_string())
    }

    #[inline]
    fn serialize_struct_variant(
        self,
        _: &'static str,
        _: u32,
        _: &'static str,
        _: usize,
    ) -> Result<ser::Impossible<(), JsonSerError>> {
        Err(JsonSerError::key_must_be_string())
    }

    fn collect_str<T>(self, value: &T) -> Result<()>
    where
        T: ?Sized + std::fmt::Display,
    {
        self.0.collect_str(value)
    }
}

#[cfg(test)]
mod tests {
    use core::fmt::{self, Display, Formatter};
    use std::collections::BTreeMap;

    use serde_core::Serialize;
    use serde_json::json;

    use super::{to_vec, to_vec_pretty};

    fn serialize<T: ?Sized + Serialize>(value: &T) -> Vec<u8> {
        to_vec(value).expect("serialization failed")
    }

    fn serialize_pretty<T: ?Sized + Serialize>(value: &T) -> Vec<u8> {
        to_vec_pretty(value).expect("serialization failed")
    }

    #[test]
    fn serializes_compact_json_to_vec() {
        let value = json!({"answer": 42, "items": [true, null, "a\nb"]});

        assert_eq!(
            serialize(&value),
            br#"{"answer":42,"items":[true,null,"a\nb"]}"#
        );
    }

    #[test]
    fn serializes_integer_arrays() {
        let value: Vec<i64> = vec![0, 7, -1, 1234, i64::MIN, i64::MAX];
        assert_eq!(
            serialize(&value),
            serde_json::to_vec(&value).expect("serde_json failed")
        );
        let value: Vec<u64> = (0..1000).map(|i| i * 7919).chain([u64::MAX]).collect();
        assert_eq!(
            serialize(&value),
            serde_json::to_vec(&value).expect("serde_json failed")
        );
        let value: (i8, i16, i32, u8, u16, u32) =
            (i8::MIN, i16::MIN, i32::MIN, u8::MAX, u16::MAX, u32::MAX);
        assert_eq!(
            serialize(&value),
            serde_json::to_vec(&value).expect("serde_json failed")
        );
    }

    #[test]
    fn serializes_pretty_json_to_vec() {
        let value = json!({"items": [1, 2]});

        assert_eq!(
            serialize_pretty(&value),
            b"{\n  \"items\": [\n    1,\n    2\n  ]\n}"
        );
    }

    #[test]
    fn escapes_strings_like_serde_json() {
        let mut value = String::new();
        for byte in 0..=0x1f {
            value.push(char::from(byte));
        }
        value.push_str(" quote=\" slash=\\ solidus=/ unicode=❤");

        assert_eq!(
            serialize(&value),
            serde_json::to_vec(&value).expect("serde_json failed")
        );
    }

    #[derive(Eq, Ord, PartialEq, PartialOrd)]
    struct Collected;

    impl Display for Collected {
        fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
            f.write_str("a\"")?;
            f.write_str("\n\\z")
        }
    }

    impl Serialize for Collected {
        fn serialize<S>(&self, serializer: S) -> core::result::Result<S::Ok, S::Error>
        where
            S: serde_core::Serializer,
        {
            serializer.collect_str(self)
        }
    }

    #[test]
    fn non_finite_float_key_is_an_error() {
        struct NanKey;
        impl Serialize for NanKey {
            fn serialize<S>(&self, s: S) -> core::result::Result<S::Ok, S::Error>
            where
                S: serde_core::Serializer,
            {
                use serde_core::ser::SerializeMap as _;
                let mut m = s.serialize_map(Some(1))?;
                m.serialize_entry(&f64::NAN, &1)?;
                m.end()
            }
        }
        let err = to_vec(&NanKey).expect_err("NaN key should fail");
        assert_eq!(err.to_string(), "float key must be finite");
    }

    #[test]
    fn allow_inf_nan() {
        use std::collections::BTreeMap;

        use super::Serializer;
        fn ser<T: Serialize>(v: &T, allow: bool) -> String {
            let mut s = Serializer::compact_with_capacity(64).with_allow_inf_nan(allow);
            v.serialize(&mut s).expect("serialization failed");
            String::from_utf8(s.into_inner()).expect("utf8")
        }
        let vals = (f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f32::NAN, 1.5f64);
        assert_eq!(ser(&vals, false), "[null,null,null,null,1.5]");
        assert_eq!(ser(&vals, true), "[NaN,Infinity,-Infinity,NaN,1.5]");

        let mut m = BTreeMap::new();
        m.insert("k", f64::NEG_INFINITY);
        assert_eq!(ser(&m, true), r#"{"k":-Infinity}"#);

        struct InfKey;
        impl Serialize for InfKey {
            fn serialize<S>(&self, s: S) -> core::result::Result<S::Ok, S::Error>
            where
                S: serde_core::Serializer,
            {
                use serde_core::ser::SerializeMap as _;
                let mut m = s.serialize_map(Some(1))?;
                m.serialize_entry(&f64::INFINITY, &1)?;
                m.end()
            }
        }
        assert_eq!(ser(&InfKey, true), r#"{"Infinity":1}"#);
    }

    #[test]
    fn collect_str_escapes_without_an_intermediate_string() {
        assert_eq!(serialize(&Collected), br#""a\"\n\\z""#);

        let map = BTreeMap::from([(Collected, 1)]);
        assert_eq!(serialize(&map), br#"{"a\"\n\\z":1}"#);
    }
}
