//! Bounded discovery of candidate directories in one host-selected root.
//! A filename is only a candidate: the reader must still verify its contents.

use std::{fmt, fs, io, path::Path};

#[derive(Debug)]
pub enum VirtualCatalogError {
    Io(io::Error),
    TooManyEntries,
    TooManyCandidates,
}

impl fmt::Display for VirtualCatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "virtual recording discovery: {error}"),
            Self::TooManyEntries => write!(f, "virtual recording root exceeds 1024 entries"),
            Self::TooManyCandidates => write!(f, "virtual recording root exceeds 128 candidates"),
        }
    }
}

impl std::error::Error for VirtualCatalogError {}

/// Finds at most 128 candidate names, without opening or validating recordings.
/// A missing root means no recordings have been created there yet. Exceeding
/// either limit is an error rather than an arbitrary, misleading partial list.
pub fn scan_virtual_catalog(root: &Path) -> Result<Vec<String>, VirtualCatalogError> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(VirtualCatalogError::Io(error)),
    };
    let mut candidates = Vec::new();
    for (index, entry) in entries.enumerate() {
        if index >= 1024 {
            return Err(VirtualCatalogError::TooManyEntries);
        }
        let entry = entry.map_err(VirtualCatalogError::Io)?;
        // file_type does not follow symlinks. A listing cannot authorize a
        // linked directory as an owned artifact.
        if !entry.file_type().map_err(VirtualCatalogError::Io)?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some(suffix) = name.strip_prefix("virtual-") else {
            continue;
        };
        let components: Vec<_> = suffix.split('-').collect();
        if components.len() != 4
            || components.iter().any(|part| {
                part.is_empty()
                    || part.len() > 39
                    || !part.bytes().all(|byte| byte.is_ascii_digit())
            })
        {
            continue;
        }
        if candidates.len() == 128 {
            return Err(VirtualCatalogError::TooManyCandidates);
        }
        candidates.push(name.to_owned());
    }
    candidates.sort_unstable();
    Ok(candidates)
}
