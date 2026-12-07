use pyo3::prelude::*;
use pyo3::types::{PyDict, PyMapping};
use serde::ser::{Serialize, SerializeMap, Serializer};

use crate::any_repr::any_repr;
use crate::constants::{Depth, MAX_DEPTH};
use crate::errors::pyerr2sererr;
use crate::ob_type::PyObType;
use crate::ser::py_types::{
    PyBoolSerializer, PyBytesLikeSerializer, PyDateSerializer, PyDateTimeSerializer, PyEmpty,
    PyFloatSerializer, PyFrozenSetSerializer, PyIntSerializer, PyListSerializer,
    PyMappingKeySerializer, PyNoneSerializer, PySetSerializer, PyStrSerializer,
    PyTimeDeltaSerializer, PyTimeSerializer, PyTupleSerializer, PyUnknownSerializer,
    PyUuidSerializer,
};
#[cfg(any(
    feature = "ryo3-http",
    feature = "ryo3-jiff",
    feature = "ryo3-ulid",
    feature = "ryo3-url",
    feature = "ryo3-uuid",
    feature = "ryo3-std"
))]
use crate::ser::ry_types;
use crate::ser::{PySerializeContext, PySerializeTarget, SerdeTarget};
use crate::{serde_err, serde_err_recursion};

pub(crate) struct PyDictSerializer<'a, 'py, T = SerdeTarget>
where
    T: PySerializeTarget,
{
    ctx: PySerializeContext<'py, T>,
    pub(crate) obj: Borrowed<'a, 'py, PyDict>,
    pub(crate) depth: Depth,
}

impl<'a, 'py, T> PyDictSerializer<'a, 'py, T>
where
    T: PySerializeTarget,
{
    #[inline]
    pub(crate) fn new(
        obj: Borrowed<'a, 'py, PyDict>,
        ctx: PySerializeContext<'py, T>,
        depth: Depth,
    ) -> Self {
        Self { ctx, obj, depth }
    }

    #[inline]
    pub(crate) fn new_unchecked(
        obj: Borrowed<'a, 'py, PyAny>,
        ctx: PySerializeContext<'py, T>,
        depth: Depth,
    ) -> Self {
        #[expect(unsafe_code)]
        let obj = unsafe { obj.cast_unchecked::<PyDict>() };
        Self::new(obj, ctx, depth)
    }
}

