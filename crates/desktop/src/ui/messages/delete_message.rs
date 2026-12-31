use application::models::scan_entry::ScanEntry;

#[derive(Clone, Debug)]
pub enum DeleteMessage {
    ScansFetched(Result<Vec<ScanEntry>, String>),
    ToggleScan(i64, bool),
    DeleteSelected,
    EndDelete(Result<(), String>),
}