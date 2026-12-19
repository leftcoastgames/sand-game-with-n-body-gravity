#!/bin/sh
# The gate — learning mode: the tests run, the map stays fresh, the
# credits ledger is complete, and the two stubs announce their
# hand-rolls. fmt/clippy remain deliberately absent (the learner's
# hand-typed code — see docs/instructions.md).
set -eu
cd "$(dirname "$0")/.."
cargo test --quiet
python3 tools/projectmap.py --check
python3 tools/asset_attribution_check.py
echo "STUB: comments — the docstring audit waits for the learner (#13)"
echo "STUB: a11y — hand-roll tracked in #14"