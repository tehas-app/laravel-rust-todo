use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database
        .add_connection(
            "sqlite",
            // WAL keeps reads from blocking the single writer once more than one request is in flight...
            ConnectionConfig::new("sqlite://storage/app/todos.sqlite?mode=rwc").initialize("PRAGMA journal_mode = WAL"),
        )
        .apply_env(env);

    database
}
