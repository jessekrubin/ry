use std::io;
use std::time::SystemTime;

use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::fs::{RyFileType, RyPermissions};

/// backs `ry.Metadata` ~ non-std libs impl it on a newtype
pub trait FsMetadata: Send + Sync + 'static {
    fn file_type(&self) -> RyFileType;
    fn len(&self) -> u64;
    fn permissions(&self) -> RyPermissions;
    fn modified(&self) -> io::Result<SystemTime>;
    fn accessed(&self) -> io::Result<SystemTime>;
    fn created(&self) -> io::Result<SystemTime>;

    fn is_dir(&self) -> bool {
        self.file_type().kind() == crate::fs::FileTypeKind::Dir
    }

    fn is_file(&self) -> bool {
        self.file_type().kind() == crate::fs::FileTypeKind::File
    }

    fn is_symlink(&self) -> bool {
        self.file_type().kind().is_symlink()
    }

    fn readonly(&self) -> bool {
        self.permissions().readonly()
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl FsMetadata for std::fs::Metadata {
    #[inline]
    fn file_type(&self) -> RyFileType {
        RyFileType::from(Self::file_type(self))
    }

    #[inline]
    fn len(&self) -> u64 {
        Self::len(self)
    }

    #[inline]
    fn permissions(&self) -> RyPermissions {
        RyPermissions::from(Self::permissions(self))
    }

    #[inline]
    fn modified(&self) -> io::Result<SystemTime> {
        Self::modified(self)
    }

    #[inline]
    fn accessed(&self) -> io::Result<SystemTime> {
        Self::accessed(self)
    }

    #[inline]
    fn created(&self) -> io::Result<SystemTime> {
        Self::created(self)
    }

    #[inline]
    fn is_dir(&self) -> bool {
        Self::is_dir(self)
    }

    #[inline]
    fn is_file(&self) -> bool {
        Self::is_file(self)
    }

    #[inline]
    fn is_symlink(&self) -> bool {
        Self::is_symlink(self)
    }

    #[inline]
    fn readonly(&self) -> bool {
        Self::permissions(self).readonly()
    }
}

#[pyclass(name = "Metadata", frozen, immutable_type)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
pub struct RyMetadata(pub(crate) Box<dyn FsMetadata>);

#[pymethods]
impl RyMetadata {
    fn __repr__(&self) -> String {
        format!(
            "Metadata<is_dir={}, is_file={}, is_symlink={}, len={}, readonly={}>",
            self.is_dir(),
            self.is_file(),
            self.is_symlink(),
            self.len(),
            self.readonly(),
        )
    }

    fn to_py<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let metadata_dict = PyDict::new(py);
        metadata_dict.set_item(pyo3::intern!(py, "is_dir"), self.is_dir())?;
        metadata_dict.set_item(pyo3::intern!(py, "is_file"), self.is_file())?;
        metadata_dict.set_item(pyo3::intern!(py, "is_symlink"), self.is_symlink())?;
        metadata_dict.set_item(pyo3::intern!(py, "len"), self.len())?;
        metadata_dict.set_item(pyo3::intern!(py, "readonly"), self.readonly())?;
        metadata_dict.set_item(pyo3::intern!(py, "file_type"), self.file_type().to_py(py))?;
        metadata_dict.set_item(pyo3::intern!(py, "accessed"), self.accessed()?)?;
        if let Ok(created) = self.created() {
            metadata_dict.set_item(pyo3::intern!(py, "created"), created)?;
        }
        metadata_dict.set_item(pyo3::intern!(py, "modified"), self.modified()?)?;
        Ok(metadata_dict)
    }

    #[getter]
    fn accessed(&self) -> PyResult<SystemTime> {
        let accessed = self.0.accessed()?;
        Ok(accessed)
    }

    #[getter]
    fn created(&self) -> PyResult<SystemTime> {
        let created = self.0.created()?;
        Ok(created)
    }

    #[getter]
    #[must_use]
    fn file_type(&self) -> RyFileType {
        self.0.file_type()
    }

    #[getter]
    #[must_use]
    fn is_dir(&self) -> bool {
        self.0.is_dir()
    }

    #[getter]
    #[must_use]
    fn is_file(&self) -> bool {
        self.0.is_file()
    }

    #[getter]
    #[must_use]
    fn is_symlink(&self) -> bool {
        self.0.is_symlink()
    }

    #[getter]
    #[must_use]
    fn len(&self) -> u64 {
        self.0.len()
    }

    #[getter]
    #[must_use]
    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[getter]
    fn modified(&self) -> PyResult<SystemTime> {
        let modified = self.0.modified()?;
        Ok(modified)
    }

    #[getter]
    #[must_use]
    fn readonly(&self) -> bool {
        self.0.readonly()
    }

    #[getter]
    fn permissions(&self) -> RyPermissions {
        self.0.permissions()
    }
}
