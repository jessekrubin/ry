use std::path::{Path, PathBuf};
use std::sync::Mutex;

use pyo3::prelude::*;
use pyo3::types::PyBytes;
use ryo3_bytes::{ReadableBuffer, RyBytes};
use ryo3_core::PyIoResultExt;
use ryo3_core::types::{PathLike, PyUtf8Bytes};
use ryo3_macro_rules::py_type_err;

use crate::fs::file_read_stream::RyFileReadStream;
use crate::fs::{RyMetadata, RyReadDir};

#[pyfunction]
#[pyo3(
    signature = (
        path,
        read_size = 65_536,
        *,
        offset = 0,
        buffered = true,
        strict = true
    )
)]
pub(crate) fn read_stream(
    path: PathBuf,
    read_size: usize,
    offset: u64,
    buffered: bool,
    strict: bool,
) -> PyResult<RyFileReadStream> {
    RyFileReadStream::py_new(path, read_size, offset, buffered, strict)
}

#[pyfunction]
pub(crate) fn read(py: Python<'_>, path: PathLike) -> PyResult<RyBytes> {
    let fbytes = py
        .detach(|| std::fs::read(&path))
        .map(Into::into)
        .map_py_io_err_with_path(path)?;
    Ok(fbytes)
}

#[pyfunction]
pub(crate) fn read_bytes(py: Python<'_>, path: PathLike) -> PyResult<Py<PyAny>> {
    let fbytes = py
        .detach(|| std::fs::read(&path))
        .map_py_io_err_with_path(path)?;
    Ok(PyBytes::new(py, &fbytes).into())
}

#[pyfunction]
#[pyo3(warn(
    message = "`ry.read_text` is deprecated; use `ry.read_str` instead [removal: v0.0.118]",
    category = pyo3::exceptions::PyDeprecationWarning
))]
pub(crate) fn read_text(py: Python<'_>, path: PathLike) -> PyResult<PyUtf8Bytes> {
    read_str(py, path)
}

fn write_impl<P: AsRef<Path>, C: AsRef<[u8]>>(fspath: P, b: C) -> PyResult<usize> {
    std::fs::write(fspath.as_ref(), b.as_ref()).map_py_io_err_with_path(fspath)?;
    Ok(b.as_ref().len())
}

#[pyfunction]
pub(crate) fn read_link(path: PathBuf) -> PyResult<PathBuf> {
    std::fs::read_link(&path).map_py_io_err_with_path(path)
}

#[pyfunction]
#[pyo3(warn(
    message = "`ry.read_to_string` is deprecated; use `ry.read_str` instead [removal: v0.0.118]",
    category = pyo3::exceptions::PyDeprecationWarning
))]
pub(crate) fn read_to_string(py: Python<'_>, path: PathLike) -> PyResult<PyUtf8Bytes> {
    read_str(py, path)
}

// invalid utf8 -> `UnicodeDecodeError`
#[pyfunction]
pub(crate) fn read_str(py: Python<'_>, path: PathLike) -> PyResult<PyUtf8Bytes> {
    let fbytes = py
        .detach(|| std::fs::read(&path))
        .map_py_io_err_with_path(path)?;
    Ok(fbytes.into())
}

#[pyfunction]
pub(crate) fn write(py: Python<'_>, path: PathBuf, data: &Bound<'_, PyAny>) -> PyResult<usize> {
    if let Ok(pystr) = data.cast_exact::<pyo3::types::PyString>() {
        let s = pystr.extract::<&str>()?;
        let bytes = s.as_bytes();
        py.detach(|| write_impl(path, bytes))
    } else if let Ok(b) = data.extract::<ReadableBuffer>() {
        write_bytes(py, path, b)
    } else {
        py_type_err!("write - expected str, bytes, bytes-like or buffer-protocol object")
    }
}

#[pyfunction]
#[expect(clippy::needless_pass_by_value, reason = "python extract")]
pub(crate) fn write_bytes(py: Python<'_>, path: PathBuf, buf: ReadableBuffer) -> PyResult<usize> {
    let bref = buf.as_ref();
    py.detach(|| write_impl(path, bref))
}

#[pyfunction]
#[pyo3(warn(
    message = "`ry.write_text` is deprecated; use `ry.write_str` instead [removal: v0.0.118]",
    category = pyo3::exceptions::PyDeprecationWarning
))]
pub(crate) fn write_text(py: Python<'_>, path: PathBuf, s: &str) -> PyResult<usize> {
    write_str(py, path, s)
}

#[pyfunction]
pub(crate) fn write_str(py: Python<'_>, path: PathBuf, s: &str) -> PyResult<usize> {
    let str_bytes = s.as_bytes();
    py.detach(|| std::fs::write(&path, str_bytes))
        .map_py_io_err_with_path(path)?;
    Ok(str_bytes.len())
}

