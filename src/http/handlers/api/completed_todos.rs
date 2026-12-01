use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::Todo;

pub async fn destroy() -> laravel::Result<Json<Value>> {
    let cleared = Todo::query().filter(Todo::done.eq(true)).delete().await?;

    Ok(Json(json!({ "cleared": cleared })))
}
