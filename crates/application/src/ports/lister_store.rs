use crate::models::scan_entry::ScanEntry;
use domain::model::{
    file_entry::{FileEntry, FileWithMetadata},
    language::Language,
};
use std::{collections::HashMap, fmt::Display};

/// Persistence operations required by the application.
///
/// # Errors
/// Implementations return their associated error when a persistence operation fails.
pub trait ListerStore {
    type Error: Display;

    /// Saves the files belonging to a drive/category pair.
    ///
    /// # Errors
    /// Returns an error if the files cannot be persisted.
    fn save(
        &self,
        category: &str,
        drive: &str,
        available_space: u64,
        files: &[FileEntry],
    ) -> Result<usize, Self::Error>;

    /// Deletes data belonging to a drive and optionally a category.
    ///
    /// # Errors
    /// Returns an error if the deletion fails.
    fn delete(&self, drive: &str, category: Option<&str>) -> Result<(), Self::Error>;

    /// Retrieves category names belonging to a drive.
    ///
    /// # Errors
    /// Returns an error if the category names cannot be retrieved.
    fn find_all_category_names_for_drive(&self, drive: &str) -> Result<Vec<String>, Self::Error>;

    /// Compacts the underlying database.
    ///
    /// # Errors
    /// Returns an error if the database cannot be compacted.
    fn compact(&self) -> Result<u64, Self::Error>;

    /// Retrieves all category names, independently of drive.
    ///
    /// # Errors
    /// Returns an error if the category names cannot be retrieved.
    fn find_all_category_names(&self) -> Result<Vec<String>, Self::Error>;

    /// Retrieves all drive names.
    ///
    /// # Errors
    /// Returns an error if the drive names cannot be retrieved.
    fn find_all_drive_names(&self) -> Result<Vec<String>, Self::Error>;

    /// Counts files matching the supplied filters.
    ///
    /// # Errors
    /// Returns an error if the count query fails.
    fn count_search_results(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
    ) -> Result<u64, Self::Error>;

    /// Searches files using the supplied filters and pagination.
    ///
    /// # Errors
    /// Returns an error if the search query fails.
    fn search_files_paginated(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
        page: u64,
        page_size: u64,
    ) -> Result<Vec<FileWithMetadata>, Self::Error>;

    fn translations(&self) -> (Language, HashMap<String, String>);

    /// Retrieves the persisted application language.
    ///
    /// # Errors
    /// Returns an error if the language cannot be retrieved.
    fn get_language(&self) -> Result<Language, Self::Error>;

    /// Persists the application language.
    ///
    /// # Errors
    /// Returns an error if the language cannot be saved.
    fn set_language(&self, language: &Language) -> Result<(), Self::Error>;

    /// Retrieves all recorded scans.
    ///
    /// # Errors
    /// Returns an error if the scans cannot be retrieved.
    fn find_all_scans(&self) -> Result<Vec<ScanEntry>, Self::Error>;

    /// Deletes a scan by its identifier.
    ///
    /// # Errors
    /// Returns an error if the scan cannot be deleted.
    fn delete_scan(&self, id: i64) -> Result<(), Self::Error>;
}
