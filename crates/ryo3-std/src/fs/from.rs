use pyo3::prelude::*;
use ryo3_core::PyFromStr;
use ryo3_macro_rules::py_value_err;

use crate::fs::permissions::PermissionsInner;
use crate::fs::{FileTypeKind, FsMetadata, RyDirEntry, RyFileType, RyMetadata, RyPermissions};

// ============================================================================
// FileTypeKind
// ============================================================================

impl From<std::fs::FileType> for FileTypeKind {
    fn from(ft: std::fs::FileType) -> Self {
        cfg_select! {
            unix => {
                use std::os::unix::fs::FileTypeExt;
                if ft.is_dir() {
                    Self::Dir
                } else if ft.is_file() {
                    Self::File
                } else if ft.is_symlink() {
                    Self::Symlink
                } else if ft.is_block_device() {
                    Self::BlockDevice
                } else if ft.is_char_device() {
                    Self::CharDevice
                } else if ft.is_fifo() {
                    Self::Fifo
                } else if ft.is_socket() {
                    Self::Socket
                } else {
                    Self::Unknown
                }
            }
            // symlinks are always symlink-dir/symlink-file on windows
            windows => {
                use std::os::windows::fs::FileTypeExt;
                if ft.is_symlink_dir() {
                    Self::SymlinkDir
                } else if ft.is_symlink_file() {
                    Self::SymlinkFile
                } else if ft.is_dir() {
                    Self::Dir
                } else if ft.is_file() {
                    Self::File
                } else {
                    Self::Unknown
                }
            }
            _ => {
                if ft.is_dir() {
                    Self::Dir
                } else if ft.is_file() {
                    Self::File
                } else if ft.is_symlink() {
                    Self::Symlink
                } else {
                    Self::Unknown
                }
            }
        }
    }
}

// ============================================================================
// RyFileType
// ============================================================================

impl From<FileTypeKind> for RyFileType {
    #[inline]
    fn from(kind: FileTypeKind) -> Self {
        Self(kind)
    }
}

impl From<std::fs::FileType> for RyFileType {
    #[inline]
    fn from(ft: std::fs::FileType) -> Self {
        Self(FileTypeKind::from(ft))
    }
}

// ============================================================================
// RyMetadata
// ============================================================================

impl<T: FsMetadata> From<T> for RyMetadata {
    #[inline]
    fn from(m: T) -> Self {
        Self(Box::new(m))
    }
}

// ============================================================================
// RyPermissions
// ============================================================================

impl From<std::fs::Permissions> for RyPermissions {
    #[inline]
    fn from(p: std::fs::Permissions) -> Self {
        Self(PermissionsInner::Std(p))
    }
}

// ============================================================================
// RyDirEntry
// ============================================================================

impl From<std::fs::DirEntry> for RyDirEntry {
    #[inline]
    fn from(de: std::fs::DirEntry) -> Self {
        Self(de)
    }
}

// ============================================================================
// from str
// ============================================================================

impl PyFromStr for FileTypeKind {
    fn py_from_str(s: &str) -> PyResult<Self> {
        match s {
            "d" | "dir" | "directory" => Ok(Self::Dir),
            "f" | "file" => Ok(Self::File),
            "l" | "s" | "symlink" | "link" => Ok(Self::Symlink),
            "block-device" => Ok(Self::BlockDevice),
            "char-device" => Ok(Self::CharDevice),
            "fifo" => Ok(Self::Fifo),
            "socket" => Ok(Self::Socket),
            "symlink-dir" => Ok(Self::SymlinkDir),
            "symlink-file" => Ok(Self::SymlinkFile),
            "unknown" => Ok(Self::Unknown),
            _ => py_value_err!(
                "invalid file type string: {s} - must be one of 'd'/'dir'/'directory', 'f'/'file', 'l'/'s'/'symlink'/'link', 'unknown', 'fifo', 'socket', 'block-device', 'char-device', 'symlink-dir', 'symlink-file'"
            ),
        }
    }
}

impl PyFromStr for RyFileType {
    #[inline]
    fn py_from_str(s: &str) -> PyResult<Self> {
        FileTypeKind::py_from_str(s).map(Self)
    }
}
