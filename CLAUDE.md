# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Overview

Gamebot: a Discord bot (Rust, serenity + poise, SQLite via sqlx) that lets gaming associations post a per-channel poll of games (board/miniatures) that members vote on with buttons. Command names and every user-facing string are in French. The project was converted from Python (discord.py + MongoDB) on the `rust_conversion` branch.

## Commands

```bash
cargo build                          # build everything
cargo test                           # all tests (SQLite in-memory, no external service needed)
cargo test --test poll_repository    # one integration test file (tests/poll_repository.rs)
cargo test toggle_vote               # tests whose name matches
cargo clippy --all-targets -- -D warnings
cargo fmt

cargo run --bin gamebot              # run the bot from the repo root (reads config.json)
cargo run --bin compute_votes        # batch job: recompute games' votes_score from vote events
cargo run --bin clean_polls          # batch job: remove games not voted for 3 months from polls
```

- Run binaries from the repo root: `config.json` and `games/games.json` are resolved via `find_project_root()` (walks up looking for `.git` or `Cargo.toml`).
- Tests open `Database::open_in_memory()` (a fresh, migrated, single-connection pool), so they run in parallel without shared state.

## Configuration & deployment

- `config.json` is a symlink to `config_staging.json` (there is also `config_prod.json`). Sections: `discord.token`, `database.path` (SQLite file, relative to the project root, default `gamebot.sqlite`), `logging.{log_directory,logging_level}`. Unknown keys (e.g. the legacy `mongo` section) are ignored.
- Note: the existing configs spell the key `log_direcory`, which is ignored, so logs go to the default `/var/log/game_poll2_logs/` (same behaviour as the Python version).
- `init_logging()` writes size-rotated per-area log files (10 MB × 5) to `/var/log/<log_directory>/`; each area is a `tracing` target defined in `src/logging/log_target.rs`. Nothing is printed to stderr.
- `deploy_staging.sh` / `deploy_prod.sh` ssh to the server, `git pull`, `cargo build --release`, and `supervisorctl restart`. Don't run them unless asked.
- `scripts/compute_votes.sh <checkout>` / `scripts/clean_polls.sh <checkout>` run the release batch binaries from cron. `clean_polls` appends a JSON report to `/var/log/<log_directory>/clean_logs.log`.
- Schema migrations live in `migrations/` and are embedded with `sqlx::migrate!`; they run automatically when the database is opened.

## Architecture

**Entry** (`src/main.rs`): loads `Config`, calls `init_logging`, opens `Database`, loads the `GamesCatalog`, then `discord::bot_client::run`. Poise framework, prefix `g2!`. On first `Ready` the two background jobs are spawned.

**Commands** (`src/discord/commands/`): `sondage`, `reinit`, `supp_votes`, `planif_jeux` (polls), `ajouter` (games), `grant`, `upgrade`, `downgrade`, `revoke`, `super_admin` (admins), `help`. Permission checks go through `AdminRepository` (`admins` table).

**Schema** (`migrations/`):
- `guilds` / `guild_games` — one row per Discord guild and its game catalog. A guild is seeded from `games/games.json` on first sight (`is_default` marks the default poll games). `votes_score` is written by `compute_votes`.
- `polls` — one row per Discord channel (`channel_id` PK), with `schedule_day` / `last_scheduled_at`.
- `poll_games` — games currently in a poll (`added_at` NULL for default games). Names come from a join on `guild_games`.
- `poll_votes` — `(channel_id, element_key, user_id)`; `element_key` is a game key or an "other" key (`present_with_key`, `other`, `away`).
- `vote_events` — +1/-1 log appended on each toggle; aggregated by `compute_votes`.
- `admins` — `user_id`, `super_admin`.
- All Discord snowflakes are stored as `INTEGER` (i64); timestamps are unix seconds (UTC).

**Buttons** (`src/models/button_id.rs`): custom ids are deterministic — `g_<game_key>` (vote for a game), `o_<other_key>` (other buttons, from the `OTHER_BUTTONS` constant), `a_<game_key>` (add-game DM menu). Because ids are stable and the router (`discord/interaction_router.rs`) resolves the poll from the interaction's channel, poll buttons keep working across restarts without re-registering views. `a_` buttons are handled by a short-lived collector spawned by the add-game flow (5 minutes, then the DMs are deleted).

**Domain logic** is kept free of Discord I/O so it can be tested: `repositories/` (SQL), `services/` (pure functions: `game_trimmer`, `poll_layout`, `poll_summary`, `schedule_calendar`, `channel_activity`, `slug`, `vote_score`). `discord/` only translates between Discord events and these.

- Poll layout: up to 20 game buttons, 5 per row, sorted by short name (case-insensitive), then one row of other buttons.
- Adding a game to a full poll evicts the game with the lowest `votes_score`, skipping games added in the last 24 h; if nothing can be evicted the user is told to retry tomorrow.

**Background jobs** (`src/discord/jobs/`):
- `schedule_job` (daily at 12:00 UTC): for polls whose `schedule_day` equals the weekday of today + 6 days, resets votes and reposts the poll (guarded by `last_scheduled_at`).
- `refresh_job` (every 30 min): the message handler feeds `ChannelActivityTracker`, an in-memory per-channel line counter; once a channel exceeds 15 lines and has been quiet for 30 min, the poll is reposted.

