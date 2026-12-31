use std::fs;
use std::path::{Path, PathBuf};
use sysinfo::{DiskRefreshKind, Disks};

#[derive(Clone, Debug)]
pub struct Drive {
    pub name: String,
    pub mount_point: PathBuf,
    pub available_space: u64,
}

#[derive(Clone, Debug)]
pub struct Folder {
    pub name: String,
    pub path: PathBuf,
}

/// All mounted drives, ordered by mount point.
///
/// # Errors
///
/// Returns a [`sysinfo::Error`] if the disk information cannot be read.
pub fn discover_drives() -> Result<Vec<Drive>, sysinfo::Error> {
    let disks = Disks::new_with_refreshed_list_specifics(DiskRefreshKind::with_storage(
        DiskRefreshKind::default(),
    ))?;

    let mut drives: Vec<Drive> = disks
        .iter()
        .map(|disk| {
            let mut name = disk.name().to_string_lossy().into_owned();
            // An unlabelled volume has no name; use "D:" rather than nothing.
            if name.trim().is_empty() {
                name = disk
                    .mount_point()
                    .to_string_lossy()
                    .trim_end_matches('\\')
                    .to_string();
            }
            Drive {
                name,
                mount_point: disk.mount_point().to_path_buf(),
                available_space: disk.available_space(),
            }
        })
        .collect();

    drives.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));
    drives.dedup_by(|a, b| a.mount_point == b.mount_point);
    Ok(drives)
}

/// Top-level folders of a drive, without hidden and system ones.
#[must_use]
pub fn discover_folders(root: &Path) -> Vec<Folder> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };

    let mut folders: Vec<Folder> = entries
        .flatten()
        .filter(is_visible_directory)
        .map(|entry| Folder {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry.path(),
        })
        .collect();

    folders.sort_by_key(|folder| folder.name.to_lowercase());
    folders
}

#[cfg(windows)]
fn is_visible_directory(entry: &fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN_OR_SYSTEM: u32 = 0x2 | 0x4;

    entry
        .metadata()
        .is_ok_and(|m| m.is_dir() && m.file_attributes() & HIDDEN_OR_SYSTEM == 0)
}

#[cfg(not(windows))]
fn is_visible_directory(entry: &fs::DirEntry) -> bool {
    !entry.file_name().to_string_lossy().starts_with('.')
        && entry.file_type().is_ok_and(|kind| kind.is_dir())
}
