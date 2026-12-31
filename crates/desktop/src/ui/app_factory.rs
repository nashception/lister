use crate::utils::dialogs::popup_error_and_exit;
use application::ListerService;
use infrastructure::database::pool::SqliteRepositoryPool;
use infrastructure::database::repository::ListerRepository;
use std::sync::Arc;

#[must_use]
pub fn create() -> Arc<ListerService<ListerRepository>> {
    let repository = ListerRepository::new(
        SqliteRepositoryPool::new("app.db").unwrap_or_else(|error| popup_error_and_exit(error)),
    );
    Arc::new(ListerService::new(repository))
}
