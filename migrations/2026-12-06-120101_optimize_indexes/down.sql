DROP INDEX idx_file_entries_path;
DROP INDEX idx_file_entries_drive_path;

CREATE INDEX idx_file_entries_drive_id
    ON file_entries (drive_id);

DROP INDEX idx_file_categories_name;
DROP INDEX idx_drive_entries_name_category;