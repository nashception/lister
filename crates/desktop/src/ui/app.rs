use crate::tr;
use crate::ui::messages::app_message::AppMessage;
use crate::ui::pages::delete_page::DeletePage;
use crate::ui::pages::read_page::ReadPage;
use crate::ui::pages::write_page::WritePage;
use crate::ui::theme;
use crate::utils::dialogs::{popup_error, popup_info};
use application::ListerService;
use domain::model::language::Language;
use humansize::{DECIMAL, format_size};
use iced::keyboard::Modifiers;
use iced::keyboard::key::Named;
use iced::widget::operation::{focus_next, focus_previous};
use iced::widget::{Space, button, column, container, row, text};
use iced::window::{Icon, Settings, icon};
use iced::{Alignment, Element, Event, Length, Subscription, Task, event, keyboard};
use infrastructure::database::repository::ListerRepository;
use infrastructure::i18n::json_translation_loader::load_translations;
use png::Decoder;
use std::collections::HashMap;
use std::io::Cursor;
use std::sync::Arc;

enum Page {
    Delete(DeletePage),
    Read(ReadPage),
    Write(WritePage),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageKind {
    Delete,
    Read,
    Write,
}

pub struct ListerApp {
    repository: Arc<ListerService<ListerRepository>>,
    current_language: Language,
    translations: HashMap<String, String>,
    current_page: Page,
}

impl ListerApp {
    pub fn new(repository: Arc<ListerService<ListerRepository>>) -> (Self, Task<AppMessage>) {
        let (current_language, translations) = repository.translations();

        let (read_page, task) = ReadPage::new(&translations, repository.clone());

        (
            Self {
                repository,
                current_language,
                translations,
                current_page: Page::Read(read_page),
            },
            task.map(AppMessage::Read),
        )
    }

    #[must_use]
    pub fn window() -> Settings {
        Settings {
            icon: Self::lister_icon(),
            ..Default::default()
        }
    }

    #[must_use]
    pub fn title(&self) -> String {
        match &self.current_page {
            Page::Delete(_) => DeletePage::title(&self.translations),
            Page::Read(_) => ReadPage::title(&self.translations),
            Page::Write(_) => WritePage::title(&self.translations),
        }
    }

    pub fn view(&'_ self) -> Element<'_, AppMessage> {
        let toolbar = self.toolbar();

        let nav_bar = self.nav_bar();

        let content = match &self.current_page {
            Page::Delete(page) => page
                .view(&self.translations, &self.current_language)
                .map(AppMessage::Delete),
            Page::Read(page) => page
                .view(&self.translations, &self.current_language)
                .map(AppMessage::Read),
            Page::Write(page) => page.view(&self.translations).map(AppMessage::Write),
        };

        let page = container(content)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::card);

        column![toolbar, nav_bar, page]
            .spacing(16)
            .padding(24)
            .into()
    }

