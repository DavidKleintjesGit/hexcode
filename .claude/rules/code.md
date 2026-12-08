# Code guidelines

> **Scope:** Hexcode (Laravel Rust)
> **Last reviewed:** 2026-12-08
> **Translated from:** the Laravel PHP rules of no-time-api and DevDock

Rules for every line of Rust and TypeScript — production code and tests alike. Layers are in `architecture.md`, tests in `testing.md`.

## Tooling decides the layout

- **`cargo fmt` and `npm run check:fix` decide formatting.** No hand alignment, no style debate.
- **`cargo clippy --all-targets -- -D warnings` stays clean.** A warning is not allowed to sit in the codebase.

## Errors

- **No `unwrap()`, `expect()` or `panic!` outside tests.** Return `laravel::Result` and use `?`.
- An error carries what it ran into, never a sentence for the screen. The text a user reads comes from an enum's `label()`.

## Naming

- **A variable says exactly what it holds, and the suffix says its type:** `worktree_entity`, `worktree_object`, `worktree_model`, `worktree_view`.
- **`worktree` alone is wrong**, and so are `data`, `result`, `item`, `value` — names that survive a copy-paste into any context. This holds for closure and loop variables too.
- **Every domain type ends in its kind:** `*Object`, `*Entity`, `*Collection`, `*Repository`, `*Action`, `*Enum`, `*Policy`, `*View`, `*Input`. Handlers are modules named after the resource.
- **Events and listeners are the exception:** an event is a past-tense fact (`WorktreeSummoned`), a listener its reaction (`open_site_on_worktree_summoned`).
- `*_model` never leaves a repository implementation.

## IDs are newtypes

- **An ID is never a raw integer or string** — not as an argument, not as a field. Full rule in `architecture.md`, `## IDs`.

## Typed over untyped

- **Holding a struct means reading its fields.** Never go through `serde_json::Value` or a `HashMap<String, _>` to read one field of something that has a type.
- Raw JSON from an external API is parsed into a struct at the boundary, once.

## One moment, one variable

- **When more than one value derives from the same moment, capture the moment once** and read every value off that variable. Two calls to "now" can return different instants.

## TypeScript

- **Strict mode, no `any`.** Props of a page have a type that mirrors the Rust view struct.
- Components are named for what they show (`BranchStatus`), not where they sit (`RightPanel`).

## Config

- **Check every usage before renaming an env key or a config section field.** A missed one fails only at runtime.

## Comments

A comment describes the thing it sits on — factually, in the domain's words.

- **Lead with what this thing is or does**, present tense, in domain terms.
- **Add a "why" only when it is non-obvious and earns its place.** When the code says it plainly, write no comment.
- **Describe only the item in front of you.** Point at a related item with a doc link (`[`Other`]`), never explain its internals.
- **Never describe your own mechanics in the negative** (`no database`, `does nothing else`). A *domain* fact that happens to be negative is fine.
- Doc comments (`///`) on public items keep their `# Errors` section when the function returns a `Result`.
