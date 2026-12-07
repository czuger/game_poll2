![Tests workflow](https://github.com/czuger/game_poll2/actions/workflows/code-coverage.yml/badge.svg)
[![Maintainability](https://api.codeclimate.com/v1/badges/b22b245a1ad285870fa3/maintainability)](https://codeclimate.com/github/czuger/game_poll2/maintainability)
[![Build](https://api.codeclimate.com/v1/badges/b22b245a1ad285870fa3/test_coverage)](https://codeclimate.com/github/czuger/game_poll2/test_coverage)

# Gamebot

A bot to help games associations to schedule gaming session.

https://discord.com/oauth2/authorize?client_id=893236694466326538&scope=bot&permissions=562952101251136

## Build & run

```bash
cargo build --release
./target/release/gamebot          # from the repository root, reads config.json (see config.json.template)
```

Data is stored in a SQLite file (`database.path` in `config.json`, default `gamebot.sqlite`).
Batch jobs, to run from cron: `scripts/compute_votes.sh <checkout>` and `scripts/clean_polls.sh <checkout>`.

## Tests

`cargo test` (uses in-memory SQLite databases, no external service needed).
