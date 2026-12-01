use laravel::model::{create, model};
use laravel::time::Timestamp;

pub const MAX_TITLE_CHARS: usize = 200;

/// Nothing stops a client from adding rows forever, so neither the page nor the API list grows with them...
pub const LIST_LIMIT: u64 = 500;

#[model]
pub struct Todo {
    pub id: i64,
    pub title: String,
    #[default]
    pub done: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Todo {
    /// Unfinished before done, newest first.
    pub async fn list() -> laravel::Result<Vec<Todo>> {
        Todo::query()
            .order_by(Todo::done)
            .order_by(Todo::id.desc())
            .limit(LIST_LIMIT)
            .get()
            .await
    }

    /// Returns `None` when nothing is left of the title once it's cleaned.
    pub async fn add(title: &str) -> laravel::Result<Option<Todo>> {
        let Some(title) = clean_title(title) else {
            return Ok(None);
        };

        create!(Todo { title }).await.map(Some)
    }
}

/// NUL goes before the emptiness check: SQLite would cut the stored title at it, so "\0" would land as ""...
pub fn clean_title(raw: &str) -> Option<String> {
    let title: String = raw.replace('\0', "").trim().chars().take(MAX_TITLE_CHARS).collect();

    (!title.is_empty()).then_some(title)
}

#[cfg(test)]
mod tests {
    use super::clean_title;

    #[test]
    fn titles_are_trimmed_and_capped() {
        assert_eq!(clean_title("  milk  ").as_deref(), Some("milk"));
        assert_eq!(clean_title(&"x".repeat(300)).unwrap().chars().count(), 200);
    }

    #[test]
    fn blank_and_nul_only_titles_are_rejected() {
        assert_eq!(clean_title("   "), None);
        assert_eq!(clean_title("\0"), None);
        assert_eq!(clean_title("a\0b").as_deref(), Some("ab"));
    }
}
