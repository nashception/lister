use domain::model::file_entry::FileEntry;
use std::num::NonZero;
use std::path::{Path, PathBuf, StripPrefixError};
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Debug, thiserror::Error)]
pub enum DirectoryScannerError {
    #[error("Relative path error: {0}")]
    RelativePath(#[from] StripPrefixError),

    #[error("Filesystem error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Filesystem traversal channel disconnected unexpectedly")]
    ChannelDisconnected,

    #[error("Filesystem traversal error: {0}")]
    Traversal(#[from] dua_core::Error),

    #[error("Metadata was not collected for a filesystem entry")]
    MissingMetadata,

    #[error("Could not save scanned directory: {0}")]
    Callback(String),
}

/// Recursively scans a directory and returns its files.
///
/// # Errors
/// Returns an error if traversal, metadata retrieval, or relative path
/// calculation fails.
pub fn scan_directory(directory: &Path) -> Result<Vec<FileEntry>, DirectoryScannerError> {
    let count = AtomicUsize::new(0);
    scan_directory_counted(directory, &count)
}

/// Recursively scans a directory and updates the file count as files are found.
///
/// Directory traversal is parallel. Symbolic links are not followed.
///
/// # Errors
/// Returns an error if traversal, metadata retrieval, or relative path
/// calculation fails.
pub fn scan_directory_counted(
    directory: &Path,
    count: &AtomicUsize,
) -> Result<Vec<FileEntry>, DirectoryScannerError> {
    let mut files = None;
    scan_directories_counted(&[directory.to_path_buf()], count, |_, scanned_files| {
        files = Some(scanned_files);
        Ok(())
    })?;
    Ok(files.unwrap_or_default())
}

/// Scans multiple directories using one shared parallel worker pool.
///
/// Each directory's files are passed to `on_directory_scanned` as soon as its
/// traversal finishes. Symbolic links are not followed.
///
/// # Errors
/// Returns an error if traversal, metadata retrieval, relative path
/// calculation, or the callback fails.
pub fn scan_directories_counted<F>(
    directories: &[PathBuf],
    count: &AtomicUsize,
    mut on_directory_scanned: F,
) -> Result<(), DirectoryScannerError>
where
    F: FnMut(usize, Vec<FileEntry>) -> Result<(), String>,
{
    if directories.is_empty() {
        return Ok(());
    }

    let threads = std::thread::available_parallelism().map_or(1, NonZero::get);

    let roots = directories.iter().cloned().enumerate();

    let mut walker = dua_core::MultiWalk::prepare(
        threads,
        dua_core::Order::Completion,
        dua_core::Options::default(),
    )
    .start_paths(roots, |_, _| true);

    let mut files_by_root = (0..directories.len())
        .map(|_| Vec::new())
        .collect::<Vec<Vec<FileEntry>>>();

    while let Some((root_index, event)) = walker
        .recv(None)
        .map_err(|_| DirectoryScannerError::ChannelDisconnected)?
    {
        match event {
            dua_core::RootEvent::Entries(entries) => {
                for entry in entries {
                    let entry = entry?;

                    if !entry.file_type.is_file() {
                        continue;
                    }

                    let relative_path = entry
                        .path()
                        .strip_prefix(&directories[root_index])?
                        .to_string_lossy()
                        .into_owned();

                    let metadata = entry
                        .metadata
                        .ok_or(DirectoryScannerError::MissingMetadata)??;

                    files_by_root[root_index].push(FileEntry {
                        path: relative_path,
                        size_bytes: metadata.len(),
                    });

                    count.fetch_add(1, Ordering::Relaxed);
                }
            }

            dua_core::RootEvent::Finished => {
                let files = std::mem::take(&mut files_by_root[root_index]);

                on_directory_scanned(root_index, files).map_err(DirectoryScannerError::Callback)?;
            }

            dua_core::RootEvent::WorkerFailed(error) => {
                return Err(error.into());
            }
        }
    }

    Ok(())
}
