use std::io;
use std::path::Path;
use std::time::SystemTime;

use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::fs::{FileTypeKind, RyFileType};

// ============================================================================
// FsMetadata
// ============================================================================

/// metadata-ish thing that can back a `ry.Metadata`
///
/// `std::fs::Metadata` impls this here; other libs (eg walkdir 3, which has
/// its own `Metadata` type) impl it on a newtype in their own crate so
/// ryo3-std never has to depend on them.
pub trait FsMetadata: Send + Sync + 'static {
    fn file_type(&self) -> RyFileType;
    fn len(&self) -> u64;
    fn permissions(&self) -> RyPermissions;
    fn modified(&self) -> io::Result<SystemTime>;
    fn accessed(&self) -> io::Result<SystemTime>;
    fn created(&self) -> io::Result<SystemTime>;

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
}

// ============================================================================
// Metadata
// ============================================================================

#[pyclass(name = "Metadata", frozen, immutable_type)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
pub struct RyMetadata(Box<dyn FsMetadata>);

impl<T: FsMetadata> From<T> for RyMetadata {
    #[inline]
    fn from(m: T) -> Self {
        Self(Box::new(m))
    }
}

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
        self.0.file_type().kind() == FileTypeKind::Dir
    }

    #[getter]
    #[must_use]
    fn is_file(&self) -> bool {
        self.0.file_type().kind() == FileTypeKind::File
    }

    #[getter]
    #[must_use]
    fn is_symlink(&self) -> bool {
        self.0.file_type().kind() == FileTypeKind::Symlink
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
        self.0.permissions().readonly()
    }

    #[getter]
    fn permissions(&self) -> RyPermissions {
        self.0.permissions()
    }
}

// ============================================================================
// Permissions
// ============================================================================

#[pyclass(name = "Permissions", frozen, immutable_type, eq)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
#[derive(Clone, Debug)]
pub struct RyPermissions(PermissionsInner);

#[derive(Clone, Debug)]
enum PermissionsInner {
    Std(std::fs::Permissions),
    Faux { readonly: bool },
}

impl PartialEq for RyPermissions {
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (PermissionsInner::Std(a), PermissionsInner::Std(b)) => a == b,
            _ => self.readonly() == other.readonly(),
        }
    }
}

impl Eq for RyPermissions {}

impl From<std::fs::Permissions> for RyPermissions {
    fn from(p: std::fs::Permissions) -> Self {
        Self(PermissionsInner::Std(p))
    }
}

impl RyPermissions {
    #[must_use]
    pub fn new(p: std::fs::Permissions) -> Self {
        Self::from(p)
    }

    #[must_use]
    pub fn from_readonly(readonly: bool) -> Self {
        Self(PermissionsInner::Faux { readonly })
    }

    pub(crate) fn to_std_for(&self, path: &Path) -> io::Result<std::fs::Permissions> {
        match &self.0 {
            PermissionsInner::Std(p) => Ok(p.clone()),
            PermissionsInner::Faux { readonly } => {
                let mut p = std::fs::metadata(path)?.permissions();
                p.set_readonly(*readonly);
                Ok(p)
            }
        }
    }
}

#[pymethods]
impl RyPermissions {
    #[getter]
    #[must_use]
    fn readonly(&self) -> bool {
        match &self.0 {
            PermissionsInner::Std(p) => p.readonly(),
            PermissionsInner::Faux { readonly } => *readonly,
        }
    }

    fn __repr__(&self) -> &str {
        if self.readonly() {
            "Permissions<readonly=True>"
        } else {
            "Permissions<readonly=False>"
        }
    }
}
