# Laravel Rust on a Software Factory

This repository is a trial. It tests what it takes to onboard a
[Laravel for Rust](https://laravel.com/rust) application to the
[Tehas](https://tehas.app) software factory, so that work on the app can arrive as reviewed pull requests built from
GitHub issues.

The app is deliberately small and complete: a todo list on Laravel for Rust, Inertia + React and SQLite. It ports
[fu-todo](https://github.com/janit/fu-todo) feature for feature: a JSON API, an optimistic UI, a starter list, and the
same hardening. It is small enough to read in one sitting, but it still uses every layer a real Laravel for Rust app
has: routing, handlers, models, migrations, validation, middleware, Inertia pages, feature tests and a Vite build.

## Tehas

[Tehas](https://github.com/tehas-app/tehas-factory) is the Lean Software Factory, powered by the
[Pi coding agent](https://pi.dev) with the [pi-rukas](https://github.com/trail-openers/pi-rukas) extension running the
work cycle. Its name is Estonian for factory. It works like this:

1. A person writes a GitHub issue with acceptance criteria and labels it `tehas:ready`.
2. A dispatcher picks the issue up and starts a cycle in a sandboxed container, on self-hosted models.
3. pi-rukas explores the code, plans, writes the change, runs the repository's own gates and reviews the result.
4. A pull request comes back. A person reviews and merges it. Tehas never deploys.

Tehas installs one factory per product repository. The product meets Tehas through a contract of files it keeps
itself, described in [A new project](https://github.com/tehas-app/tehas-factory/blob/main/host/docs/new-project.md).
Code standards across the Tehas system are in [tehas-standard](https://github.com/tehas-app/tehas-standard).

## The trial

Tehas does not care which stack a product uses, as long as the product states how to install it, verify it and
prove that it starts. Laravel for Rust is new. It is in beta, needs Rust 1.99 or later, and is a Rust and Node project
at once. This trial finds out what onboarding such an app takes, and writes down the steps so the next Laravel for
Rust app can follow them.

The trial should answer these questions:

- Does the sandbox image build and test a Laravel for Rust app: Rust 1.99+, Node 22.18+, cargo and npm in one
  checkout?
- Do the gates fit the factory's limits? The first cargo build of the framework is heavy, and a cycle has CPU, memory
  and time limits.
- Do pi-rukas cycles follow the conventions in `AGENTS.md` and the Laravel for Rust skills in `.agents/skills/`? Those
  skills send agents to the docs bundled with the installed crate instead of to Laravel PHP habits.
- Can the app run as a per-pull-request preview in one container, with SQLite on a volume?
- How do the pull requests from real issues compare with what a person would write?

### Where the repository stands

| Contract item | State |
| --- | --- |
| `AGENTS.md` with the rules agents work under | Present, from the Laravel for Rust starter. It still needs the review bar and a "never touch" list |
| `.agents/skills/` project skills | Present: seven Laravel for Rust skills that ship with the starter |
| Dependencies from lockfiles | Present: `Cargo.lock` (`cargo fetch --locked`) and `package-lock.json` (`npm ci`) |
| `.pi/verify-cmd`, the fast gate | To add: `cargo test` and the frontend checks |
| `.pi/verify-cmd-full`, the full gate | To add: also `cargo fmt --check`, `cargo clippy --all-targets`, `npm run check` and `npm run build` |
| `.pi/smoke-cmd`, proving the app starts | To add: migrate a temporary SQLite file, start the server and ask `/healthz` and `/api/todos` |
| `preview/Dockerfile` | To add |
| `.tehas/tehas.toml`, naming the standard it follows | To decide |

Each step that is done gets its own commit, so the history of this repository is also the record of the onboarding.

## The app

### Run it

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

### API

| method | path | does |
|---|---|---|
| `GET` | `/api/todos` | list (unfinished first, then newest, max 500) |
| `POST` | `/api/todos` | add, `{"title": "..."}` → `201 {"todo": …}` |
| `DELETE` | `/api/todos` | clear completed → `{"cleared": n}` |
| `POST` | `/api/todos/{id}` | toggle done → `{"todo": …}` |
| `DELETE` | `/api/todos/{id}` | delete one → `{"ok": true}` |

`POST /` also adds a todo from a regular form submission and returns a `303` to `/`. `GET /healthz` is the health check.

### Where fu-todo's pieces went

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

### Differences

- `done` is a JSON boolean, not `0`/`1`.
- Errors are shaped `{"message": …}`, as Laravel shapes them. A missing title is a `422` with field `errors`, not a
  `400`. A non-numeric id is a `404`, not a `400`.
- The CSP is sent outside the `local` environment only, because the Vite dev server injects inline scripts.
- With JavaScript disabled, an Inertia page only renders if SSR is on (`INERTIA_SSR=true`, `npm run build:ssr`).
  Over plain HTTP on a host other than localhost, browsers omit `Sec-Fetch-Site`. A no-JS form post there needs a CSRF
  token, which this page does not render.

## License

Apache License 2.0. See [LICENSE](LICENSE).
