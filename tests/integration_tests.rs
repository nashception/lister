use chrono::Local;
use lister::domain::model::file_entry::FileEntry;
use lister::domain::model::language::Language;
use lister::infrastructure::database::pool::SqliteRepositoryPool;
use lister::infrastructure::database::repository::ListerRepository;
use lister::infrastructure::i18n::json_translation_loader::load_translations;
use std::collections::HashSet;
use std::path::Path;
use std::time::Instant;
use tempfile::TempDir;

struct TestFixture {
    // Keep the temporary directory alive for the lifetime of the database.
    _temp_dir: TempDir,
    repository: ListerRepository,
}

impl TestFixture {
    fn new() -> Self {
        let temp_dir = TempDir::new().expect("Failed to create temporary directory");
        let db_path = temp_dir.path().join("test.db");
        let db_url = format!("sqlite://{}", db_path.display());
        let pool = SqliteRepositoryPool::new(&db_url).expect("Failed to initialize test database");

        Self {
            _temp_dir: temp_dir,
            repository: ListerRepository::new(pool),
        }
    }

    fn files() -> Vec<FileEntry> {
        vec![
            FileEntry {
                path: "documents/report.pdf".into(),
                size_bytes: 1024,
            },
            FileEntry {
                path: "images/photo.jpg".into(),
                size_bytes: 2048,
            },
            FileEntry {
                path: "code/main.rs".into(),
                size_bytes: 512,
            },
            FileEntry {
                path: "documents/invoice.pdf".into(),
                size_bytes: 768,
            },
        ]
    }

    fn paths(files: &[lister::domain::model::file_entry::FileWithMetadata]) -> HashSet<String> {
        files.iter().map(|file| file.path.clone()).collect()
    }
}

#[test]
fn test_complete_file_indexing_workflow() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();

    assert_eq!(
        fixture
            .repository
            .save("Work", "Laptop", 1024, &files)
            .unwrap(),
        files.len()
    );

    let actual = fixture
        .repository
        .search_files_paginated(None, None, 0, 10)
        .unwrap();
    assert_eq!(actual.len(), files.len());
    assert!(actual.iter().all(|file| {
        file.category_name == "Work"
            && file.drive_name == "Laptop"
            && file.drive_available_space == 1024
            && file.drive_insertion_time <= Local::now().naive_local()
    }));
    assert_eq!(
        TestFixture::paths(&actual),
        files.iter().map(|file| file.path.clone()).collect()
    );
}

#[test]
fn test_save_replaces_existing_index_for_same_category_and_drive() {
    let fixture = TestFixture::new();
    let initial_files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &initial_files)
        .unwrap();

    let replacement_files = vec![
        FileEntry {
            path: "new/report.pdf".into(),
            size_bytes: 4096,
        },
        FileEntry {
            path: "new/notes.txt".into(),
            size_bytes: 256,
        },
    ];

    assert_eq!(
        fixture
            .repository
            .save("Work", "Laptop", 2048, &replacement_files)
            .unwrap(),
        replacement_files.len()
    );

    let actual = fixture
        .repository
        .search_files_paginated(Some("Laptop"), None, 0, 10)
        .unwrap();
    assert_eq!(actual.len(), replacement_files.len());
    assert_eq!(
        TestFixture::paths(&actual),
        replacement_files
            .iter()
            .map(|file| file.path.clone())
            .collect()
    );
}

#[test]
fn test_saving_existing_drive_updates_available_space_across_categories() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();

    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();

    fixture
        .repository
        .save("Personal", "Laptop", 1024, &files)
        .unwrap();

    fixture
        .repository
        .save("Work", "Laptop", 2048, &files)
        .unwrap();

    let actual = fixture
        .repository
        .search_files_paginated(None, None, 0, 20)
        .unwrap();

    assert_eq!(actual.len(), files.len() * 2);

    assert!(
        actual.iter().all(|file| file.drive_available_space == 2048),
        "Available space should be refreshed for every category of the drive"
    );
}

#[test]
fn test_saving_empty_index_removes_previous_files() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();

    assert_eq!(
        fixture
            .repository
            .save("Work", "Laptop", 1024, &[])
            .unwrap(),
        0
    );

    let actual = fixture
        .repository
        .search_files_paginated(Some("Laptop"), None, 0, 10)
        .unwrap();
    assert!(actual.is_empty());
}

#[test]
fn test_replacement_is_scoped_to_category_and_drive() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Personal", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Work", "Desktop", 2048, &files)
        .unwrap();

    let replacement = vec![FileEntry {
        path: "work/new.txt".into(),
        size_bytes: 99,
    }];
    fixture
        .repository
        .save("Work", "Laptop", 1024, &replacement)
        .unwrap();

    let all = fixture
        .repository
        .search_files_paginated(None, None, 0, 30)
        .unwrap();
    assert_eq!(all.len(), 1 + files.len() + files.len());
    assert_eq!(
        all.iter()
            .filter(|file| file.drive_name == "Laptop" && file.category_name == "Work")
            .map(|file| file.path.as_str())
            .collect::<Vec<_>>(),
        vec!["work/new.txt"]
    );
    assert_eq!(
        all.iter()
            .filter(|file| file.drive_name == "Laptop" && file.category_name == "Personal")
            .count(),
        files.len()
    );
    assert_eq!(
        all.iter()
            .filter(|file| file.drive_name == "Desktop" && file.category_name == "Work")
            .count(),
        files.len()
    );
}

