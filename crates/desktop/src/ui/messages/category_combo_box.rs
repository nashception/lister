use crate::ui::components::read::filter_option::FilterOption;

#[derive(Debug, Clone)]
pub enum CategoryComboBoxMessage {
    CategoriesFetched(Vec<String>),
    CategorySelected(FilterOption),
}
