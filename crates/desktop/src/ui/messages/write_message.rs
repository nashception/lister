#[derive(Clone, Debug)]
pub enum WriteMessage {
    FolderToggled(usize, usize),
    Scan,
    DriveScanned(Result<(), String>),
    ScanFinished,
    Tick,
}