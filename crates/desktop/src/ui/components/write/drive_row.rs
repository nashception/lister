use crate::tr;
use crate::ui::messages::write_message::WriteMessage;
use crate::ui::theme;
use iced::widget::scrollable::{Direction, Scrollbar};
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};
use infrastructure::filesystem::drives::{Drive, Folder, discover_folders};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

const QUEUED: u8 = 0;
const SCANNING: u8 = 1;
const SAVING: u8 = 2;
const COMPLETED: u8 = 3;
const STOPPED: u8 = 4;

#[derive(Default)]
pub struct Progress {
    pub files: AtomicUsize,
    status: AtomicU8,
}

impl Progress {
    pub fn scanning(&self) {
        self.status.store(SCANNING, Ordering::Relaxed);
    }

    pub fn saving(&self) {
        self.status.store(SAVING, Ordering::Relaxed);
    }

    pub fn completed(&self) {
        self.status.store(COMPLETED, Ordering::Relaxed);
    }

    pub fn stopped(&self) {
        self.status.store(STOPPED, Ordering::Relaxed);
    }
}

pub struct DriveRow {
    pub drive: Drive,
    pub folders: Vec<(Folder, bool)>,
    pub progress: Option<Arc<Progress>>,
}

impl DriveRow {
    pub fn new(drive: Drive) -> Self {
        let folders = discover_folders(&drive.mount_point)
            .into_iter()
            .map(|folder| (folder, false))
            .collect();
        Self {
            drive,
            folders,
            progress: None,
        }
    }

    pub fn has_selected_folder(&self) -> bool {
        self.folders.iter().any(|(_, selected)| *selected)
    }

    pub fn view(
        &self,
        index: usize,
        scanning: bool,
        translations: &HashMap<String, String>,
    ) -> Element<'_, WriteMessage> {
        let folders = row(self.folders.iter().enumerate().map(|(f, (folder, on))| {
            button(text(&folder.name).size(14))
                .on_press_maybe((!scanning).then_some(WriteMessage::FolderToggled(index, f)))
                .padding([6, 12])
                .style(theme::toggle_button(*on))
                .into()
        }))
        .spacing(8);

        let label = column![
            text(&self.drive.name).size(16),
            text(
                self.progress
                    .as_ref()
                    .filter(|progress| progress.status.load(Ordering::Relaxed) != QUEUED)
                    .map_or_else(String::new, |progress| {
                        tr!(
                            translations,
                            "files_processed",
                            "count" => &progress.files.load(Ordering::Relaxed).to_string()
                        )
                    })
            )
            .size(12)
            .style(theme::muted)
        ]
        .spacing(4)
        .width(220);
        let status = column![if let Some(progress) = &self.progress
            && progress.status.load(Ordering::Relaxed) != QUEUED
        {
            let state = match progress.status.load(Ordering::Relaxed) {
                SCANNING => Some(("status_scanning", text::warning as fn(&_) -> _)),
                SAVING => Some(("status_saving", text::warning as fn(&_) -> _)),
                COMPLETED => Some(("status_completed", text::success as fn(&_) -> _)),
                STOPPED => Some(("status_stopped", text::danger as fn(&_) -> _)),
                _ => None,
            };

            if let Some((key, style)) = state {
                text(tr!(translations, key)).size(12).style(style)
            } else {
                text("")
            }
        } else {
            text("")
        }]
        .width(90)
        .align_x(Alignment::End);

        let title = row![
            label,
            scrollable(folders)
                .direction(Direction::Horizontal(
                    Scrollbar::new().width(4).scroller_width(4).spacing(4)
                ))
                .style(theme::scroll_bar)
                .width(Length::Fill),
            status,
        ]
        .spacing(16)
        .align_y(Alignment::Center);

        container(title)
            .padding(12)
            .width(Length::Fill)
            .style(theme::table_row(index))
            .into()
    }
}
