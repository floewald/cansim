//! Preference resolution only: no directory creation, capture or file migration.

use std::fmt;
use std::path::{Path, PathBuf};

pub const MAX_RECORDING_DIRECTORY_BYTES: usize = 4096;

/// Immutable selection. A future capture binds its own destination at start;
/// replacing this preference cannot redirect an already active writer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordingStorageSettings {
    default_directory: PathBuf,
    custom_directory: Option<PathBuf>,
}

impl RecordingStorageSettings {
    pub fn resolve(
        default_directory: impl Into<PathBuf>,
        custom_directory: Option<&str>,
    ) -> Result<Self, RecordingStorageSettingsError> {
        let default_directory = default_directory.into();
        if !valid_directory(&default_directory) {
            return Err(RecordingStorageSettingsError::InvalidDefaultDirectory);
        }
        let custom_directory = custom_directory.map(PathBuf::from);
        if custom_directory
            .as_ref()
            .is_some_and(|path| !valid_directory(path))
        {
            return Err(RecordingStorageSettingsError::InvalidCustomDirectory);
        }
        Ok(Self {
            default_directory,
            custom_directory,
        })
    }

    #[must_use]
    pub fn default_directory(&self) -> &Path {
        &self.default_directory
    }

    #[must_use]
    pub fn custom_directory(&self) -> Option<&Path> {
        self.custom_directory.as_deref()
    }

    #[must_use]
    pub fn effective_directory(&self) -> &Path {
        self.custom_directory().unwrap_or(self.default_directory())
    }
}

fn valid_directory(path: &Path) -> bool {
    let bytes = path.as_os_str().as_encoded_bytes();
    path.is_absolute() && bytes.len() <= MAX_RECORDING_DIRECTORY_BYTES && !bytes.contains(&0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingStorageSettingsError {
    InvalidDefaultDirectory,
    InvalidCustomDirectory,
}

impl fmt::Display for RecordingStorageSettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self {
            Self::InvalidDefaultDirectory => "default",
            Self::InvalidCustomDirectory => "custom",
        };
        write!(
            f,
            "{kind} recording directory must be an absolute native path without NUL, at most {MAX_RECORDING_DIRECTORY_BYTES} bytes; shell expansion is not supported"
        )
    }
}

impl std::error::Error for RecordingStorageSettingsError {}
