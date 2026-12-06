use crate::domain::model::file_entry::FileWithMetadata;
use crate::domain::model::language::Language;
use crate::tr;
use crate::ui::messages::read_message::ReadMessage;
use crate::ui::theme;
use crate::ui::utils::format_date_time::format_date_time;
use humansize::{DECIMAL, format_size};
use iced::widget::Id;
use iced::widget::scrollable::{AbsoluteOffset, RelativeOffset};
use iced::widget::{Scrollable, column, container, operation, row, text};
use iced::{Alignment, Element, Length, Task};
use std::collections::HashMap;

pub struct FileList {
    pub files: Vec<FileWithMetadata>,
    pub scroll_bar_id: Id,
}

impl FileList {
    pub fn new() -> Self {
        Self {
            files: Vec::new(),
            scroll_bar_id: Id::unique(),
        }
    }

    pub fn set_files(&mut self, files: Vec<FileWithMetadata>) {
        self.files = files;
    }

    pub fn clear(&mut self) {
        self.files.clear();
    }

    pub fn view<'a>(
        &'a self,
        translations: &HashMap<String, String>,
        language: &Language,
    ) -> Element<'a, ReadMessage> {
        let cell = |content: String, portion: u16, muted: bool| {
            let t = text(content).width(Length::FillPortion(portion)).size(14);
            if muted { t.style(theme::muted) } else { t }
        };

        let header = container(
            row![
                cell(tr!(translations, "col_category"), 1, true),
                cell(tr!(translations, "col_drive"), 2, true),
                cell(tr!(translations, "col_free_space"), 1, true),
                cell(tr!(translations, "col_indexed"), 2, true),
                cell(tr!(translations, "col_directory"), 3, true),
                cell(tr!(translations, "col_file"), 4, true),
                cell(tr!(translations, "col_size"), 1, true),
            ]
            .spacing(12),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::table_header);

        if self.files.is_empty() {
            return column![
                header,
                container(
                    text(tr!(translations, "no_files"))
                        .size(15)
                        .style(theme::muted)
                )
                .center(Length::Fill)
                .style(theme::table_body),
            ]
            .height(Length::Fill)
            .into();
        }

        let file_rows: Vec<Element<'a, ReadMessage>> = self
            .files
            .iter()
            .enumerate()
            .map(|(index, file)| {
                container(
                    row![
                        cell(file.category_name.clone(), 1, true),
                        cell(file.drive_name.clone(), 2, false),
                        cell(format_size(file.drive_available_space, DECIMAL), 1, true),
                        cell(
                            format_date_time(file.drive_insertion_time, language),
                            2,
                            true
                        ),
                        cell(file.parent_directory(), 3, true),
                        cell(file.filename(), 4, false),
                        cell(format_size(file.size_bytes, DECIMAL), 1, false),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .padding([6, 12])
                .width(Length::Fill)
                .style(theme::table_row(index))
                .into()
            })
            .collect();

        column![
            header,
            container(
                Scrollable::new(column(file_rows))
                    .id(self.scroll_bar_id.clone())
                    .height(Length::Fill)
                    .style(theme::scroll_bar)
            )
            .height(Length::Fill)
            .style(theme::table_body),
        ]
        .height(Length::Fill)
        .into()
    }

    pub fn snap_to_top(&self) -> Task<ReadMessage> {
        operation::snap_to(self.scroll_bar_id.clone(), RelativeOffset::START)
    }

    pub fn snap_to_bottom(&self) -> Task<ReadMessage> {
        operation::snap_to(self.scroll_bar_id.clone(), RelativeOffset::END)
    }

    pub fn scroll(&self, dy: f32, shift: bool) -> Task<ReadMessage> {
        let offset = if shift { dy * 33. } else { dy };
        operation::scroll_by(
            self.scroll_bar_id.clone(),
            AbsoluteOffset { x: 0.0, y: offset },
        )
    }
}
