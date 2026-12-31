use crate::database::pool::{InfrastructureError, SqliteRepositoryPool};
use crate::i18n::json_translation_loader::load_translations;
use application::models::scan_entry::ScanEntry;
use application::ports::lister_store::ListerStore;
use domain::model::{
    file_entry::{FileEntry, FileWithMetadata},
    language::Language,
};
use rusqlite::types::Value;
use rusqlite::{OptionalExtension, Row, params};
use std::collections::HashMap;
use std::path::Path;
use time::macros::format_description;
use time::{OffsetDateTime, PlainDateTime};

pub struct ListerRepository {
    pool: SqliteRepositoryPool,
}

impl ListerRepository {
    #[must_use]
    pub const fn new(pool: SqliteRepositoryPool) -> Self {
        Self { pool }
    }

    /// Saves files and their associated drive/category metadata.
    ///
    /// # Errors
    /// Returns an error if the database operation fails.
    pub fn save(
        &self,
        category: &str,
        drive: &str,
        drive_available_space: u64,
        files: &[FileEntry],
    ) -> Result<usize, InfrastructureError> {
        self.pool.execute_in_transaction(|tx| {
            let category_id: i64 = tx.query_row("INSERT INTO category(name) VALUES (?1) ON CONFLICT(name) DO UPDATE SET name=excluded.name RETURNING id",
                                                [category], |r| r.get(0))?;
            tx.execute("INSERT INTO drive(name, available_space) VALUES (?1, ?2) ON CONFLICT(name) DO UPDATE SET available_space=excluded.available_space",
                       params![drive, to_i64(drive_available_space)])?;
            let drive_id: i64 = tx.query_row("SELECT id FROM drive WHERE name=?1", [drive], |r| r.get(0))?;
            tx.execute("INSERT INTO drive_category(drive_id,category_id,insertion_time) VALUES (?1,?2,?3) ON CONFLICT(drive_id,category_id) DO NOTHING",
                       params![drive_id, category_id, local_now().format(format_description!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond]" ))?])?;
            let association_id: i64 = tx.query_row("SELECT id FROM drive_category WHERE drive_id=?1 AND category_id=?2",
                                                   params![drive_id, category_id], |r| r.get(0))?;
            tx.execute("DELETE FROM file WHERE drive_category_id=?1",
                       [association_id])?;
            let mut statement = tx.prepare("INSERT INTO file(drive_category_id,path,weight) VALUES (?1,?2,?3)")?;
            let mut inserted = 0;
            for file in files {
                statement.execute(params![association_id, file.path, to_i64(file.size_bytes)])?;
                inserted += 1;
            }
            Ok(inserted)
        })
    }

    /// # Errors
    /// Returns an error if the requested data cannot be deleted.
    pub fn delete(&self, drive: &str, category: Option<&str>) -> Result<(), InfrastructureError> {
        self.pool.execute_in_transaction(|tx| {
            if let Some(category) = category {
                tx.execute("DELETE FROM drive_category WHERE drive_id=(SELECT id FROM drive WHERE name=?1) AND category_id=(SELECT id FROM category WHERE name=?2)", params![drive, category])?;
            } else {
                tx.execute("DELETE FROM drive_category WHERE drive_id=(SELECT id FROM drive WHERE name=?1)", [drive])?;
            }
            tx.execute("DELETE FROM category WHERE NOT EXISTS (SELECT 1 FROM drive_category dc WHERE dc.category_id=category.id)", [])?;
            tx.execute("DELETE FROM drive WHERE NOT EXISTS (SELECT 1 FROM drive_category dc WHERE dc.drive_id=drive.id)", [])?;
            Ok(())
        })
    }

    /// # Errors
    /// Returns an error if the files cannot be deleted.
    pub fn delete_files_for_category_and_drive(
        &self,
        category: &str,
        drive: &str,
    ) -> Result<usize, InfrastructureError> {
        self.pool.execute_db_operation(|conn| Ok(conn.execute("DELETE FROM file WHERE drive_category_id=(SELECT dc.id FROM drive_category dc JOIN drive d ON d.id=dc.drive_id JOIN category c ON c.id=dc.category_id WHERE d.name=?1 AND c.name=?2)", params![drive, category])?))
    }

    fn search_pattern(query: &str) -> String {
        format!("%{}%", query.replace(' ', "_"))
    }

    /// # Errors
    /// Returns an error if category names cannot be retrieved.
    pub fn find_all_category_names_for_drive(
        &self,
        drive: &str,
    ) -> Result<Vec<String>, InfrastructureError> {
        self.pool.execute_db_operation(|conn| {
            let mut stmt = conn.prepare("SELECT DISTINCT c.name FROM category c JOIN drive_category dc ON dc.category_id=c.id JOIN drive d ON d.id=dc.drive_id WHERE d.name=?1 ORDER BY c.name")?;
            Ok(stmt.query_map([drive], |r| r.get(0))?.collect::<Result<Vec<String>, _>>()?)
        })
    }

    /// # Errors
    /// Returns an error if the database cannot be compacted.
    pub fn compact(&self) -> Result<u64, InfrastructureError> {
        let database_path = &self.pool.database_path;
        let before = file_size(database_path)?;
        self.pool.execute_db_operation(|conn| {
            conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM; PRAGMA shrink_memory;")?;
            Ok(())
        })?;
        let after = file_size(database_path)?;
        Ok(before.saturating_sub(after))
    }

    /// # Errors
    /// Returns an error if category names cannot be retrieved.
    pub fn find_all_category_names(&self) -> Result<Vec<String>, InfrastructureError> {
        self.pool.execute_db_operation(|conn| {
            let mut stmt = conn.prepare("SELECT name FROM category ORDER BY name")?;
            Ok(stmt
                .query_map([], |r| r.get(0))?
                .collect::<Result<Vec<String>, _>>()?)
        })
    }

    /// # Errors
    /// Returns an error if drive names cannot be retrieved.
    pub fn find_all_drive_names(&self) -> Result<Vec<String>, InfrastructureError> {
        self.pool.execute_db_operation(|conn| {
            let mut stmt = conn.prepare("SELECT name FROM drive ORDER BY name")?;
            Ok(stmt
                .query_map([], |r| r.get(0))?
                .collect::<Result<Vec<String>, _>>()?)
        })
    }

    /// # Errors
    /// Returns an error if the search count cannot be retrieved.
    pub fn count_search_results(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
    ) -> Result<u64, InfrastructureError> {
        self.pool.execute_db_operation(|conn| {
            let mut sql = String::from(
                "SELECT COUNT(*)
             FROM file f
             JOIN drive_category dc ON dc.id = f.drive_category_id
             JOIN drive d ON d.id = dc.drive_id
             JOIN category c ON c.id = dc.category_id
             WHERE 1=1",
            );

            let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

            if let Some(drive) = selected_drive {
                sql.push_str(" AND d.name = ?");
                params.push(Box::new(drive.to_owned()));
            }

            if let Some(category) = selected_category {
                sql.push_str(" AND c.name = ?");
                params.push(Box::new(category.to_owned()));
            }

            if let Some(query) = query {
                sql.push_str(" AND f.path LIKE ?");
                params.push(Box::new(Self::search_pattern(query)));
            }

            let count: i64 =
                conn.query_row(&sql, rusqlite::params_from_iter(params.iter()), |row| {
                    row.get(0)
                })?;

            Ok(count.max(0).cast_unsigned())
        })
    }

    /// # Errors
    /// Returns an error if the matching files cannot be retrieved.
    pub fn search_files_paginated(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
        page: u64,
        page_size: u64,
    ) -> Result<Vec<FileWithMetadata>, InfrastructureError> {
        self.pool.execute_db_operation(|conn| {
            let mut sql = String::from(
                "SELECT c.name, d.name, d.available_space, dc.insertion_time, f.path, f.weight
             FROM file f
             JOIN drive_category dc ON dc.id = f.drive_category_id
             JOIN drive d ON d.id = dc.drive_id
             JOIN category c ON c.id = dc.category_id
             WHERE 1=1",
            );

            let mut params: Vec<Value> = Vec::new();

            if let Some(drive) = selected_drive {
                sql.push_str(" AND d.name = ?");
                params.push(Value::Text(drive.to_owned()));
            }

            if let Some(category) = selected_category {
                sql.push_str(" AND c.name = ?");
                params.push(Value::Text(category.to_owned()));
            }

            if let Some(query) = query {
                sql.push_str(" AND f.path LIKE ?");
                params.push(Value::Text(Self::search_pattern(query)));
            }

            sql.push_str(" LIMIT ? OFFSET ?");
            params.push(Value::Integer(to_i64(page_size)));
            params.push(Value::Integer(to_i64(page.saturating_mul(page_size))));

            let mut stmt = conn.prepare(&sql)?;
            let rows = stmt.query_map(rusqlite::params_from_iter(params.iter()), map_file)?;

            rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
        })
    }

    /// # Errors
    /// Returns an error if scan entries cannot be retrieved.
    pub fn find_all_scans(&self) -> Result<Vec<ScanEntry>, InfrastructureError> {
        self.pool.execute_db_operation(|conn| {
            let mut stmt = conn.prepare(
                "SELECT dc.id, c.name, d.name, dc.insertion_time
             FROM drive_category dc
             JOIN category c ON c.id = dc.category_id
             JOIN drive d ON d.id = dc.drive_id
             ORDER BY dc.insertion_time DESC, c.name, d.name",
            )?;

            stmt.query_map([], |row| {
                let timestamp: String = row.get(3)?;

                let scanned_at = PlainDateTime::parse(
                    &timestamp,
                    &format_description!(
                        "[year]-[month]-[day] [hour]:[minute]:[second].[subsecond]"
                    ),
                )
                .or_else(|_| {
                    PlainDateTime::parse(
                        &timestamp,
                        &format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"),
                    )
                })
                .map_err(|_| {
                    rusqlite::Error::FromSqlConversionFailure(
                        3,
                        rusqlite::types::Type::Text,
                        Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "invalid insertion timestamp",
                        )),
                    )
                })?;

                Ok(ScanEntry {
                    id: row.get(0)?,
                    category_name: row.get(1)?,
                    drive_name: row.get(2)?,
                    scanned_at,
                })
            })?
            .collect::<Result<Vec<_>, _>>()
            .map_err(Into::into)
        })
    }

