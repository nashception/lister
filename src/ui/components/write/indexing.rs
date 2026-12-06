#[derive(Eq, PartialEq)]
pub enum IndexingState {
    Ready,
    Scanning,
    UpdatingDatabase,
    Completed { files_indexed: usize },
}

impl IndexingState {
    pub const fn is_indexing(&self) -> bool {
        matches!(self, Self::Scanning | Self::UpdatingDatabase)
    }
}