#[pyfunction]
pub(crate) fn rename(py: Python<'_>, from: PathBuf, to: PathBuf) -> PyResult<()> {
    py.detach(|| std::fs::rename(&from, &to))
        .map_py_io_err_with_src_dst(from, to)
}

#[pyfunction]
pub(crate) fn metadata(path: PathLike) -> PyResult<RyMetadata> {
    let metadata = std::fs::metadata(&path).map_py_io_err_with_path(path)?;
    Ok(RyMetadata::from(metadata))
}

#[pyfunction]
pub(crate) fn copy(py: Python<'_>, from: PathBuf, to: PathBuf) -> PyResult<u64> {
    py.detach(|| std::fs::copy(&from, &to))
        .map_py_io_err_with_src_dst(from, to)
}

#[pyfunction]
pub(crate) fn remove_file(py: Python<'_>, path: PathLike) -> PyResult<()> {
    py.detach(|| std::fs::remove_file(&path))
        .map_py_io_err_with_path(path)
}

#[pyfunction]
pub(crate) fn remove_dir(py: Python<'_>, path: PathLike) -> PyResult<()> {
    py.detach(|| std::fs::remove_dir(&path))
        .map_py_io_err_with_path(path)
}

#[pyfunction]
pub(crate) fn remove_dir_all(py: Python<'_>, path: PathLike) -> PyResult<()> {
    py.detach(|| std::fs::remove_dir_all(&path))
        .map_py_io_err_with_path(path)
}

#[pyfunction]
pub(crate) fn create_dir(py: Python<'_>, path: PathLike) -> PyResult<()> {
    py.detach(|| std::fs::create_dir(&path))
        .map_py_io_err_with_path(path)
}

#[pyfunction]
pub(crate) fn create_dir_all(py: Python<'_>, path: PathLike) -> PyResult<()> {
    py.detach(|| std::fs::create_dir_all(&path))
        .map_py_io_err_with_path(path)
}

#[pyfunction]
pub(crate) fn canonicalize(py: Python<'_>, path: PathLike) -> PyResult<PathLike> {
    match path {
        PathLike::PathBuf(p) => {
            let resolved = py
                .detach(|| std::fs::canonicalize(&p))
                .map_py_io_err_with_path(p)?;
            Ok(PathLike::PathBuf(resolved))
        }
        PathLike::PyStr(s) => {
            let resolved = py
                .detach(|| std::fs::canonicalize(&*s))
                .map_py_io_err_with_path(&*s)?;
            Ok(PathLike::Str(resolved.to_string_lossy().to_string()))
        }
        PathLike::Str(s) => {
            let resolved = py
                .detach(|| std::fs::canonicalize(&s))
                .map_py_io_err_with_path(s)?;
            Ok(PathLike::Str(resolved.to_string_lossy().to_string()))
        }
    }
}

#[pyfunction]
pub(crate) fn exists(path: PathBuf) -> PyResult<bool> {
    std::fs::exists(&path).map_py_io_err_with_path(path)
}

#[pyfunction]
pub(crate) fn hard_link(py: Python<'_>, original: PathBuf, link: PathBuf) -> PyResult<()> {
    py.detach(|| std::fs::hard_link(&original, &link))
        .map_py_io_err_with_src_dst(original, link)
}

#[pyfunction]
pub(crate) fn soft_link(py: Python<'_>, original: PathBuf, link: PathBuf) -> PyResult<()> {
    cfg_select! {
        unix => {
            use std::os::unix::fs as unix_fs;
            py.detach(|| unix_fs::symlink(&original, &link))
                .map_py_io_err_with_src_dst(original, link)
        }
        windows => {
            use std::os::windows::fs as windows_fs;
            let metadata = py
                .detach(|| std::fs::metadata(&original))
                .map_py_io_err_with_path(&original)?;
            if metadata.is_dir() {
                py.detach(|| windows_fs::symlink_dir(&original, &link))
                    .map_py_io_err_with_src_dst(original, link)
            } else {
                py.detach(|| windows_fs::symlink_file(&original, &link))
                    .map_py_io_err_with_src_dst(original, link)
            }
        }
        _ => {
            let _ = (py, original, link);
            ryo3_macro_rules::pytodo_err!("soft_link is not implemented on this platform")
        }
    }
}

#[pyfunction]
pub(crate) fn symlink_metadata(path: PathBuf) -> PyResult<RyMetadata> {
    std::fs::symlink_metadata(&path)
        .map(RyMetadata::from)
        .map_py_io_err_with_path(path)
}

#[pyfunction]
#[expect(clippy::needless_pass_by_value)]
pub(crate) fn read_dir(path: PathLike) -> PyResult<RyReadDir> {
    let path_ref = path.as_ref();
    let iter = std::fs::read_dir(path_ref).map_py_io_err_with_path(path_ref)?;
    Ok(RyReadDir {
        path: path_ref.to_path_buf(),
        iter: Mutex::new(iter),
    })
}
