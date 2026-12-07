use pyo3::prelude::*;
use pyo3::types::{PyAny, PyDict, PyList, PyTuple};
use serde::ser::{Serialize, SerializeMap, SerializeSeq, Serializer};

use crate::ob_type::PyObType;

/// empty list/tuple/dict
#[derive(Clone, Copy)]
pub(crate) enum PyEmpty {
    Seq,
    Map,
}

impl PyEmpty {
    #[expect(clippy::inline_always, reason = "i did profile it")]
    #[inline(always)]
    #[expect(unsafe_code)]
    pub(crate) fn new(ob_type: PyObType, ob: Borrowed<'_, '_, PyAny>) -> Option<Self> {
        // SAFETY: wenodis `ob_type` is exact ptr
        match ob_type {
            PyObType::List if unsafe { ob.cast_unchecked::<PyList>() }.is_empty() => {
                Some(Self::Seq)
            }
            PyObType::Tuple if unsafe { ob.cast_unchecked::<PyTuple>() }.is_empty() => {
                Some(Self::Seq)
            }
            PyObType::Dict if unsafe { ob.cast_unchecked::<PyDict>() }.is_empty() => {
                Some(Self::Map)
            }
            _ => None,
        }
    }
}

impl Serialize for PyEmpty {
    #[expect(clippy::inline_always, reason = "i did profile it")]
    #[inline(always)]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Seq => serializer.serialize_seq(Some(0))?.end(),
            Self::Map => SerializeMap::end(serializer.serialize_map(Some(0))?),
        }
    }
}
