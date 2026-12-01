use laravel::prelude::*;

use crate::http::handlers::todos;

pub fn routes(route: &mut Router) {
    route.get("/", todos::index);
    route.post("/", todos::store);

    route.fallback(async || laravel::abort(404));
}
