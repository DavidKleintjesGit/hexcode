# Architecture guidelines

> **Scope:** Hexcode (Laravel Rust)
> **Last reviewed:** 2026-12-08
> **Translated from:** the Laravel PHP rules of no-time-api and DevDock

DDD + Action + Repository + Policy. Not strict DDD — no aggregates. Pragmatic over pure: every rule here exists because it removes a decision, not because a book prescribes it.

The layer order is **Handler → Action → Repository**. Nothing skips a layer. An action that has to decide something asks a **policy**, which stands beside the action and never below it. Naming conventions are in `code.md`; how things are tested is in `testing.md`.

## How we think

Objects go in, entities come out. A `*Object` is what you hand to the system; an entity is what it hands back. An entity is something that *is* — it came out of a repository, so it is a fact. Build one yourself and you are holding a claim instead, which is why it never travels back inwards.

An entity knows about itself: its state, its labels, its own answers about its own condition. An action knows what happens between things. Knowledge that travels with a thing lives on the thing; knowledge that describes a process lives in an action.

A handler knows HTTP, an action knows the process, a repository knows storage, a policy knows the rule, an entity knows itself, a React page knows presentation — and nothing knows two of those.

## Where code lives

- **Framework code stays where the skeleton puts it:** routes in `src/routes/`, handlers in `src/http/handlers/`, middleware in `src/http/middleware/`, models and migrations where the framework expects them.
- **Domain code lives in one module per domain:** `src/<domain>/` with `actions.rs`, `policies.rs`, `objects.rs`, `entities.rs`, `repositories.rs` (the trait) and `infrastructure/` (the implementations). Split a file into a folder once it grows; keep the names.
- Every module is declared in `lib.rs` or its parent; an undeclared file does not exist for the compiler.

## Handlers

- **Thin, always.** Validate through a `Valid<*Input>` argument, turn it into a `*Object`, call one action, return a `Page` or JSON.
- **Only resource names:** `index`, `show`, `create`, `store`, `edit`, `update`, `destroy`. An endpoint that fits none of them on its handler module gets its own module. Prefer `resource!` in the routes.
- **Never map input fields onto an object one by one in the handler.** That is `*Object::from(input)`.
- **Inertia pages get view structs, never models.** `inertia::render("Board/Index", props! { columns => board.to_view() })`.
- Mapping a collection by hand in a handler is always wrong — the collection has `to_view()`.

## React pages

- **A page displays, nothing else.** No computing labels, tones, formatted dates or grouped data in a component.
- Derived values come in as props, prepared by the entity's view (`status_label`, `tone`, `age_label`).
- **One exception:** small reusable components in `resources/js/components/` may turn their own `tone` prop into classes.
- Props are typed in TypeScript and mirror the Rust view struct field for field.

## Actions

- **An action is a struct holding its input** — a `*Object`, an `*Id`, or primitives — with one `pub async fn handle(self, …) -> laravel::Result<…>`.
- **Its dependencies are arguments of `handle`**, which the handler passes in from `Inject<dyn …Repository>`. Never a field of the action.
- **One action, one responsibility.** If describing it needs "and", it is two actions.
- **An action gathers the facts and acts on the outcome.** It calls the repositories, reads config and the clock, hands what it found to a policy for every decision, and carries out what the policy decided. The rule itself is never written out inside an action.
- An action returns an entity or an entity collection as-is.

## Policies

- **A policy holds one rule: facts in, an outcome out.** It lives in `src/<domain>/policies.rs` and has one public method, `decide(&self, facts: *FactsObject) -> *Enum`.
- **A policy is pure.** No repository, no database, no process, no HTTP, no clock, no env, no container, no log. Everything it needs comes in as a fact, the moment included.
- **The outcome is an enum that names it**, never a bare `bool`. The text a user reads comes from `label()` on that enum. When an outcome carries data, it is a `*DecisionObject`.
- **A fact that is expensive may be missing.** It is an `Option`, and `None` means "not looked at". The policy turns that into an outcome of its own, such as `Unchecked`; it never guesses.
- **A decision policy never carries the framework's `#[policy]` attribute.** That attribute is authorization; a rule would silently become a gate. Authorization stays in `src/policies/` the framework's way.
- **A policy is tested without anything around it**: build the facts, call `decide()`, assert the outcome — one test per outcome.

## Objects and entities

- **`*Object` is the input carrier for writes.** Immutable, no identity, no state. Exactly one constructor: `from(input)` — straight field mapping and type conversion, no business defaults.
- **`*Entity` represents something that already exists**, with identity and state. It always comes out of a repository, has `to_view()`, and may carry domain logic.
- **Never construct an entity to pass it into a repository or action.**

## IDs

- **No raw `i64`, `u64` or `String` anywhere an ID is passed** — not in an object, an entity, an action or a repository signature. Every ID is a newtype: `pub struct WorktreeId(pub i64)`.
- The newtype does not exist yet? Create it.

## Repositories

- **Contract is a trait** in `src/<domain>/repositories.rs` (`*Repository`), the implementation a struct in `src/<domain>/infrastructure/`, registered with `#[singleton(as = dyn *Repository)]`.
- **Models are internal to the implementation.** `to_entity()` is the only exit from a model to the domain.
- `create(*Object) -> *Entity`, `update(*Id, *Object) -> *Entity`, `get_by_*()` and `all()` return a `*EntityCollection`. Never a model, never a `Vec` of models.
- **No cross-repository calls, no business logic, no config reads, no filtering that encodes a rule, no text for a user.** A repository that refuses returns an error carrying what it ran into.
- **The same holds for a repository over git, the disk, a process or an external API** (`laravel::process`, `laravel::http::client`): it reads and writes that store, and nothing more.

## Events and listeners

- Use events **sparingly**, and only for **cross-domain** moments. Within one domain, sequence with an orchestrating action.
- **The criterion is atomicity:** if this fails, must the whole action be undone? Yes → it stays in the action. No → it is an event.
- An event is an immutable struct named as a past-tense fact (`WorktreeSummoned`), no suffix. A listener is thin, named after its reaction, and only calls an action.

## Absolutes

- No model or query outside a repository implementation.
- No untyped data (`serde_json::Value`, maps of strings) passed between handler, action and repository.
- No layer skipped. A handler that calls a repository is a bug even when it works.
- No decision outside a policy.
