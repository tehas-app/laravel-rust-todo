use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::Todo;

pub async fn store(mut todo: Todo) -> laravel::Result<Json<Value>> {
    let done = !todo.done;

    update!(todo { done }).await?;

    Ok(Json(json!({ "todo": todo })))
}
