use std::collections::HashMap;
use std::sync::Arc;

use crate::tr;
use crate::ui::components::read::category_combo_box::CategoryComboBox;
use crate::ui::components::read::drive_combo_box::DriveComboBox;
use crate::ui::components::read::file_list::FileList;
use crate::ui::components::read::filter_option::FilterOption;
use crate::ui::components::read::pagination::Pagination;
use crate::ui::components::read::search::Search;
use crate::ui::messages::category_combo_box::CategoryComboBoxMessage;
use crate::ui::messages::drive_combo_box::DriveComboBoxMessage;
use crate::ui::messages::read_message::ReadMessage;
use crate::utils::dialogs::popup_error;
use application::ListerService;
use domain::model::file_entry::FileWithMetadata;
use domain::model::language::Language;
use domain::model::pagination::PaginatedResult;
use iced::keyboard::key::Named;
use iced::widget::{column, row};
use iced::{Element, Event, Subscription, Task, event, keyboard};
use infrastructure::database::repository::ListerRepository;

const ITEMS_PER_PAGE: usize = 100;

pub struct ReadPage {
    repository: Arc<ListerService<ListerRepository>>,
    category_combo_box: CategoryComboBox,
    drive_combo_box: DriveComboBox,
    search: Search,
    pagination: Pagination,
    file_list: FileList,
}

impl ReadPage {
    pub fn new(
        translations: &HashMap<String, String>,
        repository: Arc<ListerService<ListerRepository>>,
    ) -> (Self, Task<ReadMessage>) {
        let (category_combo_box, category_task) =
            CategoryComboBox::new(translations, repository.clone());
        let (drive_combo_box, drive_task) = DriveComboBox::new(translations, repository.clone());
        let (search, search_task) = Search::new();
        let page = Self {
            repository,
            category_combo_box,
            drive_combo_box,
            search,
            pagination: Pagination::new(ITEMS_PER_PAGE),
            file_list: FileList::new(),
        };
        (
            page,
            Task::batch([
                drive_task.map(ReadMessage::DriveComboBox),
                category_task.map(ReadMessage::CategoryComboBox),
                search_task,
            ]),
        )
    }

    pub fn title(translations: &HashMap<String, String>) -> String {
        tr!(translations, "read_page_title")
    }

    pub fn view(
        &'_ self,
        translations: &HashMap<String, String>,
        language: &Language,
    ) -> Element<'_, ReadMessage> {
        let category_combo_box = self
            .category_combo_box
            .view(translations)
            .map(ReadMessage::CategoryComboBox);
        let drive_combo_box = self
            .drive_combo_box
            .view(translations)
            .map(ReadMessage::DriveComboBox);
        let search_section = self.search.view(translations);
        let files = self.file_list.view(translations, language);
        let pagination_section = self.pagination.view(translations);

