import { useState, type FormEvent } from 'react';

interface Todo {
    id: number;
    title: string;
    done: boolean;
    created_at: string;
    updated_at: string;
}

interface Props {
    todos: Todo[];
    requestId: string;
}

/** Whether the server took it. Being offline is a refusal too, not a rejection to leak. */
async function sent(path: string, method: string): Promise<boolean> {
    try {
        return (await fetch(path, { method, headers: { accept: 'application/json' } })).ok;
    } catch {
        return false;
    }
}

export default function Todos({ todos: initial, requestId }: Props) {
    const [todos, setTodos] = useState(initial);
    const [draft, setDraft] = useState('');
    const [busy, setBusy] = useState(false);

    const remaining = todos.filter((todo) => !todo.done).length;

    async function add(event: FormEvent) {
        event.preventDefault();
        const title = draft.trim();
        if (!title || busy) return;

        setBusy(true);
        try {
            const response = await fetch('/api/todos', {
                method: 'POST',
                headers: { 'content-type': 'application/json', accept: 'application/json' },
                body: JSON.stringify({ title }),
            });
            if (response.ok) {
                const { todo } = (await response.json()) as { todo: Todo };
                setTodos((current) => [todo, ...current]);
                setDraft('');
            }
        } catch {
            // Offline: keep the draft so nothing typed is lost.
        } finally {
            setBusy(false);
        }
    }

    async function toggle(id: number) {
        const flip = () =>
            setTodos((current) => current.map((todo) => (todo.id === id ? { ...todo, done: !todo.done } : todo)));

        flip();
        if (!(await sent(`/api/todos/${id}`, 'POST'))) flip();
    }

    async function remove(id: number) {
        const before = todos;
        setTodos(before.filter((todo) => todo.id !== id));
        if (!(await sent(`/api/todos/${id}`, 'DELETE'))) setTodos(before);
    }

    async function clearDone() {
        const before = todos;
        setTodos(before.filter((todo) => !todo.done));
        if (!(await sent('/api/todos', 'DELETE'))) setTodos(before);
    }

    return (
        <div className="mx-auto max-w-xl px-4 py-12 font-sans text-[#1b1b18]">
            <header className="mb-6">
                <h1 className="text-3xl font-semibold">lr-todo</h1>
                <p className="text-[#8a8a95]">A todo app on Laravel for Rust and SQLite.</p>
            </header>

            <section>
                {/* Also a real POST target, so adding works without JavaScript when SSR is on. */}
                <form className="mb-4 flex gap-2" method="post" action="/" onSubmit={add}>
                    <input
                        className="flex-1 rounded-lg border border-[#d5d5dc] px-3 py-2.5 focus:outline-2 focus:outline-offset-1 focus:outline-[rebeccapurple]"
                        name="title"
                        id="new-todo"
                        placeholder="What needs doing?"
                        value={draft}
                        onChange={(event) => setDraft(event.target.value)}
                        autoComplete="off"
                        maxLength={200}
                    />
                    <button
                        className="cursor-pointer rounded-lg bg-[rebeccapurple] px-4 py-2.5 font-semibold text-white hover:bg-[color-mix(in_srgb,rebeccapurple_85%,white)] disabled:opacity-60"
                        type="submit"
                        disabled={busy}
                    >
                        Add
                    </button>
                </form>

                {todos.length === 0 ? (
                    <p className="py-4.5 text-[#8a8a95]" id="empty">
                        Nothing yet. Add the first one.
                    </p>
                ) : (
                    <ul className="grid gap-1.5" id="todos">
                        {todos.map((todo) => (
                            <li
                                key={todo.id}
                                data-id={todo.id}
                                className="flex items-center gap-2.5 rounded-lg border border-[#e3e3e8] bg-white px-3 py-2.5 hover:border-[#c9c9d2]"
                            >
                                <input
                                    className="size-4.5 cursor-pointer"
                                    type="checkbox"
                                    checked={todo.done}
                                    onChange={() => toggle(todo.id)}
                                    aria-label={`Toggle ${todo.title}`}
                                />
                                <span className={`flex-1 ${todo.done ? 'line-through opacity-55' : ''}`}>
                                    {todo.title}
                                </span>
                                <button
                                    className="cursor-pointer rounded-md px-1.5 py-0.5 text-lg leading-none text-[#8a8a95] hover:bg-[#f2f2f5] hover:text-[#c0392b]"
                                    type="button"
                                    onClick={() => remove(todo.id)}
                                    aria-label={`Delete ${todo.title}`}
                                >
                                    ×
                                </button>
                            </li>
                        ))}
                    </ul>
                )}

                <div className="mt-3.5 flex items-center justify-between text-sm text-[#8a8a95]">
                    <span id="remaining">{remaining} remaining</span>
                    <button className="cursor-pointer underline" type="button" onClick={clearDone}>
                        Clear done
                    </button>
                </div>
            </section>

            <footer className="mt-10 text-xs text-[#8a8a95]">request {requestId}</footer>
        </div>
    );
}
