# Contributing to sand-game-with-n-body-gravity

The fleet contributor guide lives in the standards repo and applies here
unchanged:
[standards/templates/CONTRIBUTING.md](https://github.com/leftcoastgames/standards/blob/main/templates/CONTRIBUTING.md).

Short version: this is a **learning project** (`mode: learning`) — the
human writes all the code; the agent instructs, reviews, and records,
never implements. Ride a feature branch, use conventional commits, no
secrets.

Repo specifics:

- **Stack**: Rust (single crate, src-layout) on the `stable` toolchain
  (a deliberate float — see `rust-toolchain.toml`).
- **The gate**: `./tools/check.sh` — tests only, by the learning
  exemption (fmt/clippy arrive when the learner adopts them).
- **Learning law**: never write the learner's code, never hand over
  copy-paste solutions — `docs/instructions.md` governs.