use laravel::head::{self, Head};
use laravel::http::RequestId;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::Todo;

#[laravel::input]
#[validate(anyone)]
pub struct NewTodo {
    #[validate(required)]
    pub title: String,
}

impl NewTodo {
    /// The `required` rule passes "\0", which cleans down to nothing...
    pub async fn save(&self) -> laravel::Result<Todo> {
        match Todo::add(&self.title).await? {
            Some(todo) => Ok(todo),
            None => invalid!(title => "The title field is required."),
        }
    }
}

pub async fn index(request_id: RequestId) -> laravel::Result<Page> {
    let todos = Todo::list().await?;

    head::merge(Head::new().description("A todo app on Laravel for Rust and SQLite."));

    Ok(inertia::render(
        "Todos",
        props! { todos, requestId => request_id.to_string() },
    ))
}

/// The form posts here for real, so adding works with JavaScript disabled.
pub async fn store(Valid(input): Valid<NewTodo>) -> laravel::Result<Redirect> {
    input.save().await?;

    Ok(Redirect::to("/").status(303))
}