    pub fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            AppMessage::ChangeLanguage(language) => self.change_language(language),
            AppMessage::ChangePage(page_kind) => self.change_page(page_kind),
            AppMessage::ChangePageNext => {
                let next = match self.current_page {
                    Page::Delete(_) => PageKind::Read,
                    Page::Read(_) => PageKind::Write,
                    Page::Write(_) => PageKind::Delete,
                };

                self.change_page(next)
            }
            AppMessage::CompactDatabase => {
                let repository = self.repository.clone();
                Task::perform(
                    async move {
                        repository.compact().unwrap_or_else(|err| {
                            popup_error(err);
                            0
                        })
                    },
                    AppMessage::DatabaseCompacted,
                )
            }
            AppMessage::DatabaseCompacted(freed_space) => {
                let translations = self.translations.clone();
                popup_info(
                    tr!(&translations, "compacted", "freed_space" => &format_size(freed_space, DECIMAL)),
                );
                Task::none()
            }
            AppMessage::Delete(msg) => {
                if let Page::Delete(page) = &mut self.current_page {
                    page.update(msg).map(AppMessage::Delete)
                } else {
                    Task::none()
                }
            }
            AppMessage::LanguageChanged(language, translations) => {
                self.current_language = language;
                self.translations = translations;
                if let Page::Read(page) = &mut self.current_page {
                    page.update_translations(&self.translations);
                }
                Task::none()
            }
            AppMessage::Read(msg) => {
                if let Page::Read(page) = &mut self.current_page {
                    page.update(&self.translations, msg).map(AppMessage::Read)
                } else {
                    Task::none()
                }
            }
            AppMessage::TabPressed { shift } => {
                if shift {
                    focus_previous()
                } else {
                    focus_next()
                }
            }
            AppMessage::Write(msg) => {
                if let Page::Write(page) = &mut self.current_page {
                    page.update(msg).map(AppMessage::Write)
                } else {
                    Task::none()
                }
            }
        }
    }

    pub fn subscription(&self) -> Subscription<AppMessage> {
        let app_subscription = event::listen_with(|event, _status, _window| match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                let keyboard::Key::Named(key) = key else {
                    return None;
                };

                match (key, modifiers) {
                    (Named::Tab, Modifiers::CTRL) => Some(AppMessage::ChangePageNext),
                    (Named::Tab, _) => Some(AppMessage::TabPressed {
                        shift: modifiers.shift(),
                    }),
                    _ => None,
                }
            }
            _ => None,
        });

        let page_subscription = match &self.current_page {
            Page::Delete(_) => Subscription::none(),
            Page::Read(_) => ReadPage::subscription().map(AppMessage::Read),
            Page::Write(p) => p.subscription().map(AppMessage::Write),
        };

        Subscription::batch(vec![app_subscription, page_subscription])
    }

    fn lister_icon() -> Option<Icon> {
        let result = (|| -> Result<Icon, String> {
            let decoder = Decoder::new(Cursor::new(include_bytes!("assets/icon.png")));

            let mut reader = decoder.read_info().map_err(|error| error.to_string())?;

            let mut buffer = vec![
                0;
                reader
                    .output_buffer_size()
                    .ok_or_else(|| "PNG output buffer size overflow".to_owned())?
            ];

            let info = reader
                .next_frame(&mut buffer)
                .map_err(|error| error.to_string())?;

            icon::from_rgba(
                buffer[..info.buffer_size()].to_vec(),
                info.width,
                info.height,
            )
            .map_err(|error| error.to_string())
        })();

        result.map_err(popup_error).ok()
    }

    fn nav_bar(&'_ self) -> Element<'_, AppMessage> {
        let tab = |label: String, kind: PageKind, active: bool| {
            button(text(label).align_x(Alignment::Center))
                .on_press(AppMessage::ChangePage(kind))
                .padding([8, 22])
                .style(theme::tab_button(active))
        };

        let tabs = row![
            tab(
                tr!(&self.translations, "read_page"),
                PageKind::Read,
                matches!(&self.current_page, Page::Read(_))
            ),
            tab(
                tr!(&self.translations, "write_page"),
                PageKind::Write,
                matches!(&self.current_page, Page::Write(_))
            ),
            tab(
                tr!(&self.translations, "delete_page"),
                PageKind::Delete,
                matches!(&self.current_page, Page::Delete(_))
            ),
        ]
        .spacing(4);

        container(tabs).padding(4).style(theme::tab_track).into()
    }

    fn toolbar(&'_ self) -> Element<'_, AppMessage> {
        row![
            text(tr!(&self.translations, "header"))
                .size(26)
                .style(theme::heading),
            text(concat!("v", env!("CARGO_PKG_VERSION")))
                .size(13)
                .style(theme::muted),
            Space::new().width(Length::Fill),
            button(text(tr!(&self.translations, "compact")).size(14))
                .on_press(AppMessage::CompactDatabase)
                .padding([6, 14])
                .style(theme::ghost_button),
            button(text(self.current_language.to_string()).size(14))
                .on_press(AppMessage::ChangeLanguage(self.current_language.toggle()))
                .padding([6, 14])
                .style(theme::ghost_button),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .width(Length::Fill)
        .into()
    }

    fn change_language(&self, language: Language) -> Task<AppMessage> {
        let language_use_case = self.repository.clone();
        Task::perform(
            async move {
                language_use_case
                    .set_language(&language)
                    .unwrap_or_else(popup_error);
                let translations = load_translations(&language).unwrap_or_else(|err| {
                    popup_error(err);
                    HashMap::default()
                });
                (language, translations)
            },
            |(language, translations)| AppMessage::LanguageChanged(language, translations),
        )
    }

    fn change_page(&mut self, page_kind: PageKind) -> Task<AppMessage> {
        let already_on_page = matches!(
            (&self.current_page, page_kind),
            (Page::Delete(_), PageKind::Delete)
                | (Page::Read(_), PageKind::Read)
                | (Page::Write(_), PageKind::Write)
        );

        if already_on_page {
            return Task::none();
        }
        match page_kind {
            PageKind::Delete => {
                let (page, task) = DeletePage::new(self.repository.clone());
                self.current_page = Page::Delete(page);
                task.map(AppMessage::Delete)
            }
            PageKind::Read => {
                let (page, task) = ReadPage::new(&self.translations, self.repository.clone());
                self.current_page = Page::Read(page);
                task.map(AppMessage::Read)
            }
            PageKind::Write => {
                let (page, task) = WritePage::new(self.repository.clone());
                self.current_page = Page::Write(page);
                task.map(AppMessage::Write)
            }
        }
    }
}
