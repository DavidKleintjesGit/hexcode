# Testing guidelines

> **Scope:** Hexcode (Laravel Rust)
> **Last reviewed:** 2026-12-08
> **Translated from:** the Laravel PHP rules of no-time-api and DevDock

How tests are written, named and asserted. Code style follows `code.md`; what a test may do to data is in `database.md`.

## Default test type

- **Write a feature test unless there is a reason not to:** `#[laravel::test] async fn …(app: Application)` in `tests/`, through the HTTP boundary.
- A unit test (`#[test]` next to the code) is for pure logic: policies, parsing, calculations.

## Naming

- **The pattern is `{subject}_{action}_{description}`**, snake case: `board_index_shows_conflicted_branches`, `branch_clean_up_policy_keeps_unpushed_work`.
- The subject is the entry point under test — the route, the action, the policy. Never leave it out.

## Structure

- **Arrange → Act → Assert, with a blank line between the phases.** No comments naming them.
- **No assertion between arrange steps.** That is two tests.

## Scope

- **One test, one reason to fail.** One route per test. Order tests per handler: `index` → `show` → `create` → `store` → `edit` → `update` → `destroy`.
- **Cover three paths** for every meaningful behaviour, each its own test: happy, failure (assert the specific error or status), edge (empty, limit, missing optional).

## Data

- **Models come from factories:** `Worktree::factory().create().await?`. Set every attribute that decides the outcome explicitly; leave the rest to the factory.
- **Use what the factory returns.** Never query back what you just made.
- Write payloads come from one private helper per resource (`valid_worktree_input`), built on the factory's values.

## Where to assert

- **Inertia pages:** `assert_inertia().component("Board/Index").has("columns")` and the props themselves, not rendered text.
- **Database:** `app.assert_database_has(…)` for what a write must leave behind.
- **Read expected values off what the test created or sent**, never repeat a literal.

## Never the real world

- **A test never runs a real git command, a real process or a real HTTP call.** `process::fake()` with `prevent_stray_processes()`, `client::fake()`, `mail::fake()`.
- **A test never touches a folder outside a temporary directory it made itself.**
- Swap a repository with `app.swap_as(…)` when the action is under test and the store is not.

## Database state

- `refresh_database()` in `src/testing.rs` gives each test its own copy; never clean up by hand, never change schema in a test.

## Time

- **Never hardcode a date.** Derive from the current moment, captured once.

## Anti-patterns

- No always-true assertions, no tests without an assertion, no tests that depend on another test, no branching in a test, no skipped test to get a build green.

## Running

- `cargo test <filter>` for what you touch, then `cargo test` for everything, plus `cargo clippy --all-targets -- -D warnings` and `npm run check`.
