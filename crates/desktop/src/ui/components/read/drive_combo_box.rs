use crate::tr;
use crate::ui::components::read::filter_option::FilterOption;
use crate::ui::messages::drive_combo_box::DriveComboBoxMessage;
use crate::ui::theme;
use crate::utils::dialogs::popup_error;
use application::ListerService;
use iced::widget::pick_list;
use iced::{Element, Task};
use infrastructure::database::repository::ListerRepository;
use std::collections::HashMap;
use std::sync::Arc;

pub struct DriveComboBox {
    repository: Arc<ListerService<ListerRepository>>,
    pub drives: Vec<String>,
    pub selected_drive: FilterOption,
}

impl DriveComboBox {
    pub fn new(
        translations: &HashMap<String, String>,
        repository: Arc<ListerService<ListerRepository>>,
    ) -> (Self, Task<DriveComboBoxMessage>) {
        let drive_combo_box = Self {
            repository,
            drives: vec![],
            selected_drive: FilterOption::All(tr!(translations, "all_drives")),
        };

        let task = drive_combo_box.find_drives();
        (drive_combo_box, task)
    }

    pub fn selected_drive(&self) -> Option<&str> {
        match &self.selected_drive {
            FilterOption::All(_) => None,
            FilterOption::Value(drive) => Some(drive),
        }
    }

    pub fn view(
        &self,
        translations: &HashMap<String, String>,
    ) -> Element<'_, DriveComboBoxMessage> {
        let mut options = vec![FilterOption::All(tr!(translations, "all_drives"))];
        options.extend(self.drives.iter().cloned().map(FilterOption::Value));

        pick_list(
            options,
            Some(self.selected_drive.clone()),
            DriveComboBoxMessage::DriveSelected,
        )
        .placeholder(tr!(translations, "select_drive_placeholder"))
        .padding(10)
        .style(theme::picker)
        .menu_style(theme::menu)
        .into()
    }

    pub fn find_drives(&self) -> Task<DriveComboBoxMessage> {
        let repository = self.repository.clone();

        Task::perform(
            async move {
                repository.find_all_drive_names().unwrap_or_else(|err| {
                    popup_error(err);
                    vec![]
                })
            },
            DriveComboBoxMessage::DrivesFetched,
        )
    }

    pub fn update_translations(&mut self, translations: &HashMap<String, String>) {
        if matches!(self.selected_drive, FilterOption::All(_)) {
            self.selected_drive =
                FilterOption::All(tr!(translations, "all_drives"));
        }
    }
}
