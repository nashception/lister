-- Optimize drive lookups by name and category.
CREATE INDEX idx_drive_entries_name_category
    ON drive_entries (name, category_id);

-- Optimize category lookups by name.
CREATE INDEX idx_file_categories_name
    ON file_categories (name);

-- Replace the drive_id index with a composite index.
DROP INDEX idx_file_entries_drive_id;

CREATE INDEX idx_file_entries_drive_path
    ON file_entries (drive_id, path);

ANALYZE;