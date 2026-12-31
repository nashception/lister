use time::PlainDateTime;

#[derive(Clone, Debug)]
pub struct ScanEntry {
    pub id: i64,
    pub category_name: String,
    pub drive_name: String,
    pub scanned_at: PlainDateTime,
}