    /// # Errors
    /// Returns an error if the scan cannot be deleted.
    pub fn delete_scan(&self, id: i64) -> Result<(), InfrastructureError> {
        self.pool.execute_in_transaction(|tx| {
            let category_id: Option<i64> = tx
                .query_row(
                    "SELECT category_id FROM drive_category WHERE id = ?1",
                    [id],
                    |row| row.get(0),
                )
                .optional()?;

            tx.execute("DELETE FROM drive_category WHERE id = ?1", [id])?;

            if let Some(category_id) = category_id {
                tx.execute(
                    "DELETE FROM category
                 WHERE id = ?1
                 AND NOT EXISTS (
                     SELECT 1 FROM drive_category
                     WHERE category_id = ?1
                 )",
                    [category_id],
                )?;
            }

            tx.execute(
                "DELETE FROM drive
             WHERE NOT EXISTS (
                 SELECT 1 FROM drive_category
                 WHERE drive_id = drive.id
             )",
                [],
            )?;

            Ok(())
        })
    }

    #[must_use]
    pub fn translations(&self) -> (Language, HashMap<String, String>) {
        let language = self.get_language().unwrap_or_default();
        let translations = load_translations(&language).unwrap_or_default();
        (language, translations)
    }

    /// # Errors
    /// Returns an error if the language cannot be retrieved.
    pub fn get_language(&self) -> Result<Language, InfrastructureError> {
        self.pool.execute_db_operation(|conn| {
            let value: Option<String> = conn
                .query_row("SELECT value FROM settings WHERE key='language'", [], |r| {
                    r.get(0)
                })
                .optional()?;
            Ok(value.map_or(Language::English, |s| Language::new(&s)))
        })
    }