        column![
            row![category_combo_box, drive_combo_box, search_section].spacing(10),
            files,
            pagination_section
        ]
        .spacing(16)
        .into()
    }

    pub fn update(
        &mut self,
        translations: &HashMap<String, String>,
        message: ReadMessage,
    ) -> Task<ReadMessage> {
        match message {
            ReadMessage::ArrowDownPressed { shift } => self.arrow_done_pressed(shift),
            ReadMessage::ArrowLeftPressed { shift } => self.handle_left(shift),
            ReadMessage::ArrowNavigationReleased => self.load_current_page(),
            ReadMessage::ArrowRightPressed { shift } => self.handle_right(shift),
            ReadMessage::ArrowUpPressed { shift } => self.arrow_up_pressed(shift),
            ReadMessage::CategoryComboBox(msg) => match msg {
                CategoryComboBoxMessage::CategoriesFetched(categories) => {
                    self.category_combo_box.categories = categories;
                    Task::none()
                }
                CategoryComboBoxMessage::CategorySelected(category) => {
                    self.category_combo_box.selected_category = category;
                    self.process_new_search()
                }
            },
            ReadMessage::ContentChanged(content) => {
                self.search.query = content;
                Task::none()
            }
            ReadMessage::DriveComboBox(msg) => match msg {
                DriveComboBoxMessage::DrivesFetched(drives) => {
                    self.drive_combo_box.drives = drives;
                    Task::none()
                }
                DriveComboBoxMessage::DriveSelected(drive) => {
                    self.drive_combo_box.selected_drive = drive;
                    self.process_new_search()
                }
            },
            ReadMessage::EndPressed => self.file_list.snap_to_bottom(),
            ReadMessage::FilesLoaded(result) => self.handle_files_loaded(result),
            ReadMessage::PageLoaded(items) => self.show_page(items),
            ReadMessage::FirstPage => self.navigate_to_page(0),
            ReadMessage::HomePressed => self.file_list.snap_to_top(),
            ReadMessage::LastPage => {
                self.navigate_to_page(self.pagination.total_pages().saturating_sub(1))
            }
            ReadMessage::NextPage => self.next_page(),
            ReadMessage::PageDownPressed => self.arrow_done_pressed(true),
            ReadMessage::PageInputChanged(page_number) => {
                self.pagination.page_input_value = page_number;
                Task::none()
            }
            ReadMessage::PageInputSubmit => self.process_page_input(),
            ReadMessage::PageUpPressed => self.arrow_up_pressed(true),
            ReadMessage::PrevPage => self.previous_page(),
            ReadMessage::SearchClear => self.clear_search(translations),
            ReadMessage::SearchSubmit => self.process_new_search(),
        }
    }

    pub fn subscription() -> Subscription<ReadMessage> {
        Subscription::batch([event::listen_with(|event, _status, _window| match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                let keyboard::Key::Named(key) = key else {
                    return None;
                };
                match key {
                    Named::ArrowLeft => Some(ReadMessage::ArrowLeftPressed {
                        shift: modifiers.shift(),
                    }),
                    Named::ArrowRight => Some(ReadMessage::ArrowRightPressed {
                        shift: modifiers.shift(),
                    }),
                    Named::ArrowUp => Some(ReadMessage::ArrowUpPressed {
                        shift: modifiers.shift(),
                    }),
                    Named::ArrowDown => Some(ReadMessage::ArrowDownPressed {
                        shift: modifiers.shift(),
                    }),
                    Named::PageUp => Some(ReadMessage::PageUpPressed),
                    Named::PageDown => Some(ReadMessage::PageDownPressed),
                    Named::Home => Some(ReadMessage::HomePressed),
                    Named::End => Some(ReadMessage::EndPressed),
                    _ => None,
                }
            }
            Event::Keyboard(keyboard::Event::KeyReleased { key, .. }) => {
                let keyboard::Key::Named(key) = key else {
                    return None;
                };
                match key {
                    Named::ArrowLeft | Named::ArrowRight => {
                        Some(ReadMessage::ArrowNavigationReleased)
                    }
                    _ => None,
                }
            }
            _ => None,
        })])
    }

    fn process_new_search(&mut self) -> Task<ReadMessage> {
        self.pagination.reset();

        let selected_category = self
            .category_combo_box
            .selected_category()
            .map(str::to_owned);
        let selected_drive = self.drive_combo_box.selected_drive().map(str::to_owned);
        let search_query = self.search_query();
        let query_repository = self.repository.clone();
        let ipp = self.pagination.items_per_page;
        Task::perform(
            async move {
                let count = query_repository
                    .count_search_results(
                        selected_drive.as_deref(),
                        selected_category.as_deref(),
                        search_query.as_deref(),
                    )
                    .unwrap_or(0);

                let files = query_repository
                    .search_files_paginated(
                        selected_drive.as_deref(),
                        selected_category.as_deref(),
                        search_query.as_deref(),
                        0,
                        ipp as u64,
                    )
                    .unwrap_or_else(|err| {
                        popup_error(err);
                        vec![]
                    });
                PaginatedResult {
                    items: files,
                    total_count: count,
                }
            },
            ReadMessage::FilesLoaded,
        )
    }

    fn load_current_page(&self) -> Task<ReadMessage> {
        let selected_category = self
            .category_combo_box
            .selected_category()
            .map(str::to_owned);
        let selected_drive = self.drive_combo_box.selected_drive().map(str::to_owned);
        let search_query = self.search_query();
        let query_repository = self.repository.clone();
        let page = self.pagination.current_page_index;
        let ipp = self.pagination.items_per_page;

        Task::perform(
            async move {
                query_repository
                    .search_files_paginated(
                        selected_drive.as_deref(),
                        selected_category.as_deref(),
                        search_query.as_deref(),
                        page as u64,
                        ipp as u64,
                    )
                    .unwrap_or_else(|err| {
                        popup_error(err);
                        vec![]
                    })
            },
            ReadMessage::PageLoaded,
        )
    }

    fn search_query(&self) -> Option<String> {
        if self.search.query.is_empty() {
            None
        } else {
            Some(self.search.query.clone())
        }
    }

    fn previous_page(&mut self) -> Task<ReadMessage> {
        if self.pagination.prev().is_some() {
            self.load_current_page()
        } else {
            Task::none()
        }
    }

    fn next_page(&mut self) -> Task<ReadMessage> {
        if self.pagination.next().is_some() {
            self.load_current_page()
        } else {
            Task::none()
        }
    }

    fn navigate_to_page(&mut self, page_index: usize) -> Task<ReadMessage> {
        if self.pagination.navigate_to(page_index).is_some() {
            self.load_current_page()
        } else {
            Task::none()
        }
    }

    fn clear_search(&mut self, translations: &HashMap<String, String>) -> Task<ReadMessage> {
        self.category_combo_box.selected_category =
            FilterOption::All(tr!(translations, "all_categories"));
        self.drive_combo_box.selected_drive = FilterOption::All(tr!(translations, "all_drives"));
        self.search.clear();
        self.file_list.clear();
        self.pagination.clear();
        Task::none()
    }

    fn process_page_input(&mut self) -> Task<ReadMessage> {
        if let Ok(page) = self.pagination.page_input_value.parse::<usize>() {
            if page > 0 && page <= self.pagination.total_pages() {
                self.navigate_to_page(page - 1)
            } else {
                Task::none()
            }
        } else {
            Task::none()
        }
    }

    fn handle_files_loaded(&mut self, result: PaginatedResult) -> Task<ReadMessage> {
        self.pagination.total_count = result.total_count;
        self.show_page(result.items)
    }

    fn show_page(&mut self, items: Vec<FileWithMetadata>) -> Task<ReadMessage> {
        self.file_list.set_files(items);
        self.file_list.snap_to_top()
    }

    fn arrow_done_pressed(&self, shift: bool) -> Task<ReadMessage> {
        self.file_list.scroll(30., shift)
    }

    fn arrow_up_pressed(&self, shift: bool) -> Task<ReadMessage> {
        self.file_list.scroll(-30., shift)
    }

    fn handle_left(&mut self, shift: bool) -> Task<ReadMessage> {
        if shift {
            self.pagination.first_page();
        } else {
            self.pagination.prev();
        }
        Task::none()
    }

    fn handle_right(&mut self, shift: bool) -> Task<ReadMessage> {
        if shift {
            self.pagination.last_page();
        } else {
            self.pagination.next();
        }
        Task::none()
    }

    pub fn update_translations(&mut self, translations: &HashMap<String, String>) {
        self.drive_combo_box.update_translations(translations);
        self.category_combo_box.update_translations(translations);
    }
}
