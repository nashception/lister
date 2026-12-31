use crate::models::scan_entry::ScanEntry;
use crate::ports::lister_store::ListerStore;
use domain::model::{
    file_entry::{FileEntry, FileWithMetadata},
    language::Language,
};
use std::collections::HashMap;

/// Application facade used by the desktop UI. Generic over the storage adapter,
/// so calls are statically dispatched and the UI does not depend on rusqlite.
pub struct ListerService<S> {
    store: S,
}

impl<S: ListerStore> ListerService<S> {
    pub const fn new(store: S) -> Self {
        Self { store }
    }

    /// Saves files for a drive/category pair.
    ///
    /// # Errors
    /// Returns the storage error if saving fails.
    pub fn save(
        &self,
        category: &str,
        drive: &str,
        available_space: u64,
        files: &[FileEntry],
    ) -> Result<usize, S::Error> {
        self.store.save(category, drive, available_space, files)
    }

    /// Deletes data belonging to a drive and optionally a category.
    ///
    /// # Errors
    /// Returns the storage error if deletion fails.
    pub fn delete(&self, drive: &str, category: Option<&str>) -> Result<(), S::Error> {
        self.store.delete(drive, category)
    }

    /// Retrieves category names belonging to a drive.
    ///
    /// # Errors
    /// Returns the storage error if retrieval fails.
    pub fn find_all_category_names_for_drive(&self, drive: &str) -> Result<Vec<String>, S::Error> {
        self.store.find_all_category_names_for_drive(drive)
    }

    /// Compacts the underlying database.
    ///
    /// # Errors
    /// Returns the storage error if compaction fails.
    pub fn compact(&self) -> Result<u64, S::Error> {
        self.store.compact()
    }

    /// Retrieves all category names, independently of drive.
    ///
    /// # Errors
    /// Returns the storage error if retrieval fails.
    pub fn find_all_category_names(&self) -> Result<Vec<String>, S::Error> {
        self.store.find_all_category_names()
    }

    /// Retrieves all drive names.
    ///
    /// # Errors
    /// Returns the storage error if retrieval fails.
    pub fn find_all_drive_names(&self) -> Result<Vec<String>, S::Error> {
        self.store.find_all_drive_names()
    }

    /// Counts files matching the supplied filters.
    ///
    /// # Errors
    /// Returns the storage error if the count query fails.
    pub fn count_search_results(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
    ) -> Result<u64, S::Error> {
        self.store
            .count_search_results(selected_drive, selected_category, query)
    }

    /// Searches files using the supplied filters and pagination.
    ///
    /// # Errors
    /// Returns the storage error if the search query fails.
    pub fn search_files_paginated(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
        page: u64,
        page_size: u64,
    ) -> Result<Vec<FileWithMetadata>, S::Error> {
        self.store
            .search_files_paginated(selected_drive, selected_category, query, page, page_size)
    }

    pub fn translations(&self) -> (Language, HashMap<String, String>) {
        self.store.translations()
    }

    /// Retrieves the persisted application language.
    ///
    /// # Errors
    /// Returns the storage error if the language cannot be retrieved.
    pub fn get_language(&self) -> Result<Language, S::Error> {
        self.store.get_language()
    }

    /// Persists the application language.
    ///
    /// # Errors
    /// Returns the storage error if the language cannot be saved.
    pub fn set_language(&self, language: &Language) -> Result<(), S::Error> {
        self.store.set_language(language)
    }

    /// Retrieves all recorded scans.
    ///
    /// # Errors
    /// Returns the storage error if retrieval fails.
    pub fn find_all_scans(&self) -> Result<Vec<ScanEntry>, S::Error> {
        self.store.find_all_scans()
    }

    /// Deletes a scan by its identifier.
    ///
    /// # Errors
    /// Returns the storage error if deletion fails.
    pub fn delete_scan(&self, id: i64) -> Result<(), S::Error> {
        self.store.delete_scan(id)
    }
}
