use crate::tr;
use crate::ui::components::read::filter_option::FilterOption;
use crate::ui::messages::category_combo_box::CategoryComboBoxMessage;
use crate::ui::theme;
use crate::utils::dialogs::popup_error;
use application::ListerService;
use iced::widget::pick_list;
use iced::{Element, Task};
use infrastructure::database::repository::ListerRepository;
use std::collections::HashMap;
use std::sync::Arc;

pub struct CategoryComboBox {
    repository: Arc<ListerService<ListerRepository>>,
    pub categories: Vec<String>,
    pub selected_category: FilterOption,
}

impl CategoryComboBox {
    pub fn new(
        translations: &HashMap<String, String>,
        repository: Arc<ListerService<ListerRepository>>,
    ) -> (Self, Task<CategoryComboBoxMessage>) {
        let category_combo_box = Self {
            repository,
            categories: vec![],
            selected_category: FilterOption::All(tr!(translations, "all_categories")),
        };

        let task = category_combo_box.find_categories();

        (category_combo_box, task)
    }

    pub fn view(
        &self,
        translations: &HashMap<String, String>,
    ) -> Element<'_, CategoryComboBoxMessage> {
        let mut options = vec![FilterOption::All(tr!(translations, "all_categories"))];
        options.extend(self.categories.iter().cloned().map(FilterOption::Value));

        pick_list(
            options,
            Some(self.selected_category.clone()),
            CategoryComboBoxMessage::CategorySelected,
        )
        .padding(10)
        .style(theme::picker)
        .menu_style(theme::menu)
        .into()
    }

    pub fn selected_category(&self) -> Option<&str> {
        match &self.selected_category {
            FilterOption::All(_) => None,
            FilterOption::Value(category) => Some(category),
        }
    }

    pub fn find_categories(&self) -> Task<CategoryComboBoxMessage> {
        let repository = self.repository.clone();

        Task::perform(
            async move {
                repository.find_all_category_names().unwrap_or_else(|err| {
                    popup_error(err);
                    vec![]
                })
            },
            CategoryComboBoxMessage::CategoriesFetched,
        )
    }

    pub fn update_translations(&mut self, translations: &HashMap<String, String>) {
        if matches!(self.selected_category, FilterOption::All(_)) {
            self.selected_category =
                FilterOption::All(tr!(translations, "all_categories"));
        }
    }
}
