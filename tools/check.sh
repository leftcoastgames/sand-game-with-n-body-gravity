#!/bin/sh
# The gate — learning mode: tests only. fmt/clippy and the comment-law
# audit are deliberately absent: the learner's hand-typed code is exempt
# (see docs/instructions.md). When the learner adopts them, grow them here
# first, then in CI. tools/projectmap.py regenerates docs/PROJECT_MAP.md
# on demand — a deliberate act, not part of this gate.
set -eu
cd "$(dirname "$0")/.."
cargo test --quiet