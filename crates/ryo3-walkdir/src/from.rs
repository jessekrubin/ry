//! walkdir types -> ryo3-std types
use std::io;
use std::time::SystemTime;

use ryo3_std::fs::{FileTypeKind, FsMetadata, RyFileType, RyPermissions};

pub(crate) struct WalkDirFileType(pub(crate) walkdir::FileType);

pub(crate) struct WalkDirPermissions(pub(crate) walkdir::Permissions);

pub(crate) struct WalkDirMetadata(pub(crate) walkdir::Metadata);

impl From<WalkDirFileType> for FileTypeKind {
    fn from(WalkDirFileType(ft): WalkDirFileType) -> Self {
        cfg_select! {
            unix => {
                use walkdir::os::unix::FileTypeExt;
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
                use walkdir::os::windows::FileTypeExt;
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

impl From<WalkDirFileType> for RyFileType {
    fn from(ft: WalkDirFileType) -> Self {
        Self::from(FileTypeKind::from(ft))
    }
}

impl From<WalkDirPermissions> for RyPermissions {
    fn from(WalkDirPermissions(p): WalkDirPermissions) -> Self {
        cfg_select! {
            unix => {
                use std::os::unix::fs::PermissionsExt as _;

                use walkdir::os::unix::PermissionsExt as _;
                Self::from(std::fs::Permissions::from_mode(p.mode()))
            }
            // readonly only
            _ => Self::from_readonly(p.readonly()),
        }
    }
}

impl FsMetadata for WalkDirMetadata {
    #[inline]
    fn file_type(&self) -> RyFileType {
        WalkDirFileType(self.0.file_type()).into()
    }

    #[inline]
    fn len(&self) -> u64 {
        self.0.len()
    }

    #[inline]
    fn permissions(&self) -> RyPermissions {
        WalkDirPermissions(self.0.permissions()).into()
    }

    #[inline]
    fn modified(&self) -> io::Result<SystemTime> {
        self.0.modified()
    }

    #[inline]
    fn accessed(&self) -> io::Result<SystemTime> {
        self.0.accessed()
    }

    #[inline]
    fn created(&self) -> io::Result<SystemTime> {
        self.0.created()
    }

    #[inline]
    fn is_dir(&self) -> bool {
        self.0.is_dir()
    }

    #[inline]
    fn is_file(&self) -> bool {
        self.0.is_file()
    }

    #[inline]
    fn is_symlink(&self) -> bool {
        self.0.is_symlink()
    }

    #[inline]
    fn readonly(&self) -> bool {
        self.0.permissions().readonly()
    }
}
