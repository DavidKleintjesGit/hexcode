# Database guidelines

> **Scope:** Hexcode (Laravel Rust)
> **Last reviewed:** 2026-12-08
> **Translated from:** the Laravel PHP rules of no-time-api and DevDock

Rules about destroying data. They are stricter than the rest on purpose: every other mistake is a commit away from being fixed, and this one is not. Test isolation is in `testing.md`.

Hexcode also reaches other people's data: git repositories, working copies, project databases. Everything below holds for those as much as for its own database.

## Running database commands

- **`laravel migrate:fresh` is never run on someone's behalf** — not with permission, not on request, not "just locally". It destroys all data with no recovery path. A person who knows which database they point at types it themselves.
- `laravel migrate` runs only after an explicit yes.

## Ask before writing deleting code

- **The question comes before the code, not before the command.** Before writing anything that deletes — rows, files, folders, branches, worktrees — name two things and wait for an answer: **what will be deleted**, and **what bounds it**.

## Migrations change schema, not data

- **A migration adds, changes or removes structure.** Nothing else. Migrations are forward-only and compiled into the binary; a wrong one is fixed by a new one.
- **Demo and seed data belong in a seeder**, run with `laravel db:seed`, never in `database/migrations/`.

## Never delete what you did not create

- **Deletion is bounded by the identity of what you made**, never by "every table", "every folder under this path" or "every branch matching this".
- Something Hexcode creates and may later remove — a worktree, a branch, a database copy — is recorded when it is created, and removed by that record.

## Never disable foreign key checks

- **A refused delete is the database protecting integrity.** Fix the order, delete through the relation, or delete less.

## Destructive code needs a hard guard

- **Code that deletes more than a single known record or folder refuses to run unless it can prove where it is** — an error returned before the first delete, not a log line.
- For a folder: the path is inside the expected root and is one Hexcode recorded. For a database: the environment is `local` and the database name is the expected one.

## Prove the scope before deleting

- **Print an enumeration and read it before feeding it into a delete.** A first run of a destructive path is not a test of whether the scope was right.
