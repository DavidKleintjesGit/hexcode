# Hexcode

Hexcode is a personal board for day-to-day development work. It gathers Jira tickets, Bitbucket pull requests, local branches, working copies and Claude Code sessions per ticket, and shows on one card what the state is and whose move it is.

Built with [Laravel for Rust](https://laravel.com/rust/docs), Inertia, React, TypeScript and Tailwind.

## What it does

- **Board** (`/`): one card per ticket, sorted on up to three keys (colour, priority, project, ticket). The project filter, toggles and sort are remembered on the server.
- **Card status**: pull request state (draft, review, comments, build), Jira priority, review rounds and whether the branch is behind.
- **Claude actions**: every action opens the ticket's Claude session, or starts a new one with the prompt filled in.
- **Summon** (`/oproepen/{ticket}`): builds the prompt for a working copy or a branch, with a choice of what the copy gets.
- **Clean up** (`/opruimen/{ticket}`): lists everything found for a ticket, with warnings, and builds a clean-up prompt for Claude. Hexcode deletes nothing itself.
- **Wand** (Alt+W on the board): draw spells instead of clicking. A question mark opens search, a circle around cards chooses them, and the bar under them cleans up, archives or takes the next step for all of them. Typing a ticket, or a verb with a ticket (`oproepen QL-201`), casts it too. Several tickets are cleaned up together on `/gebundelde-opruimingen/create?cards=…`, in one Claude session.
- **Sessions**, **search**, **spellbook** and **settings** pages.

Review rounds are reported by the `review-ronde` skill through `POST /api/reviewrondes`.

## Setup

1. Copy `.env.example` to `.env` and fill in the Jira, Bitbucket and `HEXCODE_*` values.
2. Install the frontend packages: `npm install`.
3. Run the server, queue worker and Vite together: `npm run dev`.

To have Hexcode running without a terminal: `cargo build --release`, `npm run build`, then once `powershell -ExecutionPolicy Bypass -File C:\Sites\hexcode\scripts\register-hexcode-task.ps1`. That registers the Windows task "Hexcode", which starts the server and queue worker hidden at every login (logs in `storage/logs/`). After a new release build, restart it with `schtasks /Run /TN Hexcode`; remove it with `Unregister-ScheduledTask -TaskName Hexcode`.

Local state (archive, review rounds, board preference) lives in `storage/app/private/` and is not committed.

## Commands

- Tests: `cargo test`
- Lint Rust: `cargo clippy --all-targets -- -D warnings`
- Format Rust: `cargo fmt`
- Frontend checks: `npm run check:fix` and `npm run types:check`

Architecture and code rules are in `CLAUDE.md` and `.claude/rules/`.
