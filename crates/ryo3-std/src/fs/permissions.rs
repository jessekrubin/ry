use std::io;
use std::path::Path;

use pyo3::prelude::*;

#[pyclass(name = "Permissions", frozen, immutable_type, eq)]
#[cfg_attr(feature = "ry", pyo3(module = "ry.ryo3"))]
#[derive(Clone, Debug)]
pub struct RyPermissions(pub(crate) PermissionsInner);

#[derive(Clone, Debug)]
pub(crate) enum PermissionsInner {
    Std(std::fs::Permissions),
    // std can't build `Permissions` from windows attrs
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
    pub(crate) fn readonly(&self) -> bool {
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