// TODO: swap to serialize_entry
macro_rules! serialize_map_value {
    ($ob_type:expr, $map:expr, $self:expr, $value:expr) => {
        match $ob_type {
            PyObType::List | PyObType::Tuple | PyObType::Dict
                if let Some(empty) = PyEmpty::new($ob_type, $value) =>
            {
                $map.serialize_value(&empty)?;
            }
            PyObType::None | PyObType::Ellipsis => {
                $map.serialize_value(&PyNoneSerializer::new())?;
            }
            PyObType::Bool => {
                $map.serialize_value(&PyBoolSerializer::new_unchecked($value))?;
            }
            PyObType::Int => {
                $map.serialize_value(&PyIntSerializer::new_unchecked($value))?;
            }
            PyObType::Float => {
                $map.serialize_value(&PyFloatSerializer::new_unchecked($value))?;
            }
            PyObType::String => {
                $map.serialize_value(&PyStrSerializer::new_unchecked($value))?;
            }
            PyObType::List => {
                $map.serialize_value(&PyListSerializer::new_unchecked(
                    $value,
                    $self.ctx,
                    $self.depth + 1,
                ))?;
            }
            PyObType::Tuple => {
                $map.serialize_value(&PyTupleSerializer::new_unchecked(
                    $value,
                    $self.ctx,
                    $self.depth + 1,
                ))?;
            }
            PyObType::Dict => {
                $map.serialize_value(&PyDictSerializer::new_unchecked(
                    $value,
                    $self.ctx,
                    $self.depth + 1,
                ))?;
            }
            PyObType::Set => {
                $map.serialize_value(&PySetSerializer::new_unchecked(
                    $value,
                    $self.ctx,
                    $self.depth + 1,
                ))?;
            }
            PyObType::FrozenSet => {
                $map.serialize_value(&PyFrozenSetSerializer::new_unchecked(
                    $value,
                    $self.ctx,
                    $self.depth + 1,
                ))?;
            }
            PyObType::DateTime => {
                $map.serialize_value(&PyDateTimeSerializer::new_unchecked($value))?;
            }
            PyObType::Date => {
                $map.serialize_value(&PyDateSerializer::new_unchecked($value))?;
            }
            PyObType::Time => {
                $map.serialize_value(&PyTimeSerializer::new_unchecked($value))?;
            }
            PyObType::Timedelta => {
                $map.serialize_value(&PyTimeDeltaSerializer::new_unchecked($value))?;
            }
            PyObType::Bytes | PyObType::ByteArray | PyObType::MemoryView => {
                $map.serialize_value(&PyBytesLikeSerializer::<T>::new($value))?;
            }
            PyObType::PyUuid => {
                $map.serialize_value(&PyUuidSerializer::new($value))?;
            }
            // ------------------------------------------------------------
            // RY-TYPES
            // ------------------------------------------------------------
            // __STD__
            #[cfg(feature = "ryo3-std")]
            PyObType::RyDuration => {
                $map.serialize_value(&ry_types::RyDurationSerializer::new_unchecked($value))?;
            }

            #[cfg(feature = "ryo3-std")]
            PyObType::RyIpAddr => {
                $map.serialize_value(&ry_types::RyIpAddrSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-std")]
            PyObType::RyIpv4Addr => {
                $map.serialize_value(&ry_types::RyIpv4AddrSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-std")]
            PyObType::RyIpv6Addr => {
                $map.serialize_value(&ry_types::RyIpv6AddrSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-std")]
            PyObType::RySocketAddr => {
                $map.serialize_value(&ry_types::RySocketAddrSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-std")]
            PyObType::RySocketAddrV4 => {
                $map.serialize_value(&ry_types::RySocketAddrV4Serializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-std")]
            PyObType::RySocketAddrV6 => {
                $map.serialize_value(&ry_types::RySocketAddrV6Serializer::new_unchecked($value))?;
            }

            // __HTTP__
            #[cfg(feature = "ryo3-http")]
            PyObType::RyHeaders => {
                $map.serialize_value(&ry_types::RyHeadersSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-http")]
            PyObType::RyHttpStatus => {
                $map.serialize_value(&ry_types::RyHttpStatusSerializer::new_unchecked($value))?;
            }
            // __JIFF__
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RyDate => {
                $map.serialize_value(&ry_types::RyDateSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RyDateTime => {
                $map.serialize_value(&ry_types::RyDateTimeSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RySignedDuration => {
                $map.serialize_value(&ry_types::RySignedDurationSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RyTime => {
                $map.serialize_value(&ry_types::RyTimeSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RyTimeSpan => {
                $map.serialize_value(&ry_types::RySpanSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RyTimestamp => {
                $map.serialize_value(&ry_types::RyTimestampSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RyTimeZone => {
                $map.serialize_value(&ry_types::RyTimeZoneSerializer::new_unchecked($value))?;
            }
            #[cfg(feature = "ryo3-jiff")]
            PyObType::RyZonedDateTime => {
                $map.serialize_value(&ry_types::RyZonedDateTimeSerializer::new_unchecked($value))?;
            }
            // __ULID__
            #[cfg(feature = "ryo3-ulid")]
            PyObType::RyUlid => {
                $map.serialize_value(&ry_types::RyUlidSerializer::new_unchecked($value))?;
            }
            // __URL__
            #[cfg(feature = "ryo3-url")]
            PyObType::RyUrl => {
                $map.serialize_value(&ry_types::RyUrlSerializer::new_unchecked($value))?;
            }
            // __UUID__
            #[cfg(feature = "ryo3-uuid")]
            PyObType::RyUuid => {
                $map.serialize_value(&ry_types::RyUuidSerializer::new_unchecked($value))?;
            }
            // ------------------------------------------------------------
            // UNKNOWN
            // ------------------------------------------------------------
            PyObType::Unknown => {
                $map.serialize_value(&PyUnknownSerializer::new(
                    $value,
                    $self.ctx,
                    $self.depth + 1,
                ))?;
            }
        }
    };
}

// ~ ~ ~ NO BORROWED ITER ~ ~ ~
// ~ ~ ~ NO BORROWED ITER ~ ~ ~
// ~ ~ ~ NO BORROWED ITER ~ ~ ~
// impl Serialize for PyDictSerializer<'_, '_> {
//     fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
//     where
//         S: Serializer,
//     {
//         if self.depth == MAX_DEPTH {
//             return serde_err_recursion!();
//         }
//         let len = self.obj.len();
//         if len == 0 {
//             return serializer.serialize_map(Some(0))?.end();
//         }
//         let mut m = serializer.serialize_map(None)?;
//         let mut prev_ob_type_ptr = 0;
//         let mut prev_ob_type = PyObType::Unknown;
//         for (map_key, map_val) in self.obj.iter() {
//             let map_key = map_key.as_borrowed();
//             let map_val = map_val.as_borrowed();
//             let sk = PyMappingKeySerializer::new(self.ctx, map_key);
//             let type_ptr = map_val.get_type_ptr() as usize;
//             let ob_type = if type_ptr == prev_ob_type_ptr {
//                 prev_ob_type
//             } else {
//                 let t = self.ctx.typeref.ptr2type(type_ptr);
//                 prev_ob_type_ptr = type_ptr;
//                 prev_ob_type = t;
//                 t
//             };
//             m.serialize_key(&sk)?;
//             serialize_map_value!(ob_type, m, self, map_val);
//         }
//         m.end()
//     }
// }
impl<T> PyDictSerializer<'_, '_, T>
where
    T: PySerializeTarget,
{
    pub(crate) fn serialize_unsorted<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if self.depth == MAX_DEPTH {
            return serde_err_recursion!();
        }
        let len = self.obj.len();
        if len == 0 {
            return serializer.serialize_map(Some(0))?.end();
        }

        let mut m = serializer.serialize_map(Some(len))?;
        let mut prev_val_ob_type_ptr = 0;
        let mut prev_val_ob_type = PyObType::Unknown;

        #[cfg(not(Py_GIL_DISABLED))]
        for (map_key, map_val) in ryo3_core::BorrowedDictIter::new_with_len(self.obj, len) {
            let type_ptr = map_val.get_type_ptr() as usize;
            let ob_type = if type_ptr == prev_val_ob_type_ptr {
                prev_val_ob_type
            } else {
                let t = self.ctx.typeref.ptr2type(type_ptr);
                prev_val_ob_type_ptr = type_ptr;
                prev_val_ob_type = t;
                t
            };
            let key_type_ptr = map_key.get_type_ptr() as usize;
            if self.ctx.typeref.is_exact_string_ptr(key_type_ptr) {
                m.serialize_key(&PyStrSerializer::new_unchecked(map_key))?;
            } else {
                m.serialize_key(&PyMappingKeySerializer::new(self.ctx, map_key))?;
            }
            serialize_map_value!(ob_type, m, self, map_val);
        }

        // idk wtf would happen with freethreaded and the borrowed thing so
        // les just use the old one for this... ?
        #[cfg(Py_GIL_DISABLED)]
        for (map_key, map_val) in self.obj.iter() {
            let map_key = map_key.as_borrowed();
            let map_val = map_val.as_borrowed();
            let type_ptr = map_val.get_type_ptr() as usize;
            let ob_type = if type_ptr == prev_val_ob_type_ptr {
                prev_val_ob_type
            } else {
                let t = self.ctx.typeref.ptr2type(type_ptr);
                prev_val_ob_type_ptr = type_ptr;
                prev_val_ob_type = t;
                t
            };
            let key_type_ptr = map_key.get_type_ptr() as usize;
            if self.ctx.typeref.is_exact_string_ptr(key_type_ptr) {
                m.serialize_key(&PyStrSerializer::new_unchecked(map_key))?;
            } else {
                m.serialize_key(&PyMappingKeySerializer::new(self.ctx, map_key))?;
            }
            serialize_map_value!(ob_type, m, self, map_val);
        }
        m.end()
    }

    fn serialize_sorted<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if self.depth == MAX_DEPTH {
            return serde_err_recursion!();
        }
        // owned refs bc `default` could mutate the dict mid-serialization
        let items: Vec<_> = self.obj.iter().collect();
        let mut entries = Vec::with_capacity(items.len());
        for (key, val) in &items {
            let key = key.as_borrowed();
            if !self
                .ctx
                .typeref
                .is_exact_string_ptr(key.get_type_ptr() as usize)
            {
                return serde_err!("sort_keys requires str keys, got {}", any_repr(key));
            }
            let Some(key_str) = PyStrSerializer::new_unchecked(key).read() else {
                return serde_err!("invalid str object");
            };
            entries.push((key_str, val.as_borrowed()));
        }
        entries.sort_unstable_by_key(|(key, _)| *key);

        let mut m = serializer.serialize_map(Some(entries.len()))?;
        for (key, val) in entries {
            let ob_type = self.ctx.typeref.obtype(val);
            m.serialize_key(key)?;
            serialize_map_value!(ob_type, m, self, val);
        }
        m.end()
    }
}

impl<T> Serialize for PyDictSerializer<'_, '_, T>
where
    T: PySerializeTarget,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        if T::SORT_KEYS {
            self.serialize_sorted(serializer)
        } else {
            self.serialize_unsorted(serializer)
        }
    }
}

// pub(crate) use serialize_map_value;
pub(crate) struct PyMappingSerializer<'a, 'py, T = SerdeTarget>
where
    T: PySerializeTarget,
{
    ctx: PySerializeContext<'py, T>,
    obj: Borrowed<'a, 'py, PyMapping>,
    depth: Depth,
}

impl<'a, 'py, T> PyMappingSerializer<'a, 'py, T>
where
    T: PySerializeTarget,
{
    pub(crate) fn new_with_depth(
        obj: Borrowed<'a, 'py, PyMapping>,
        ctx: PySerializeContext<'py, T>,
        depth: Depth,
    ) -> Self {
        Self { ctx, obj, depth }
    }
}

impl<T> Serialize for PyMappingSerializer<'_, '_, T>
where
    T: PySerializeTarget,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let py_mapping = self.obj.cast::<PyMapping>().map_err(pyerr2sererr)?;
        let len = py_mapping.len().ok();
        if let Some(len) = len
            && len == 0
        {
            return serializer.serialize_map(Some(0))?.end();
        }
        let mut m = serializer.serialize_map(len)?;
        let keys = py_mapping.keys().map_err(pyerr2sererr)?;
        let values = py_mapping.values().map_err(pyerr2sererr)?;
        for (k, v) in keys.iter().zip(values.iter()) {
            let k = k.as_borrowed();
            let v = v.as_borrowed();
            let sk = PyMappingKeySerializer::new(self.ctx, k);
            let ob_type = self.ctx.typeref.obtype(v);
            m.serialize_key(&sk)?;
            serialize_map_value!(ob_type, m, self, v);
        }
        m.end()
    }
}
