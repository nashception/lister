use crate::domain::model::directory::DirectoryData;
use crate::domain::model::file_entry::FileEntry;

#[derive(Clone, Debug)]
pub enum WriteMessage {
    CategoryChanged(String),
    DirectoryPressed { dialog_title: String },
    DirectoryChanged(Option<DirectoryData>),
    DiskChanged(String),
    InsertInDatabaseFinished(Result<usize, String>),
    ResetForm,
    ScanDirectoryFinished(Result<Vec<FileEntry>, String>),
    WriteSubmit,
}
