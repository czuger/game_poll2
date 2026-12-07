use std::path::{Path, PathBuf};

use crate::error::Error;

const ROOT_MARKERS: [&str; 2] = [".git", "Cargo.toml"];

/// Walks up from `start` to the first directory containing `.git` or `Cargo.toml`.
///
/// # Errors
///
/// Returns [`Error::ProjectRootNotFound`] when no ancestor contains a marker.
pub fn find_project_root(start: &Path) -> Result<PathBuf, Error> {
    start
        .ancestors()
        .find(|dir| ROOT_MARKERS.iter().any(|marker| dir.join(marker).exists()))
        .map(Path::to_path_buf)
        .ok_or_else(|| Error::ProjectRootNotFound(start.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_root_from_nested_directory() {
        let nested = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/config");
        let root = find_project_root(&nested).unwrap();
        assert!(root.join("Cargo.toml").exists());
    }
}