    /// # Errors
    /// Returns an error if the language cannot be saved.
    pub fn set_language(&self, language: &Language) -> Result<(), InfrastructureError> {
        self.pool.execute_db_operation(|conn| { conn.execute("INSERT INTO settings(key,value) VALUES ('language',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [language.code()])?; Ok(()) })
    }
}

fn map_file(row: &Row<'_>) -> rusqlite::Result<FileWithMetadata> {
    let timestamp: String = row.get(3)?;
    let insertion_time = PlainDateTime::parse(
        &timestamp,
        &format_description!("[year]-[month]-[day] [hour]:[minute]:[second].[subsecond]"),
    )
    .or_else(|_| {
        PlainDateTime::parse(
            &timestamp,
            &format_description!("[year]-[month]-[day] [hour]:[minute]:[second]"),
        )
    })
    .map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "invalid insertion timestamp",
            )),
        )
    })?;
    Ok(FileWithMetadata {
        category_name: row.get(0)?,
        drive_name: row.get(1)?,
        drive_available_space: row.get::<_, i64>(2)?.max(0).cast_unsigned(),
        drive_insertion_time: insertion_time,
        path: row.get(4)?,
        size_bytes: row.get::<_, i64>(5)?.max(0).cast_unsigned(),
    })
}
fn to_i64(value: u64) -> i64 {
    value.min(i64::MAX.cast_unsigned()).cast_signed()
}