**Game catalog**: `games/games.json` is the catalog new guilds are seeded from (template in `games/games.json.template`); `games/data/fr/` holds the original per-game sources.

## Code Style & Structure Guidelines (Rust)

Source: https://gist.github.com/czuger/e216e802e61c9c6d156c1a0f03b31003

### Imports

- Prefer `crate::`-rooted paths for imports across modules; treat this as the Rust equivalent of "absolute imports."
- `super::` is acceptable within tightly nested module hierarchies (e.g. a tests submodule referencing its parent, or a submodule referencing its direct parent's types).
- Avoid deep `super::super::` chains — restructure the module tree instead.
- Avoid glob imports (`use foo::*;`) except for prelude modules explicitly designed for it, or in test modules (`use super::*;`).

### Type Annotations

- Annotate all `pub` function signatures explicitly (parameters and return type), even where inference would work.
- Let type inference handle local variable bindings inside function bodies.
- Prefer concrete types over generics unless genericity provides real, used value (called with more than one concrete type, or part of a public API meant to be generic).
- Avoid `Box<dyn Any>` and other type-erasure patterns unless strictly necessary; justify with a short comment.
- Avoid `Box<dyn Error>` for library code — prefer a concrete, well-typed error enum. `Box<dyn Error>` is acceptable at binary/application boundaries (e.g. `main`).

### Docstrings

- All `pub` items (functions, methods, structs, enums, traits) require a rustdoc comment (`///`), following standard rustdoc sections (`# Arguments`, `# Returns`, `# Errors`, `# Panics` as applicable).
- Private (non-`pub`) functions get a docstring only when the logic isn't obvious from the signature and name.
- Keep docstrings proportionate: short for simple functions, more detailed only when it adds real clarity.
- Do not restate information already conveyed by the signature (parameter types, obvious return values).
- Enforce at the crate level with `#![warn(missing_docs)]` (or `#![deny(missing_docs)]` for libraries).

### Comments

- Do not add comments to explain straightforward or self-evident code.
- Add comments only when the logic is genuinely complex, non-obvious, or could be misread.
- Keep comments short and synthetic — a brief note on intent or reasoning, not a narration of what the code does.
- Avoid verbose or redundant comments; never caption the obvious.

### Error Handling

- Use `Result<T, E>` for recoverable errors and `Option<T>` for absence. Do not use panics as control flow.
- Propagate errors with `?` rather than manual `match`/`if let` chains, unless the error needs to be transformed or contextualized at that point.
- Do not use `unwrap()` or `expect()` in library or production code paths. Reserve for tests, examples, and prototypes.
- If used outside those contexts because a failure is provably impossible, justify with a short comment (e.g. `// safe: regex is a compile-time constant`).
- Define proper error types (plain enums, or via `thiserror`) rather than stringly-typed errors (`Err("something failed".to_string())`) or blanket `Box<dyn Error>` in library code.
- Do not silently discard errors with `.ok()`, `let _ =`, or similar — handle, log, or propagate explicitly.
- `panic!` (and `unreachable!`, `todo!`, `unimplemented!` left in shipped code) is reserved for genuine invariant violations (bugs), not expected failure modes.

### Function Size & Decomposition

- Soft limit of 50 lines per function.
- If a function exceeds this limit, break it into smaller, well-named sub-functions, each with a single clear responsibility and its own concise docstring.
- Prefer composition of small functions over deeply nested logic or long procedural blocks.
- Prefer early returns / `?`-based flattening over deeply nested `match`/`if let` pyramids.

### Types & Modules

- One primary public type (struct, enum, or trait) per file, with its associated `impl` block(s).
- File name (snake_case) matches the type name (e.g. `struct UserAccount` → `user_account.rs`).
- Exceptions: small, tightly-coupled types may share the file with the primary type — e.g. an error enum returned by its methods, a config/builder struct feeding it, or a result type it produces.
- A closely-related family of small types with no independent identity (e.g. AST node variants, a state-machine's states) may live together in one file organized around the concept they jointly express, rather than one type per file. Split it out once it grows large enough to be its own topic.
- Traits implemented by multiple unrelated types get their own file; a trait implemented by only one type may be co-located with that type.

### File & Module Organization

- Avoid monolithic files. Split code by topic/responsibility into modules (`mod foo;`).
- Group related modules into a directory-based module tree (subpackages) when a topic grows large enough.
- Keep `mod.rs` / inline module-declaration files thin — `pub use` re-exports only, no implementation logic.
- Keep `lib.rs` / `main.rs` as a thin entry point: module declarations, top-level wiring, and re-exports — no business logic.

### General Principles

- Favor readability and small, testable units over cleverness.
- Prefer explicit over implicit in naming, typing, and structure.
- Split files as soon as they start doing "too much" rather than waiting for a refactor pass.
- Prefer composition over inheritance-like patterns; use traits for shared behavior, not deep hierarchies.
- Align with idiomatic Rust and clippy/rustfmt defaults rather than fighting them; deviate only when this style guide explicitly says so.

### Language

- Code is English, whatever language the prompt is in. Identifiers, function names, comments, docstrings, commit messages and log lines are written in English even when the request or the discussion is in French.
- User-facing text is French, and stays French. Error messages surfaced to users, CLI output, labels, templates — anything a reader sees is French, UTF-8, accents kept. Do not translate it, and write new user-facing text in French.
