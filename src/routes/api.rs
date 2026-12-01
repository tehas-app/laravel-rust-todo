use laravel::prelude::*;

use crate::http::handlers::api::{completed_todos, todo_toggles, todos};

pub fn routes(route: &mut Router) {
    route.get("/todos", todos::index);
    route.post("/todos", todos::store);
    route.delete("/todos", completed_todos::destroy);
    route.post("/todos/{todo}", todo_toggles::store);
    route.delete("/todos/{todo}", todos::destroy);

    route.fallback(async || laravel::abort(404));
}
