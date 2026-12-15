use pyo3::prelude::*;
use pyo3::sync::PyOnceLock;
use ryo3_core::PyFromStr;

static PY_FILE_TYPE_CACHE: [PyOnceLock<Py<RyFileType>>; FileTypeKind::COUNT] =
    [const { PyOnceLock::new() }; FileTypeKind::COUNT];

fn py_file_type_cached(py: Python<'_>, kind: FileTypeKind) -> PyResult<Py<RyFileType>> {
    PY_FILE_TYPE_CACHE[kind as usize]
        .get_or_try_init(py, || Py::new(py, RyFileType(kind)))
        .map(|obj| obj.clone_ref(py))
}

/// file-kind, independent of any lib's `FileType`
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum FileTypeKind {
    Dir = 0,
    File = 1,
    Symlink = 2,
    BlockDevice = 3,
    CharDevice = 4,
    Fifo = 5,
    Socket = 6,
    SymlinkDir = 7,
    SymlinkFile = 8,
    Unknown = 9,
}

const _: () = assert!(FileTypeKind::Unknown as usize + 1 == FileTypeKind::COUNT);

impl FileTypeKind {
    pub const COUNT: usize = 10;

    #[must_use]
    pub const fn is_symlink(self) -> bool {
        matches!(self, Self::Symlink | Self::SymlinkDir | Self::SymlinkFile)
    }
}

#[pyclass(name = "FileType", frozen, immutable_type, eq, hash)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct RyFileType(pub(crate) FileTypeKind);

impl RyFileType {
    #[must_use]
    pub fn new(ft: std::fs::FileType) -> Self {
        Self::from(ft)
    }

    #[must_use]
    pub fn kind(self) -> FileTypeKind {
        self.0
    }
}

#[expect(clippy::trivially_copy_pass_by_ref)]
#[pymethods]
impl RyFileType {
    #[new]
    fn py_new(py: Python<'_>, t: &str) -> PyResult<Py<Self>> {
        let kind = FileTypeKind::py_from_str(t)?;
        py_file_type_cached(py, kind)
    }

    fn __str__<'py>(&self, py: Python<'py>) -> &'py Bound<'py, pyo3::types::PyString> {
        match self.0 {
            FileTypeKind::Dir => pyo3::intern!(py, "dir"),
            FileTypeKind::File => pyo3::intern!(py, "file"),
            FileTypeKind::Symlink => pyo3::intern!(py, "symlink"),
            FileTypeKind::BlockDevice => pyo3::intern!(py, "block-device"),
            FileTypeKind::CharDevice => pyo3::intern!(py, "char-device"),
            FileTypeKind::Fifo => pyo3::intern!(py, "fifo"),
            FileTypeKind::Socket => pyo3::intern!(py, "socket"),
            FileTypeKind::SymlinkDir => pyo3::intern!(py, "symlink-dir"),
            FileTypeKind::SymlinkFile => pyo3::intern!(py, "symlink-file"),
            FileTypeKind::Unknown => pyo3::intern!(py, "unknown"),
        }
    }

    fn __repr__<'py>(&self, py: Python<'py>) -> &'py Bound<'py, pyo3::types::PyString> {
        match self.0 {
            FileTypeKind::Dir => pyo3::intern!(py, "FileType(\"dir\")"),
            FileTypeKind::File => pyo3::intern!(py, "FileType(\"file\")"),
            FileTypeKind::Symlink => pyo3::intern!(py, "FileType(\"symlink\")"),
            FileTypeKind::BlockDevice => pyo3::intern!(py, "FileType(\"block-device\")"),
            FileTypeKind::CharDevice => pyo3::intern!(py, "FileType(\"char-device\")"),
            FileTypeKind::Fifo => pyo3::intern!(py, "FileType(\"fifo\")"),
            FileTypeKind::Socket => pyo3::intern!(py, "FileType(\"socket\")"),
            FileTypeKind::SymlinkDir => pyo3::intern!(py, "FileType(\"symlink-dir\")"),
            FileTypeKind::SymlinkFile => pyo3::intern!(py, "FileType(\"symlink-file\")"),
            FileTypeKind::Unknown => pyo3::intern!(py, "FileType(\"unknown\")"),
        }
    }

    #[getter]
    #[must_use]
    fn is_dir(&self) -> bool {
        self.0 == FileTypeKind::Dir
    }

    #[getter]
    #[must_use]
    fn is_file(&self) -> bool {
        self.0 == FileTypeKind::File
    }

    // incl symlink-dir/symlink-file (like std)
    #[getter]
    #[must_use]
    fn is_symlink(&self) -> bool {
        self.0.is_symlink()
    }

    #[getter]
    #[must_use]
    fn is_block_device(&self) -> bool {
        self.0 == FileTypeKind::BlockDevice
    }

    #[getter]
    #[must_use]
    fn is_char_device(&self) -> bool {
        self.0 == FileTypeKind::CharDevice
    }

    #[getter]
    #[must_use]
    fn is_fifo(&self) -> bool {
        self.0 == FileTypeKind::Fifo
    }

    #[getter]
    #[must_use]
    fn is_socket(&self) -> bool {
        self.0 == FileTypeKind::Socket
    }

    #[getter]
    #[must_use]
    fn is_symlink_dir(&self) -> bool {
        self.0 == FileTypeKind::SymlinkDir
    }

    #[getter]
    #[must_use]
    fn is_symlink_file(&self) -> bool {
        self.0 == FileTypeKind::SymlinkFile
    }

    #[getter]
    #[must_use]
    fn is_unknown(&self) -> bool {
        self.0 == FileTypeKind::Unknown
    }

    #[expect(clippy::wrong_self_convention)]
    pub(crate) fn to_py<'py>(&self, py: Python<'py>) -> &'py Bound<'py, pyo3::types::PyString> {
        self.__str__(py)
    }

    // TODO: add class attrs? eg `ry.FileType.DIR`
}
