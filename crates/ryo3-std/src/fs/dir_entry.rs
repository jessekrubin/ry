use std::ffi::OsString;
use std::path::PathBuf;

use pyo3::prelude::*;
use ryo3_core::PyIoResultExt;
use ryo3_core::repr::PyStrRepr;

use crate::fs::{RyFileType, RyMetadata};

#[pyclass(name = "DirEntry", frozen, immutable_type)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
pub struct RyDirEntry(pub(crate) std::fs::DirEntry);

#[pymethods]
impl RyDirEntry {
    fn __repr__(&self) -> String {
        let path = self.0.path();
        let path = path.to_string_lossy();
        format!("DirEntry({})", PyStrRepr::new(&path).single_quote())
    }

    #[must_use]
    fn __fspath__(&self) -> OsString {
        self.0.path().into_os_string()
    }

    #[getter]
    fn path(&self) -> PathBuf {
        self.0.path()
    }

    #[getter]
    fn filename(&self) -> OsString {
        self.0.file_name()
    }

    fn file_type(&self) -> PyResult<RyFileType> {
        let file_type = self.0.file_type().map_py_io_err_with_path(self.0.path())?;
        Ok(RyFileType::from(file_type))
    }

    fn metadata(&self) -> PyResult<RyMetadata> {
        let metadata = self.0.metadata().map_py_io_err_with_path(self.0.path())?;
        Ok(RyMetadata::from(metadata))
    }
}
