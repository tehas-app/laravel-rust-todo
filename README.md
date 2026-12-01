# lr-todo

A todo app built with [Laravel for Rust](https://laravel.com/rust), Inertia + React and SQLite. It is a port of
[fu-todo](https://github.com/janit/fu-todo) with the same features: a JSON API, an optimistic UI, a starter list,
and the same hardening.

## Run it

```sh
laravel migrate   # creates storage/app/todos.sqlite with five starter todos
laravel dev       # app on :8000, plus Vite
cargo test        # feature tests run against their own storage/app/testing.sqlite
```

For production, run `npm run build`, then `cargo run --release`.

The starter todos are inserted by the migration that creates the table, so they appear exactly once. Clearing your list
does not bring them back. Point `DATABASE_URL` somewhere else to move the database. The connection runs in WAL mode.

**There is no authentication.** There is one list and no accounts. Anyone who can reach the port can read and change
every todo, as in fu-todo. Put a proxy in front for TLS, auth and rate limiting.

## API

| method | path | does |
|---|---|---|
| `GET` | `/api/todos` | list (unfinished first, then newest, max 500) |
| `POST` | `/api/todos` | add, `{"title": "..."}` → `201 {"todo": …}` |
| `DELETE` | `/api/todos` | clear completed → `{"cleared": n}` |
| `POST` | `/api/todos/{id}` | toggle done → `{"todo": …}` |
| `DELETE` | `/api/todos/{id}` | delete one → `{"ok": true}` |

`POST /` also adds a todo from a regular form submission and returns a `303` to `/`. `GET /healthz` is the health check.

## Where fu-todo's pieces went

| fu-todo | here |
|---|---|
| `db.ts` | `src/models/todo.rs`, `database/migrations/…_create_todos_table.rs` |
| `routes/api/todos/` | `src/http/handlers/api/` (`todos`, `todo_toggles`, `completed_todos`) |
| `routes/index.tsx` | `src/http/handlers/todos.rs` |
| `islands/TodoList.tsx` | `resources/js/pages/Todos.tsx` |
| `requestLog`, `X-Request-Id` | built into Laravel |
| `healthz` | `.health("/healthz")` in `src/app.rs` |
| `bodyLimit` | `LimitBody::bytes(32 * 1024)` in `src/app.rs` |
| `apiJson` | built in: `api` routes always answer with JSON errors |
| `securityHeaders`, `noStore` | `src/http/middleware/response_headers.rs` |
| `sameOrigin` | the `web` group's CSRF protection, plus `src/http/middleware/cross_site_writes.rs` on the stateless `api` group |

## Differences

- `done` is a JSON boolean, not `0`/`1`.
- Errors are shaped `{"message": …}`, as Laravel shapes them. A missing title is a `422` with field `errors`, not a
  `400`. A non-numeric id is a `404`, not a `400`.
- The CSP is sent outside the `local` environment only, because the Vite dev server injects inline scripts.
- With JavaScript disabled, an Inertia page only renders if SSR is on (`INERTIA_SSR=true`, `npm run build:ssr`).
  Over plain HTTP on a host other than localhost, browsers omit `Sec-Fetch-Site`. A no-JS form post there needs a CSRF
  token, which this page does not render.

## License

Apache License 2.0. See [LICENSE](LICENSE).
