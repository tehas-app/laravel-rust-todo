use laravel::http::Created;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::todos::NewTodo;
use crate::models::Todo;

pub async fn index() -> laravel::Result<Json<Value>> {
    let todos = Todo::list().await?;

    Ok(Json(json!({ "todos": todos })))
}

pub async fn store(Valid(input): Valid<NewTodo>) -> laravel::Result<Created<Value>> {
    let todo = input.save().await?;

    Ok(Created(json!({ "todo": todo })))
}

pub async fn destroy(todo: Todo) -> laravel::Result<Json<Value>> {
    todo.delete().await?;

    Ok(Json(json!({ "ok": true })))
}