fn file_size(database_path: &Path) -> Result<u64, InfrastructureError> {
    Ok(std::fs::metadata(database_path)?.len())
}

impl ListerStore for ListerRepository {
    type Error = InfrastructureError;
    fn save(
        &self,
        category: &str,
        drive: &str,
        available_space: u64,
        files: &[FileEntry],
    ) -> Result<usize, Self::Error> {
        Self::save(self, category, drive, available_space, files)
    }
    fn delete(&self, drive: &str, category: Option<&str>) -> Result<(), Self::Error> {
        Self::delete(self, drive, category)
    }
    fn find_all_category_names_for_drive(&self, drive: &str) -> Result<Vec<String>, Self::Error> {
        Self::find_all_category_names_for_drive(self, drive)
    }
    fn compact(&self) -> Result<u64, Self::Error> {
        Self::compact(self)
    }
    fn find_all_category_names(&self) -> Result<Vec<String>, Self::Error> {
        Self::find_all_category_names(self)
    }
    fn find_all_drive_names(&self) -> Result<Vec<String>, Self::Error> {
        Self::find_all_drive_names(self)
    }
    fn count_search_results(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
    ) -> Result<u64, Self::Error> {
        Self::count_search_results(self, selected_drive, selected_category, query)
    }

    fn search_files_paginated(
        &self,
        selected_drive: Option<&str>,
        selected_category: Option<&str>,
        query: Option<&str>,
        page: u64,
        page_size: u64,
    ) -> Result<Vec<FileWithMetadata>, Self::Error> {
        Self::search_files_paginated(
            self,
            selected_drive,
            selected_category,
            query,
            page,
            page_size,
        )
    }
    fn translations(&self) -> (Language, HashMap<String, String>) {
        Self::translations(self)
    }
    fn get_language(&self) -> Result<Language, Self::Error> {
        Self::get_language(self)
    }
    fn set_language(&self, language: &Language) -> Result<(), Self::Error> {
        Self::set_language(self, language)
    }
    fn find_all_scans(&self) -> Result<Vec<ScanEntry>, Self::Error> {
        Self::find_all_scans(self)
    }

    fn delete_scan(&self, id: i64) -> Result<(), Self::Error> {
        Self::delete_scan(self, id)
    }
}

fn local_now() -> PlainDateTime {
    let now = OffsetDateTime::now_local().unwrap_or_else(|_| OffsetDateTime::now_utc());
    PlainDateTime::new(now.date(), now.time())
}
