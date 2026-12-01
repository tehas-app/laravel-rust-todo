use laravel::db::{self, AnyTransaction, values};

const STARTER_TODOS: [&str; 5] = [
    "Have fun together",
    "Explore what you can do together",
    "Make it about just the two of you",
    "Give the relationship more",
    "Realize the moment has arrived",
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("todos", |table| {
            table.id();
            table.string("title").length(200);
            table.boolean("done").default(false);
            table.timestamps();
        })
        .await?;

    // Seeded here rather than in a seeder so it happens exactly once: clearing the list must not bring these back...
    // Reversed because the list shows newest first and these should read top-down.
    let now = laravel::now();
    let rows: Vec<_> = STARTER_TODOS
        .iter()
        .rev()
        .map(|title| values! { title: *title, created_at: now.clone(), updated_at: now.clone() })
        .collect();

    db::table("todos").insert(rows).await?;

    Ok(())
}
