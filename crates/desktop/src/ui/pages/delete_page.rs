use crate::tr;
use crate::ui::messages::delete_message::DeleteMessage;
use crate::ui::theme;
use crate::ui::utils::format_date_time::format_date_time;
use crate::utils::dialogs::popup_error;
use application::ListerService;
use application::models::scan_entry::ScanEntry;
use domain::model::language::Language;
use iced::widget::{button, column, container, mouse_area, row, scrollable, text};
use iced::{Alignment, Element, Length, Task};
use infrastructure::database::repository::ListerRepository;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub struct DeletePage {
    repository: Arc<ListerService<ListerRepository>>,
    scans: Vec<ScanEntry>,
    selected_scans: HashSet<i64>,
}

impl DeletePage {
    pub fn new(repository: Arc<ListerService<ListerRepository>>) -> (Self, Task<DeleteMessage>) {
        let page = Self {
            repository,
            scans: vec![],
            selected_scans: HashSet::new(),
        };

        let task = page.find_scans();

        (page, task)
    }

    pub fn title(translations: &HashMap<String, String>) -> String {
        tr!(translations, "delete_page_title")
    }

    pub fn view(
        &self,
        translations: &HashMap<String, String>,
        language: &Language,
    ) -> Element<'_, DeleteMessage> {
        let mut scan_list = column![].spacing(10);

        if self.scans.is_empty() {
            scan_list = scan_list.push(text("No scans available."));
        } else {
            scan_list = scan_list.push(
                row![
                    text(tr!(translations, "category")).width(Length::FillPortion(2)),
                    text(tr!(translations, "drive")).width(Length::FillPortion(2)),
                    text(tr!(translations, "scanned")).width(Length::FillPortion(2)),
                ]
                .spacing(20)
                .align_y(Alignment::Center),
            );

            for scan in &self.scans {
                let scan_id = scan.id;
                let is_selected = self.selected_scans.contains(&scan_id);

                let scan_row = row![
                    text(&scan.category_name).width(Length::FillPortion(2)),
                    text(&scan.drive_name).width(Length::FillPortion(2)),
                    text(format_date_time(scan.scanned_at, language))
                        .width(Length::FillPortion(2)),
                ]
                .spacing(20)
                .align_y(Alignment::Center);

                let scan_row = container(scan_row)
                    .padding([10, 12])
                    .width(Length::Fill)
                    .style(move |theme| {
                        if is_selected {
                            theme::selected_row(theme)
                        } else {
                            container::Style::default()
                        }
                    });

                scan_list = scan_list.push(
                    mouse_area(scan_row).on_press(DeleteMessage::ToggleScan(scan_id, !is_selected)),
                );
            }
        }

        let selected_count = self.selected_scans.len();

        let delete_button = button(text(tr!(translations, "start_deleting")))
            .on_press_maybe((selected_count > 0).then_some(DeleteMessage::DeleteSelected))
            .padding([12, 24])
            .style(theme::danger_button);

        let action_section = row![
            text(format!(
                "{} {}",
                selected_count,
                tr!(translations, "scans_selected")
            ))
            .width(Length::Fill),
            delete_button,
        ]
        .align_y(Alignment::Center);

        let scan_list = scrollable(scan_list)
            .style(theme::scroll_bar)
            .height(Length::Fill);

        container(column![scan_list, action_section].spacing(20))
            .max_width(900)
            .height(Length::Fill)
            .into()
    }

    pub fn update(&mut self, message: DeleteMessage) -> Task<DeleteMessage> {
        match message {
            DeleteMessage::ScansFetched(result) => {
                match result {
                    Ok(scans) => {
                        self.scans = scans;

                        let existing_ids: HashSet<i64> =
                            self.scans.iter().map(|scan| scan.id).collect();

                        self.selected_scans.retain(|id| existing_ids.contains(id));
                    }
                    Err(error) => popup_error(&error),
                }

                Task::none()
            }

            DeleteMessage::ToggleScan(id, checked) => {
                if checked {
                    self.selected_scans.insert(id);
                } else {
                    self.selected_scans.remove(&id);
                }

                Task::none()
            }

            DeleteMessage::DeleteSelected => self.delete_selected(),

            DeleteMessage::EndDelete(result) => {
                self.selected_scans.clear();

                if let Err(error) = result {
                    popup_error(&error);
                }

                self.find_scans()
            }
        }
    }

    fn find_scans(&self) -> Task<DeleteMessage> {
        let repository = self.repository.clone();

        Task::perform(
            async move {
                repository
                    .find_all_scans()
                    .map_err(|error| error.to_string())
            },
            DeleteMessage::ScansFetched,
        )
    }

    fn delete_selected(&self) -> Task<DeleteMessage> {
        if self.selected_scans.is_empty() {
            return Task::none();
        }

        let repository = self.repository.clone();
        let ids: Vec<i64> = self.selected_scans.iter().copied().collect();

        Task::perform(
            async move {
                for id in ids {
                    repository
                        .delete_scan(id)
                        .map_err(|error| error.to_string())?;
                }

                Ok(())
            },
            DeleteMessage::EndDelete,
        )
    }
}