#[test]
fn test_file_search_functionality() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();

    let pdf_results = fixture
        .repository
        .search_files_paginated(None, Some(".pdf"), 0, 10)
        .unwrap();
    assert_eq!(pdf_results.len(), 2);
    assert!(pdf_results.iter().all(|file| file.path.contains(".pdf")));

    let directory_results = fixture
        .repository
        .search_files_paginated(None, Some("documents"), 0, 10)
        .unwrap();
    assert_eq!(directory_results.len(), 2);
    assert!(
        directory_results
            .iter()
            .all(|file| file.path.contains("documents"))
    );

    let filename_results = fixture
        .repository
        .search_files_paginated(None, Some("main"), 0, 10)
        .unwrap();
    assert_eq!(filename_results.len(), 1);
    assert_eq!(filename_results[0].path, "code/main.rs");

    let all_results = fixture
        .repository
        .search_files_paginated(None, Some(""), 0, 10)
        .unwrap();
    assert_eq!(all_results.len(), files.len());
}

#[test]
fn test_drive_filtering_and_combined_search() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Work", "Desktop", 2048, &files)
        .unwrap();
    fixture
        .repository
        .save("Work", "Server", 4096, &files)
        .unwrap();

    for drive in ["Laptop", "Desktop", "Server"] {
        let results = fixture
            .repository
            .search_files_paginated(Some(drive), None, 0, 20)
            .unwrap();
        assert_eq!(results.len(), files.len());
        assert!(results.iter().all(|file| file.drive_name == drive));
    }

    assert_eq!(
        fixture
            .repository
            .search_files_paginated(None, None, 0, 20)
            .unwrap()
            .len(),
        files.len() * 3
    );

    let laptop_pdfs = fixture
        .repository
        .search_files_paginated(Some("Laptop"), Some(".pdf"), 0, 10)
        .unwrap();
    assert_eq!(laptop_pdfs.len(), 2);
    assert!(laptop_pdfs.iter().all(|file| {
        file.drive_name == "Laptop"
            && Path::new(&file.path)
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("pdf"))
    }));

    assert!(
        fixture
            .repository
            .search_files_paginated(Some("MissingDrive"), None, 0, 10)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn test_search_result_count_matches_paginated_results() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Work", "Desktop", 2048, &files)
        .unwrap();

    let count = fixture
        .repository
        .count_search_results(None, Some(".pdf"))
        .unwrap();
    let results = fixture
        .repository
        .search_files_paginated(None, Some(".pdf"), 0, 100)
        .unwrap();

    assert_eq!(count, 4);
    assert_eq!(usize::try_from(count).unwrap(), results.len());
}

#[test]
fn test_pagination_behavior() {
    let fixture = TestFixture::new();
    let files: Vec<FileEntry> = (0..250)
        .map(|i| FileEntry {
            path: format!("file_{i:03}.txt"),
            size_bytes: i * 10,
        })
        .collect();
    fixture
        .repository
        .save("Test", "Drive", 2048, &files)
        .unwrap();

    let page_0 = fixture
        .repository
        .search_files_paginated(None, None, 0, 100)
        .unwrap();
    let page_1 = fixture
        .repository
        .search_files_paginated(None, None, 1, 100)
        .unwrap();
    let page_2 = fixture
        .repository
        .search_files_paginated(None, None, 2, 100)
        .unwrap();
    let page_3 = fixture
        .repository
        .search_files_paginated(None, None, 3, 100)
        .unwrap();

    assert_eq!(
        (page_0.len(), page_1.len(), page_2.len(), page_3.len()),
        (100, 100, 50, 0)
    );
    let page_0_paths = TestFixture::paths(&page_0);
    let page_1_paths = TestFixture::paths(&page_1);
    let page_2_paths = TestFixture::paths(&page_2);
    assert!(page_0_paths.is_disjoint(&page_1_paths));
    assert!(page_0_paths.is_disjoint(&page_2_paths));
    assert!(page_1_paths.is_disjoint(&page_2_paths));
    assert_eq!(
        fixture.repository.count_search_results(None, None).unwrap(),
        250
    );
}

#[test]
fn test_language_management_workflow() {
    let fixture = TestFixture::new();
    assert_eq!(
        fixture.repository.get_language().unwrap(),
        Language::English
    );

    fixture.repository.set_language(&Language::French).unwrap();
    let current = fixture.repository.get_language().unwrap();
    assert_eq!(current, Language::French);
    assert!(!load_translations(&current).unwrap().is_empty());
    assert_eq!(current.toggle(), Language::English);
}

