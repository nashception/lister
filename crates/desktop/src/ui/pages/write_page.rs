use crate::tr;
use crate::ui::components::write::drive_row::{DriveRow, Progress};
use crate::ui::messages::write_message::WriteMessage;
use crate::ui::theme;
use crate::utils::dialogs::popup_error;
use application::ListerService;
use application::directory_scanner::scan_directories_counted;
use iced::futures::channel::oneshot;
use iced::widget::{Space, button, column, row, scrollable, text};
use iced::{Alignment, Element, Length, Subscription, Task, time};
use iced_aw::Spinner;
use infrastructure::database::repository::ListerRepository;
use infrastructure::filesystem::drives::{Drive, Folder, discover_drives};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

pub struct WritePage {
    repository: Arc<ListerService<ListerRepository>>,
    drives: Vec<DriveRow>,
    scanning: bool,
    error: Option<String>,
}

impl WritePage {
    pub fn new(repository: Arc<ListerService<ListerRepository>>) -> (Self, Task<WriteMessage>) {
        let drives = discover_drives()
            .unwrap_or_else(|error| {
                popup_error(error);
                Vec::new()
            })
            .into_iter()
            .map(DriveRow::new)
            .collect();
        let page = Self {
            repository,
            drives,
            scanning: false,
            error: None,
        };
        (page, Task::none())
    }

    pub fn title(translations: &HashMap<String, String>) -> String {
        tr!(translations, "write_page_title")
    }

    pub fn view(&'_ self, translations: &HashMap<String, String>) -> Element<'_, WriteMessage> {
        let list =
            scrollable(column(self.drives.iter().enumerate().map(
                |(index, drive)| drive.view(index, self.scanning, translations),
            )))
            .style(theme::scroll_bar)
            .height(Length::Fill);

        column![list, self.footer(translations)].spacing(20).into()
    }

    pub fn update(&mut self, message: WriteMessage) -> Task<WriteMessage> {
        match message {
            WriteMessage::FolderToggled(d, f) => {
                if let Some((_, on)) = self.drives.get_mut(d).and_then(|d| d.folders.get_mut(f)) {
                    *on = !*on;
                }
            }
            WriteMessage::Scan => return self.scan(),
            WriteMessage::DriveScanned(result) => {
                if let Err(error) = result {
                    self.error.get_or_insert(error);
                }
            }
            WriteMessage::ScanFinished => self.scanning = false,
            WriteMessage::Tick => {}
        }
        Task::none()
    }

    /// Redraws the file counts while a scan runs.
    pub fn subscription(&self) -> Subscription<WriteMessage> {
        if self.scanning {
            time::every(Duration::from_millis(100)).map(|_| WriteMessage::Tick)
        } else {
            Subscription::none()
        }
    }

    fn footer(&'_ self, translations: &HashMap<String, String>) -> Element<'_, WriteMessage> {
        let counts: Vec<usize> = self
            .drives
            .iter()
            .filter_map(|drive| drive.progress.as_ref())
            .map(|progress| progress.files.load(Ordering::Relaxed))
            .collect();
        let status = match &self.error {
            Some(error) => tr!(translations, "scan_failed", "error" => error),
            None if counts.is_empty() => {
                tr!(translations, "status_select_folder")
            }
            None => tr!(
                translations,
                "total_processed",
                "files" => &counts.iter().sum::<usize>().to_string(),
                "drives" => &counts.len().to_string()
            ),
        };
        let spinner: Element<'_, WriteMessage> = if self.scanning {
            Spinner::new().width(32).height(32).into()
        } else {
            Space::new().into()
        };
        let can_scan = !self.scanning && self.drives.iter().any(DriveRow::has_selected_folder);

        row![
            text(status)
                .size(14)
                .style(theme::muted)
                .width(Length::Fill),
            spinner,
            button(text(tr!(translations, "scan_selected")))
                .on_press_maybe(can_scan.then_some(WriteMessage::Scan))
                .padding([10, 18])
                .style(theme::primary_button),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    }

    fn scan(&mut self) -> Task<WriteMessage> {
        self.scanning = true;
        self.error = None;

        let mut scans = Vec::new();

        for row in &mut self.drives {
            let folders: Vec<_> = row
                .folders
                .iter()
                .filter(|(_, selected)| *selected)
                .map(|(folder, _)| folder.clone())
                .collect();

            row.progress = (!folders.is_empty()).then(Arc::default);

            let Some(progress) = row.progress.clone() else {
                continue;
            };

            let repository = self.repository.clone();
            let drive = row.drive.clone();

            scans.push(Task::perform(
                async move {
                    let (sender, receiver) = oneshot::channel();

                    thread::spawn(move || {
                        let result = save_folders(&repository, &drive, &folders, &progress);

                        match result {
                            Ok(()) => progress.completed(),
                            Err(_) => progress.stopped(),
                        }

                        // Only fails if the application is closing.
                        let _ = sender.send(result);
                    });

                    receiver
                        .await
                        .unwrap_or_else(|error| Err(error.to_string()))
                },
                WriteMessage::DriveScanned,
            ));
        }

        Task::batch(scans).chain(Task::done(WriteMessage::ScanFinished))
    }
}

fn save_folders(
    repository: &ListerService<ListerRepository>,
    drive: &Drive,
    folders: &[Folder],
    progress: &Progress,
) -> Result<(), String> {
    let directories: Vec<_> = folders.iter().map(|folder| folder.path.clone()).collect();

    progress.scanning();

    scan_directories_counted(&directories, &progress.files, |index, files| {
        let folder = &folders[index];

        progress.saving();

        repository
            .save(&folder.name, &drive.name, drive.available_space, &files)
            .map_err(|error| error.to_string())?;

        progress.scanning();

        Ok(())
    })
    .map_err(|error| error.to_string())
}
