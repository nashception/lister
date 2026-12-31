pub const UP: &str = r"
    -- New schema
    CREATE TABLE category (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE
    );

    CREATE TABLE drive (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE,
        available_space INTEGER NOT NULL DEFAULT 0
    );

    CREATE TABLE drive_category (
        id INTEGER PRIMARY KEY,
        drive_id INTEGER NOT NULL REFERENCES drive(id) ON DELETE CASCADE,
        category_id INTEGER NOT NULL REFERENCES category(id) ON DELETE CASCADE,
        insertion_time TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
        UNIQUE(drive_id, category_id)
    );

    CREATE TABLE file (
        id INTEGER PRIMARY KEY,
        drive_category_id INTEGER NOT NULL REFERENCES drive_category(id) ON DELETE CASCADE,
        path TEXT NOT NULL COLLATE NOCASE,
        weight INTEGER NOT NULL,
        UNIQUE(drive_category_id, path)
    );

    CREATE TABLE IF NOT EXISTS settings (
        key TEXT PRIMARY KEY,
        value TEXT
    );

    -- Legacy tables: placeholders for fresh installations
    CREATE TABLE IF NOT EXISTS file_categories (
        id BLOB PRIMARY KEY NOT NULL,
        name TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS drive_entries (
        id BLOB PRIMARY KEY NOT NULL,
        category_id BLOB NOT NULL REFERENCES file_categories(id),
        name TEXT NOT NULL,
        available_space BIGINT NOT NULL DEFAULT 0,
        insertion_time TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
    );

    CREATE TABLE IF NOT EXISTS file_entries (
        id BLOB PRIMARY KEY NOT NULL,
        drive_id BLOB NOT NULL REFERENCES drive_entries(id) ON DELETE CASCADE,
        path TEXT NOT NULL COLLATE NOCASE,
        weight BIGINT NOT NULL
    );

    -- Transfer legacy data
    INSERT INTO category (name)
    SELECT DISTINCT name FROM file_categories;

    INSERT INTO drive (name, available_space)
    SELECT name, MAX(available_space)
    FROM drive_entries
    GROUP BY name;

    INSERT INTO drive_category (drive_id, category_id, insertion_time)
    SELECT d.id, c.id, MAX(de.insertion_time)
    FROM drive_entries de
    JOIN file_categories fc ON fc.id = de.category_id
    JOIN drive d ON d.name = de.name
    JOIN category c ON c.name = fc.name
    GROUP BY d.id, c.id;

    INSERT INTO file (drive_category_id, path, weight)
    SELECT dc.id, fe.path, fe.weight
    FROM file_entries fe
    JOIN drive_entries de ON de.id = fe.drive_id
    JOIN file_categories fc ON fc.id = de.category_id
    JOIN drive d ON d.name = de.name
    JOIN category c ON c.name = fc.name
    JOIN drive_category dc
        ON dc.drive_id = d.id
        AND dc.category_id = c.id;

    -- Remove legacy schema
    DROP TABLE file_entries;
    DROP TABLE drive_entries;
    DROP TABLE file_categories;
    DROP TABLE IF EXISTS __diesel_schema_migrations;
";