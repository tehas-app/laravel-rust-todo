use app::models::Todo;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_database_starts_with_the_starter_list(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Todos")
        .has_count("todos", 5)
        .equals("todos.0.title", "Have fun together")
        .equals("todos.4.title", "Realize the moment has arrived")
        .has("requestId");
}

#[laravel::test]
async fn unfinished_todos_come_first_then_newest(app: Application) -> laravel::Result<()> {
    Todo::query().delete().await?;
    create!(Todo {
        title: "Old and done",
        done: true
    })
    .await?;
    create!(Todo { title: "Older" }).await?;
    create!(Todo { title: "Newer" }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .equals("todos.0.title", "Newer")
        .equals("todos.1.title", "Older")
        .equals("todos.2.title", "Old and done");

    Ok(())
}

#[laravel::test]
async fn the_form_adds_a_todo_and_redirects_home(app: Application) {
    app.post("/")
        .form([("title", "  Buy milk  ")])
        .await
        .assert_status(303)
        .assert_redirect_to("/");

    app.assert_database_has("todos", json!({ "title": "Buy milk", "done": false }))
        .await;
}

#[laravel::test]
async fn the_form_rejects_a_blank_title(app: Application) {
    app.post("/").form([("title", "   ")]).await.assert_invalid(&["title"]);

    app.assert_database_count("todos", 5).await;
}

#[laravel::test]
async fn pages_carry_the_security_headers(app: Application) {
    app.get("/")
        .await
        .assert_header("x-frame-options", "DENY")
        .assert_header("referrer-policy", "strict-origin-when-cross-origin")
        .assert_header_contains("content-security-policy", "script-src 'self'")
        .assert_header_present("x-request-id");
}

#[laravel::test]
async fn unknown_pages_are_not_found_and_not_cached(app: Application) {
    app.get("/nope")
        .await
        .assert_not_found()
        .assert_header("cache-control", "no-store");
}

#[laravel::test]
async fn the_health_check_answers(app: Application) {
    app.get("/healthz").await.assert_ok();
}
