mod buffered_file;
mod dir_entry;
mod file_read_stream;
mod file_type;
mod from;
mod functions;
mod metadata;
mod permissions;
mod read_dir;

pub use buffered_file::{BUF_SIZE, BufferedFile};
pub use dir_entry::RyDirEntry;
pub use file_read_stream::FileReadStreamOptions;
use file_read_stream::RyFileReadStream;
pub use file_type::{FileTypeKind, RyFileType};
pub use metadata::{FsMetadata, RyMetadata};
pub use permissions::RyPermissions;
use pyo3::prelude::*;
pub use read_dir::RyReadDir;

pub fn pymod_add(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<RyFileReadStream>()?;
    m.add_class::<RyFileType>()?;
    m.add_class::<RyDirEntry>()?;
    m.add_class::<RyReadDir>()?;
    m.add_class::<RyMetadata>()?;
    m.add_class::<RyPermissions>()?;
    m.add_function(wrap_pyfunction!(functions::canonicalize, m)?)?;
    m.add_function(wrap_pyfunction!(functions::copy, m)?)?;
    m.add_function(wrap_pyfunction!(functions::create_dir, m)?)?;
    m.add_function(wrap_pyfunction!(functions::create_dir_all, m)?)?;
    m.add_function(wrap_pyfunction!(functions::exists, m)?)?;
    m.add_function(wrap_pyfunction!(functions::hard_link, m)?)?;
    m.add_function(wrap_pyfunction!(functions::metadata, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read_dir, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read_link, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read_str, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read_stream, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read_text, m)?)?;
    m.add_function(wrap_pyfunction!(functions::read_to_string, m)?)?;
    m.add_function(wrap_pyfunction!(functions::remove_dir, m)?)?;
    m.add_function(wrap_pyfunction!(functions::remove_dir_all, m)?)?;
    m.add_function(wrap_pyfunction!(functions::remove_file, m)?)?;
    m.add_function(wrap_pyfunction!(functions::rename, m)?)?;
    m.add_function(wrap_pyfunction!(functions::set_permissions, m)?)?;
    m.add_function(wrap_pyfunction!(functions::soft_link, m)?)?;
    m.add_function(wrap_pyfunction!(functions::symlink_metadata, m)?)?;
    m.add_function(wrap_pyfunction!(functions::write, m)?)?;
    m.add_function(wrap_pyfunction!(functions::write_bytes, m)?)?;
    m.add_function(wrap_pyfunction!(functions::write_str, m)?)?;
    m.add_function(wrap_pyfunction!(functions::write_text, m)?)?;
    Ok(())
}
