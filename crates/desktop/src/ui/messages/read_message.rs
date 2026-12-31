use crate::ui::messages::drive_combo_box::DriveComboBoxMessage;
use domain::model::file_entry::FileWithMetadata;
use domain::model::pagination::PaginatedResult;
use crate::ui::messages::category_combo_box::CategoryComboBoxMessage;

#[derive(Clone, Debug)]
pub enum ReadMessage {
    ArrowDownPressed { shift: bool },
    ArrowLeftPressed { shift: bool },
    ArrowNavigationReleased,
    ArrowRightPressed { shift: bool },
    ArrowUpPressed { shift: bool },
    CategoryComboBox(CategoryComboBoxMessage),
    ContentChanged(String),
    DriveComboBox(DriveComboBoxMessage),
    EndPressed,
    FilesLoaded(PaginatedResult),
    FirstPage,
    HomePressed,
    LastPage,
    NextPage,
    PageDownPressed,
    PageInputChanged(String),
    PageInputSubmit,
    PageLoaded(Vec<FileWithMetadata>),
    PageUpPressed,
    PrevPage,
    SearchClear,
    SearchSubmit,
}
