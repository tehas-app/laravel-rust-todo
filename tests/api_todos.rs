use app::models::Todo;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn todos_are_listed_without_caching(app: Application) {
    app.get("/api/todos")
        .await
        .assert_ok()
        .assert_header("cache-control", "no-store")
        .assert_json_count_at("todos", 5)
        .assert_json_structure(json!({ "todos": { "*": ["id", "title", "done", "created_at"] } }));
}

#[laravel::test]
async fn a_todo_can_be_added(app: Application) {
    app.post("/api/todos")
        .json(json!({ "title": "  Buy milk " }))
        .await
        .assert_created()
        .assert_json(json!({ "todo": { "title": "Buy milk", "done": false } }));

    app.assert_database_has("todos", json!({ "title": "Buy milk" })).await;
}

#[laravel::test]
async fn titles_are_capped_at_200_characters(app: Application) {
    app.post("/api/todos")
        .json(json!({ "title": "x".repeat(300) }))
        .await
        .assert_created()
        .assert_json_path_where("todo.title", |title: String| title.chars().count() == 200);
}

#[laravel::test]
async fn a_title_is_required(app: Application) {
    for body in [
        json!({}),
        json!({ "title": "   " }),
        json!({ "title": "\0" }),
        json!({ "title": 42 }),
    ] {
        app.post("/api/todos").json(body).await.assert_unprocessable();
    }

    app.assert_database_count("todos", 5).await;
}

#[laravel::test]
async fn a_todo_can_be_toggled_back_and_forth(app: Application) -> laravel::Result<()> {
    let todo = create!(Todo { title: "Walk" }).await?;
    let path = format!("/api/todos/{}", todo.id);

    app.post(&path)
        .await
        .assert_ok()
        .assert_json(json!({ "todo": { "done": true } }));
    app.post(&path)
        .await
        .assert_ok()
        .assert_json(json!({ "todo": { "done": false } }));

    Ok(())
}

#[laravel::test]
async fn a_todo_can_be_deleted(app: Application) -> laravel::Result<()> {
    let todo = create!(Todo { title: "Walk" }).await?;

    app.delete(format!("/api/todos/{}", todo.id))
        .await
        .assert_ok()
        .assert_json(json!({ "ok": true }));

    app.assert_model_missing(&todo).await;

    Ok(())
}

#[laravel::test]
async fn missing_todos_are_json_404s(app: Application) {
    app.post("/api/todos/999999")
        .await
        .assert_not_found()
        .assert_json_path_where("message", |_: String| true);
    app.delete("/api/todos/999999").await.assert_not_found();
    app.delete("/api/todos/abc").await.assert_not_found();
    app.get("/api/nope")
        .await
        .assert_not_found()
        .assert_header("cache-control", "no-store");
}

#[laravel::test]
async fn clearing_removes_only_done_todos(app: Application) -> laravel::Result<()> {
    create!(Todo {
        title: "Done one",
        done: true
    })
    .await?;
    create!(Todo {
        title: "Done two",
        done: true
    })
    .await?;

    app.delete("/api/todos")
        .await
        .assert_ok()
        .assert_json(json!({ "cleared": 2 }));

    app.assert_database_count("todos", 5).await;
    app.assert_database_missing("todos", json!({ "done": true })).await;

    Ok(())
}

#[laravel::test]
async fn cross_site_writes_are_refused(app: Application) -> laravel::Result<()> {
    let todo = create!(Todo { title: "Walk" }).await?;
    let path = format!("/api/todos/{}", todo.id);

    app.post(&path)
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_forbidden();
    app.post(&path)
        .header("sec-fetch-site", "same-site")
        .await
        .assert_forbidden();

    app.assert_database_has("todos", json!({ "id": todo.id, "done": false }))
        .await;

    app.post(&path)
        .header("sec-fetch-site", "same-origin")
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn cross_site_reads_are_allowed(app: Application) {
    app.get("/api/todos")
        .header("sec-fetch-site", "cross-site")
        .await
        .assert_ok();
}

#[laravel::test]
async fn oversized_bodies_are_rejected(app: Application) {
    app.post("/api/todos")
        .header("content-type", "application/json")
        .body(format!(r#"{{"title":"{}"}}"#, "x".repeat(40 * 1024)))
        .await
        .assert_status(413);
}