#[test]
fn test_multiple_categories_and_drives() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Personal", "Desktop", 512, &files)
        .unwrap();
    fixture
        .repository
        .save("Work", "Server", 8192, &files)
        .unwrap();

    let all = fixture
        .repository
        .search_files_paginated(None, None, 0, 20)
        .unwrap();
    assert_eq!(all.len(), 12);

    let categories: HashSet<_> = all.iter().map(|file| file.category_name.as_str()).collect();
    assert!(categories.contains("Work"));
    assert!(categories.contains("Personal"));

    let drives: HashSet<_> = all.iter().map(|file| file.drive_name.as_str()).collect();
    assert!(drives.contains("Laptop"));
    assert!(drives.contains("Desktop"));
    assert!(drives.contains("Server"));
}

#[test]
fn test_empty_database_and_empty_search_edge_cases() {
    let fixture = TestFixture::new();

    assert!(
        fixture
            .repository
            .search_files_paginated(None, Some(""), 0, 10)
            .unwrap()
            .is_empty()
    );
    assert!(
        fixture
            .repository
            .search_files_paginated(None, Some("missing"), 0, 10)
            .unwrap()
            .is_empty()
    );
    assert!(
        fixture
            .repository
            .search_files_paginated(None, None, 5, 10)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        fixture.repository.count_search_results(None, None).unwrap(),
        0
    );
    assert_eq!(
        fixture.repository.save("Empty", "Drive", 0, &[]).unwrap(),
        0
    );
    assert!(
        fixture
            .repository
            .search_files_paginated(Some(""), None, 0, 10)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn test_delete_entire_drive() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();

    fixture.repository.delete("Laptop", None).unwrap();
    assert!(
        fixture
            .repository
            .search_files_paginated(Some("Laptop"), None, 0, 10)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        fixture
            .repository
            .count_search_results(Some("Laptop"), None)
            .unwrap(),
        0
    );
}

#[test]
fn test_delete_specific_category() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Personal", "Laptop", 1024, &files)
        .unwrap();

    fixture.repository.delete("Laptop", Some("Work")).unwrap();
    let remaining = fixture
        .repository
        .search_files_paginated(Some("Laptop"), None, 0, 10)
        .unwrap();
    assert_eq!(remaining.len(), files.len());
    assert!(
        remaining
            .iter()
            .all(|file| file.category_name == "Personal")
    );

    let categories = fixture
        .repository
        .find_all_category_names_for_drive("Laptop")
        .unwrap();
    assert_eq!(categories, vec!["Personal"]);
}

#[test]
fn test_delete_removes_only_stale_categories() {
    let fixture = TestFixture::new();
    let files = TestFixture::files();
    fixture
        .repository
        .save("Work", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Personal", "Laptop", 1024, &files)
        .unwrap();
    fixture
        .repository
        .save("Work", "Desktop", 2048, &files)
        .unwrap();

    fixture.repository.delete("Laptop", None).unwrap();
    assert!(
        fixture
            .repository
            .search_files_paginated(Some("Laptop"), None, 0, 10)
            .unwrap()
            .is_empty()
    );

    let desktop_categories = fixture
        .repository
        .find_all_category_names_for_drive("Desktop")
        .unwrap();
    assert_eq!(desktop_categories, vec!["Work"]);

    let laptop_categories = fixture
        .repository
        .find_all_category_names_for_drive("Laptop")
        .unwrap();
    assert_eq!(laptop_categories, [] as [String; 0]);
}

#[test]
fn test_delete_nonexistent_drive_or_category_is_successful() {
    let fixture = TestFixture::new();
    assert!(fixture.repository.delete("MissingDrive", None).is_ok());
    assert!(
        fixture
            .repository
            .delete("Laptop", Some("MissingCategory"))
            .is_ok()
    );
}

#[test]
fn test_search_performance_with_large_dataset() {
    let fixture = TestFixture::new();
    let files: Vec<FileEntry> = (0..10_000)
        .map(|i| FileEntry {
            path: format!(
                "category_{}/subcategory_{}/file_{i:05}.txt",
                i % 10,
                i % 100
            ),
            size_bytes: i,
        })
        .collect();
    fixture
        .repository
        .save("Large", "Dataset", 16_384, &files)
        .expect("Large dataset indexing failed");

    let start = Instant::now();
    let search_results = fixture
        .repository
        .search_files_paginated(None, Some("category_5"), 0, 100)
        .unwrap();
    let search_elapsed = start.elapsed();
    assert!(!search_results.is_empty());
    assert!(
        search_elapsed.as_secs() < 5,
        "Search took {search_elapsed:?}"
    );

    let start = Instant::now();
    let page = fixture
        .repository
        .search_files_paginated(None, None, 50, 100)
        .unwrap();
    let page_elapsed = start.elapsed();
    assert_eq!(page.len(), 100);
    assert!(
        page_elapsed.as_secs() < 5,
        "Pagination took {page_elapsed:?}"
    );
}
