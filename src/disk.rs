//! Small reads from disk that every file-based repository shares.

use std::path::{Path, PathBuf};

/// The subfolders of a folder, sorted by name; none when the folder is missing.
///
/// # Errors
///
/// Returns an error when the folder exists but cannot be read.
pub async fn folders_in(folder_path: &Path) -> laravel::Result<Vec<PathBuf>> {
    entries_in(folder_path, true).await
}

/// The files directly in a folder, sorted by name; none when the folder is missing.
///
/// # Errors
///
/// Returns an error when the folder exists but cannot be read.
pub async fn files_in(folder_path: &Path) -> laravel::Result<Vec<PathBuf>> {
    entries_in(folder_path, false).await
}

async fn entries_in(folder_path: &Path, folders: bool) -> laravel::Result<Vec<PathBuf>> {
    if !tokio::fs::try_exists(folder_path).await? {
        return Ok(Vec::new());
    }
    let mut entry_paths = Vec::new();
    let mut entries = tokio::fs::read_dir(folder_path).await?;
    while let Some(entry) = entries.next_entry().await? {
        if entry.file_type().await?.is_dir() == folders {
            entry_paths.push(entry.path());
        }
    }
    entry_paths.sort();
    Ok(entry_paths)
}

/// The text of a file, or `None` when it does not exist.
///
/// # Errors
///
/// Returns an error when the file exists but cannot be read.
pub async fn read_if_present(file_path: &Path) -> laravel::Result<Option<String>> {
    if !tokio::fs::try_exists(file_path).await? {
        return Ok(None);
    }
    Ok(Some(tokio::fs::read_to_string(file_path).await?))
}

/// The last part of a path, as text.
pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A path relative to a root, with forward slashes.
pub fn relative_label(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
        .replace('\\', "/")
}
