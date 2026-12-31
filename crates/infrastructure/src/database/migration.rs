use super::pool::InfrastructureError;
use crate::database::migrations::v1_initial_schema;
use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

const MIGRATION_ARRAY: &[M] = &[M::up(v1_initial_schema::UP)];

const MIGRATIONS: Migrations = Migrations::from_slice(MIGRATION_ARRAY);

pub fn migrate(connection: &mut Connection) -> Result<(), InfrastructureError> {
    connection.pragma_update(None, "foreign_keys", true)?;

    MIGRATIONS
        .to_latest(connection)
        .map_err(|error| InfrastructureError::Migration(error.to_string()))
}
