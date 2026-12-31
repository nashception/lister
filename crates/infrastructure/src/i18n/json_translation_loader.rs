use crate::database::pool::InfrastructureError;
use domain::model::language::Language;
use std::collections::HashMap;

/// Loads translations for the specified language.
///
/// # Errors
/// Returns an error if the translation file cannot be read or parsed.
pub fn load_translations(
    language: &Language,
) -> Result<HashMap<String, String>, InfrastructureError> {
    let data = match language {
        Language::English => include_str!("../../../../translations/en.json"),
        Language::French => include_str!("../../../../translations/fr.json"),
    };
    Ok(serde_json::from_str(data)?)
}
